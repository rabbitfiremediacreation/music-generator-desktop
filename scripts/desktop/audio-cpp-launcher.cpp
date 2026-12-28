#include <audiocpp.h>

#include "audio-cpp-resampler.h"
#include "audio-cpp-wav.h"

#include <algorithm>
#include <bit>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <initializer_list>
#include <limits>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>
#include <unordered_set>
#include <vector>

namespace {
void check(audiocpp_status status) {
    if (status != AUDIOCPP_OK) {
        throw std::runtime_error(audiocpp_last_error());
    }
}

using Registry = std::unique_ptr<audiocpp_registry, decltype(&audiocpp_registry_free)>;

Registry make_registry() {
    audiocpp_registry *handle = nullptr;
    check(audiocpp_registry_create(nullptr, &handle));
    return Registry(handle, audiocpp_registry_free);
}

void check_families(std::initializer_list<std::string_view> required) {
    const auto registry = make_registry();
    std::unordered_set<std::string_view> families;
    for (size_t index = 0; index < audiocpp_registry_family_count(registry.get()); ++index) {
        const char *family = nullptr;
        check(audiocpp_registry_family(registry.get(), index, &family));
        families.insert(family);
    }
    std::string found;
    for (const auto family : required) {
        if (!families.contains(family)) throw std::runtime_error("Missing native family " + std::string(family));
        if (!found.empty()) found += ' ';
        found += family;
    }
    std::puts(found.c_str());
}

void stage(const char *name, bool events) {
    std::printf(events ? "{\"phase\":\"%s\"}\n" : "stage=%s\n", name);
    std::fflush(stdout);
}

void log_message(audiocpp_log_level, const char *text, void *) {
    std::fputs(text, stderr);
}

template <typename Integer>
void write_value(std::ostream &stream, Integer value) {
    static_assert(std::endian::native == std::endian::little);
    stream.write(reinterpret_cast<const char *>(&value), sizeof(value));
}

void write_wav(const std::filesystem::path &path, const float *samples, size_t frames,
               int sample_rate, int channels, bool float_output) {
    const uint32_t header_bytes = float_output ? 48 : 36;
    const auto max_wave_bytes = std::numeric_limits<uint32_t>::max() - header_bytes;
    const auto sample_bytes = float_output ? sizeof(float) : sizeof(int16_t);
    if (!samples || frames == 0 || channels < 1 || channels > 2 || sample_rate <= 0 ||
        sample_rate > 384000 || frames > max_wave_bytes / (sample_bytes * channels)) {
        throw std::runtime_error("Invalid audio output");
    }
    const auto sample_count = frames * channels;
    const auto data_bytes = static_cast<uint32_t>(sample_count * sample_bytes);
    const auto frame_bytes = static_cast<uint16_t>(channels * sample_bytes);

    std::ofstream output;
    output.exceptions(std::ios::failbit | std::ios::badbit);
    output.open(path, std::ios::binary | std::ios::trunc);
    output.write("RIFF", 4);
    write_value(output, data_bytes + header_bytes);
    output.write("WAVEfmt ", 8);
    write_value(output, uint32_t{16});
    write_value(output, static_cast<uint16_t>(float_output ? 3 : 1));
    write_value(output, static_cast<uint16_t>(channels));
    write_value(output, static_cast<uint32_t>(sample_rate));
    write_value(output, static_cast<uint32_t>(sample_rate * frame_bytes));
    write_value(output, frame_bytes);
    write_value(output, static_cast<uint16_t>(sample_bytes * 8));
    if (float_output) {
        output.write("fact", 4);
        write_value(output, uint32_t{4});
        write_value(output, static_cast<uint32_t>(frames));
    }
    output.write("data", 4);
    write_value(output, data_bytes);

    if (float_output) {
        if (!std::all_of(samples, samples + sample_count, [](float value) { return std::isfinite(value); })) {
            throw std::runtime_error("Non-finite audio sample");
        }
        output.write(reinterpret_cast<const char *>(samples), data_bytes);
        output.close();
        return;
    }

    std::vector<int16_t> pcm(32768);
    for (size_t offset = 0; offset < sample_count; offset += pcm.size()) {
        const size_t count = std::min(pcm.size(), sample_count - offset);
        for (size_t index = 0; index < count; ++index) {
            const float sample = samples[offset + index];
            if (!std::isfinite(sample)) throw std::runtime_error("Non-finite audio sample");
            pcm[index] = static_cast<int16_t>(std::lround(std::clamp(sample, -1.0F, 1.0F) * 32767.0F));
        }
        output.write(reinterpret_cast<const char *>(pcm.data()), count * sizeof(int16_t));
    }
    output.close();
}

/** Hand the voice that a conversion imitates to the request. */
void set_voice(audiocpp_request *request, const char *path) {
    const auto voice = audio_cpp::read_reference_wav(path, true);
    check(audiocpp_request_set_voice_audio(request, voice.samples.data(),
        voice.samples.size() / voice.channels, voice.sample_rate, voice.channels));
}

void write_stems(const std::filesystem::path &directory, const audiocpp_result *result) {
    const auto count = audiocpp_result_named_audio_count(result);
    if (count != 4 && count != 6) throw std::runtime_error("Invalid number of HTDemucs stems");
    const std::unordered_set<std::string_view> roles{"drums", "bass", "other", "vocals", "guitar", "piano"};
    std::unordered_set<std::string_view> seen;
    for (size_t index = 0; index < count; ++index) {
        const char *role = nullptr;
        const float *samples = nullptr;
        size_t frames = 0;
        int sample_rate = 0;
        int channels = 0;
        check(audiocpp_result_named_audio(result, index, &role, &samples, &frames, &sample_rate, &channels));
        if (!role || !roles.contains(role) || !seen.insert(role).second || sample_rate != 44100 || channels != 2) {
            throw std::runtime_error("Unexpected HTDemucs stem");
        }
        write_wav(directory / (std::string(role) + ".wav"), samples, frames, sample_rate, channels, true);
    }
}

template <typename SetOption>
void set_option(std::string_view pair, SetOption set) {
    const auto equals = pair.find('=');
    if (equals == 0 || equals == std::string_view::npos) {
        throw std::runtime_error("Expected key=value runtime option");
    }
    const auto key = std::string(pair.substr(0, equals));
    check(set(key.c_str(), pair.data() + equals + 1));
}
}

