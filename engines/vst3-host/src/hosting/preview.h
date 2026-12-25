#pragma once

#include "hosting/block_processor.h"

#include <memory>
#include <string>
#include <vector>

namespace vst3host {

/// Plays a short WAV file through an active plug-in, over and over.
class Preview {
public:
    Preview(Plugin& plugin, const std::string& excerpt, const Timing& timing);
    ~Preview();
    Preview(const Preview&) = delete;
    Preview& operator=(const Preview&) = delete;

    uint32_t rate() const { return rate_; }

    /// Write the next frames. Safe on an audio thread: no locks, no allocations, no files.
    void render(float* left, float* right, int frames) noexcept;

    /// Process one silent moment, so the plug-in receives the last changes from its window.
    void flush() noexcept;

    BlockProcessor& processor() { return *processor_; }
    /// Switch the plug-in off and on again. Nothing may render meanwhile.
    void restart();

private:
    void activate();

    Plugin& plugin_;
    Timing timing_;
    uint32_t rate_ = 0;
    std::vector<float> left_, right_;
    size_t position_ = 0;
    std::unique_ptr<BlockProcessor> processor_;
};

} // namespace vst3host
