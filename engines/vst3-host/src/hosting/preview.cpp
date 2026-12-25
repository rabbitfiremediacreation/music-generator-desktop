#include "hosting/preview.h"

#include "hosting/problem.h"
#include "hosting/wave_file.h"

#include <algorithm>
#include <array>

using namespace Steinberg;

namespace vst3host {

Preview::Preview(Plugin& plugin, const std::string& excerpt, const Timing& timing)
    : plugin_(plugin), timing_(timing) {
    constexpr uint64_t longest = 10 * 60; // seconds, to keep a whole song in memory at most
    WaveReader file(excerpt);
    if (file.frames() == 0 || file.frames() > longest * file.rate())
        throw Problem(problem::internal, "The excerpt to listen to is empty or too long.");
    rate_ = file.rate();
    left_.resize(file.frames());
    right_.resize(file.frames());
    file.read(left_.data(), right_.data(), static_cast<int>(file.frames()));
    activate();
}

Preview::~Preview() { processor_->stop(); }

void Preview::activate() {
    plugin_.activate(Vst::kRealtime, rate_);
    processor_ = std::make_unique<BlockProcessor>(plugin_, Vst::kRealtime, rate_, timing_);
    processor_->start();
}

void Preview::restart() {
    processor_->stop();
    plugin_.deactivate();
    activate();
}

void Preview::render(float* left, float* right, int frames) noexcept {
    while (frames > 0) {
        const auto untilEnd = static_cast<int>(left_.size() - position_);
        const auto count = std::min({frames, untilEnd, static_cast<int>(Plugin::maxBlock)});
        const float* const input[]{left_.data() + position_, right_.data() + position_};
        float* const output[]{left, right};
        processor_->process(input, output, count, static_cast<int64>(position_));
        position_ = (position_ + static_cast<size_t>(count)) % left_.size();
        left += count;
        right += count;
        frames -= count;
    }
}

void Preview::flush() noexcept {
    std::array<float, Plugin::maxBlock> silence{}, unused;
    const float* const input[]{silence.data(), silence.data()};
    float* const output[]{unused.data(), unused.data()};
    processor_->process(input, output, Plugin::maxBlock, static_cast<int64>(position_));
}

} // namespace vst3host