#ifdef __APPLE__
extern "C" int music_generator_engine_main_v1(int argc, char **argv) {
#else
int main(int argc, char **argv) {
#endif
    try {
        if (argc == 2 && std::string_view(argv[1]) == "--version") {
            std::printf("audio.cpp %s\n", audiocpp_build_version());
            return 0;
        }
        if (argc == 2 && std::string_view(argv[1]) == "--check-soxr") {
            std::puts(audio_cpp::load_reference_resampler());
            return 0;
        }
        if (argc == 2 && std::string_view(argv[1]) == "--check-separation") {
            check_families({"htdemucs", "htdemucs_6stems"});
            return 0;
        }
        if (argc == 2 && std::string_view(argv[1]) == "--check-conversion") {
            check_families({"rvc", "soulx_singer"});
            return 0;
        }
        std::unique_ptr<audiocpp_options, decltype(&audiocpp_options_free)> session_options(
            audiocpp_options_create(), audiocpp_options_free);
        std::unique_ptr<audiocpp_request, decltype(&audiocpp_request_free)> request(
            audiocpp_request_create(), audiocpp_request_free);
        if (!session_options || !request) throw std::bad_alloc();

        audiocpp_model_config model_config{};
        audiocpp_backend_config backend{nullptr, 0, 4};
        const char *task = nullptr;
        const char *model_path = nullptr;
        const char *output_path = nullptr;
        const char *output_directory = nullptr;
        const char *audio_path = nullptr;
        const char *voice_path = nullptr;
        for (int index = 1; index < argc; ++index) {
            const std::string_view flag = argv[index];
            if (flag == "--log") {
                audiocpp_log_set(log_message, nullptr);
                continue;
            }
            if (++index == argc) throw std::runtime_error("Missing value for " + std::string(flag));
            const char *value = argv[index];
            if (flag == "--task") task = value;
            else if (flag == "--family") model_config.family_hint = value;
            else if (flag == "--model") model_path = value;
            else if (flag == "--model-spec-override") model_config.model_spec_override = value;
            else if (flag == "--backend") backend.backend = value;
            else if (flag == "--text") check(audiocpp_request_set_text(request.get(), value, nullptr));
            else if (flag == "--lyrics") check(audiocpp_request_set_option(request.get(), "lyrics", value));
            else if (flag == "--seed") check(audiocpp_request_set_option(request.get(), "seed", value));
            else if (flag == "--request-option") {
                set_option(value, [&](auto key, auto val) { return audiocpp_request_set_option(request.get(), key, val); });
            } else if (flag == "--session-option") {
                set_option(value, [&](auto key, auto val) { return audiocpp_options_set(session_options.get(), key, val); });
            } else if (flag == "--out") output_path = value;
            else if (flag == "--out-dir") output_directory = value;
            else if (flag == "--audio") audio_path = value;
            else if (flag == "--voice-ref") voice_path = value;
            else throw std::runtime_error("Unsupported option " + std::string(flag));
        }
        const std::string_view requested_task = task ? task : "";
        const bool separation = requested_task == "sep";
        const bool imitation = requested_task == "svc";
        const bool conversion = requested_task == "vc" || imitation;
        const bool track_input = separation || conversion;
        if (!model_config.family_hint || !model_path || !backend.backend || (track_input && !audio_path) ||
            imitation != (voice_path != nullptr) ||
            (separation ? (!output_directory || output_path)
                        : ((requested_task != "gen" && !conversion) || !output_path || output_directory))) {
            throw std::runtime_error("Expected --task gen with --out, --task vc with --audio and --out, --task svc with --audio, --voice-ref and --out, or --task sep with --audio and --out-dir, plus --family, --model and --backend");
        }
        if (separation && std::string_view(backend.backend) == "cpu") {
            if (const char *threads = std::getenv("MUSIC_GENERATOR_STEM_CPU_THREADS")) {
                backend.threads = std::max(1, std::stoi(threads));
            }
            std::fprintf(stderr, "audio.cpp separation: backend=cpu threads=%d\n", backend.threads);
        }
        if (audio_path) {
            if (imitation || std::string_view(model_config.family_hint) == "mulacover") {
                audio_cpp::load_reference_resampler();
            }
            const auto audio = audio_cpp::read_reference_wav(audio_path, track_input);
            check(audiocpp_request_set_audio(request.get(), audio.samples.data(),
                audio.samples.size() / audio.channels, audio.sample_rate, audio.channels));
        }
        if (voice_path) set_voice(request.get(), voice_path);

        stage("loading", track_input);
        const auto registry = make_registry();
        audiocpp_model *model_handle = nullptr;
        check(audiocpp_model_load(registry.get(), model_path, &model_config, nullptr, &model_handle));
        const std::unique_ptr<audiocpp_model, decltype(&audiocpp_model_free)> model(model_handle, audiocpp_model_free);
        audiocpp_session *session_handle = nullptr;
        check(audiocpp_session_create(model.get(), task, "offline", &backend, session_options.get(), &session_handle));
        const std::unique_ptr<audiocpp_session, decltype(&audiocpp_session_free)> session(
            session_handle, audiocpp_session_free);

        stage(separation ? "separating" : conversion ? "converting" : "generating", track_input);
        audiocpp_result *result_handle = nullptr;
        check(audiocpp_session_run(session.get(), request.get(), &result_handle));
        const std::unique_ptr<audiocpp_result, decltype(&audiocpp_result_free)> result(
            result_handle, audiocpp_result_free);
        stage(track_input ? "validating" : "writing", track_input);
        if (separation) {
            write_stems(output_directory, result.get());
        } else {
            const float *samples = nullptr;
            size_t frames = 0;
            int sample_rate = 0;
            int channels = 0;
            check(audiocpp_result_audio(result.get(), &samples, &frames, &sample_rate, &channels));
            write_wav(output_path, samples, frames, sample_rate, channels, false);
        }
        stage("complete", track_input);
        return 0;
    } catch (const std::exception &error) {
        std::fprintf(stderr, "audio.cpp: %s\n", error.what());
        return 1;
    }
}
