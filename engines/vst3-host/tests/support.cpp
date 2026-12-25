#include "support.h"

#include "hosting/inspection.h"
#include "hosting/wave_file.h"

#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iterator>
#include <random>
#include <stdexcept>
#include <unistd.h>

using namespace vst3host;

TemporaryFolder::TemporaryFolder() {
    auto pattern = (std::filesystem::temp_directory_path() / "vst3-host-XXXXXX").string();
    if (!mkdtemp(pattern.data()))
        throw std::runtime_error("no temporary folder");
    path_ = pattern;
}

TemporaryFolder::~TemporaryFolder() { std::filesystem::remove_all(path_); }

std::unique_ptr<Plugin> openEffect(const std::string& bundle, const std::string& name) {
    const auto path = std::string(std::getenv("VST3_PLUGINS")) + "/" + bundle + ".vst3";
    for (const auto& effect : inspect(path))
        if (effect.name == name)
            return openPlugin({path, effect.classId});
    throw std::runtime_error("no effect " + name);
}

void turn(Plugin& plugin, Steinberg::Vst::ParamID id, double value) {
    plugin.controller()->setParamNormalized(id, value);
    plugin.handler().beginEdit(id);
    plugin.handler().performEdit(id, value);
    plugin.handler().endEdit(id);
}

Audio noise(size_t frames) {
    std::mt19937 random(376);
    const auto fill = [&] {
        std::vector<float> samples(frames);
        for (auto& sample : samples)
            sample = static_cast<float>(random()) / static_cast<float>(random.max()) - 0.5f;
        return samples;
    };
    auto left = fill();
    return {std::move(left), fill()};
}

void write(const std::string& path, const Audio& audio, uint32_t rate) {
    WaveWriter file(path, rate, audio.left.size());
    file.write(audio.left.data(), audio.right.data(), static_cast<int>(audio.left.size()));
    file.finish();
}

Audio read(const std::string& path) {
    WaveReader file(path);
    Audio audio{std::vector<float>(file.frames()), std::vector<float>(file.frames())};
    file.read(audio.left.data(), audio.right.data(), static_cast<int>(file.frames()));
    return audio;
}

std::string bytes(const std::string& path) {
    std::ifstream file(path, std::ios::binary);
    return {std::istreambuf_iterator<char>(file), {}};
}
