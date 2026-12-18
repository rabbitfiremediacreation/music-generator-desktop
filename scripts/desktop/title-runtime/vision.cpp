// One local request per process. RGB pixels travel only over stdin.
#include "ggml-backend.h"
#include "llama-cpp.h"
#include "mtmd-helper.h"
#include "nlohmann/json.hpp"
#include <algorithm>
#include <array>
#include <iostream>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>
#ifdef _WIN32
#include <fcntl.h>
#include <io.h>
#endif

using json = nlohmann::json;

static void read_frames(const json &dimensions, mtmd::bitmaps &frames) {
    if (!dimensions.is_array() || dimensions.empty() || dimensions.size() > 5)
        throw std::runtime_error("Invalid frame count");
    for (const auto &size : dimensions) {
        const auto w = size.at(0).get<unsigned>();
        const auto h = size.at(1).get<unsigned>();
        if (w == 0 || h == 0 || w > 512 || h > 512)
            throw std::runtime_error("Invalid dimensions");
        std::vector<unsigned char> data(3 * w * h);
        if (!std::cin.read(reinterpret_cast<char *>(data.data()), data.size()))
            throw std::runtime_error("Incomplete frame");
        frames.entries.emplace_back(w, h, data.data());
    }
}

static llama_pos evaluate(llama_context *context, mtmd_context *vision, mtmd::bitmaps &frames,
                          const std::string &instruction) {
    const auto images = frames.c_ptr();
    std::string prompt = "<|im_start|>user\n";
    for (size_t i = 0; i < images.size(); ++i) prompt += mtmd_default_marker();
    prompt += instruction + "<|im_end|>\n<|im_start|>assistant\n";
    mtmd_input_text text{prompt.c_str(), prompt.size(), true, true};
    mtmd::input_chunks_ptr chunks(mtmd_input_chunks_init());
    if (mtmd_tokenize(vision, chunks.get(), &text, images.data(), images.size()) != 0)
        throw std::runtime_error("Tokenization failed");
    llama_pos position = 0;
    if (mtmd_helper_eval_chunks(vision, context, chunks.get(), 0, 0,
                                llama_n_batch(context), true, &position) != 0)
        throw std::runtime_error("Image encoding failed");
    return position;
}

static std::string generate(llama_context *context, llama_pos position, const std::string &grammar) {
    const auto vocab = llama_model_get_vocab(llama_get_model(context));
    llama_sampler_ptr sampler(llama_sampler_chain_init(llama_sampler_chain_default_params()));
    auto constraint = llama_sampler_init_grammar(vocab, grammar.c_str(), "root");
    if (!constraint) throw std::runtime_error("Invalid music grammar");
    llama_sampler_chain_add(sampler.get(), constraint);
    llama_sampler_chain_add(sampler.get(), llama_sampler_init_temp(0.3f));
    llama_sampler_chain_add(sampler.get(), llama_sampler_init_dist(42));
    std::vector<llama_token> tokens;
    for (int i = 0; i < 768; ++i) {
        auto token = llama_sampler_sample(sampler.get(), context, -1);
        if (llama_vocab_is_eog(vocab, token)) break;
        tokens.push_back(token);
        auto batch = llama_batch_get_one(&token, 1);
        batch.pos = &position;
        if (llama_decode(context, batch) != 0) throw std::runtime_error("Decoding failed");
        ++position;
    }
    std::array<char, 8192> output;
    const auto length = llama_detokenize(vocab, tokens.data(), static_cast<int>(tokens.size()),
                                        output.data(), output.size(), true, false);
    if (length <= 0) throw std::runtime_error("Invalid result");
    return std::string(output.data(), length);
}

static std::string score(const json &request) {
    mtmd::bitmaps frames;
    read_frames(request.at("frames"), frames);
    const auto model = request.at("model").get<std::string>();
    const auto projector = request.at("projector").get<std::string>();
    auto device = ggml_backend_dev_by_type(GGML_BACKEND_DEVICE_TYPE_GPU);
    size_t available = 0, total = 0;
    if (device) ggml_backend_dev_memory(device, &available, &total);
    ggml_backend_dev_t devices[] = {total > 0 ? device : nullptr, nullptr};
    auto mp = llama_model_default_params();
    mp.devices = devices;
    mp.n_gpu_layers = devices[0] ? 99 : 0;
    llama_model_ptr weights(llama_model_load_from_file(model.c_str(), mp));
    if (!weights) throw std::runtime_error("Vision model unavailable");

    auto cp = llama_context_default_params();
    cp.n_ctx = 4096;
    cp.n_batch = cp.n_ubatch = 512;
    cp.n_threads = cp.n_threads_batch = static_cast<int>(std::clamp(std::thread::hardware_concurrency() / 2, 1u, 8u));
    llama_context_ptr context(llama_init_from_model(weights.get(), cp));
    if (!context) throw std::runtime_error("Cannot initialize image analysis");

    auto vp = mtmd_context_params_default();
    vp.use_gpu = devices[0] != nullptr;
    vp.warmup = false;
    vp.n_threads = cp.n_threads;
    vp.image_max_tokens = 256;
    mtmd::context_ptr vision(mtmd_init_from_file(projector.c_str(), weights.get(), vp));
    if (!vision || !mtmd_support_vision(vision.get())) throw std::runtime_error("Invalid projector");
    const auto pos = evaluate(context.get(), vision.get(), frames, request.at("prompt").get<std::string>());
    return generate(context.get(), pos, request.at("grammar").get<std::string>());
}

int main(int argc, char **argv) {
#ifdef _WIN32
    _setmode(_fileno(stdin), _O_BINARY);
#endif
    llama_backend_init();
    try {
        if (argc == 2 && std::string(argv[1]) == "--self-test") {
            if (!ggml_backend_dev_count()) throw std::runtime_error("No inference backend");
            std::cout << "music-vision=ready\n";
        } else {
            std::string header;
            if (!std::getline(std::cin, header) || header.size() > 65536)
                throw std::runtime_error("Invalid request");
            std::cout << score(json::parse(header)) << '\n';
        }
        llama_backend_free();
        return 0;
    } catch (const std::exception &) {
        llama_backend_free();
        return 1;
    }
}
