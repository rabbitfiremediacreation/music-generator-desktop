#include "hosting/live_audio.h"

#include "hosting/problem.h"

#include <algorithm>
#include <array>
#include <cmath>
#include <cstring>

using namespace Steinberg;

namespace vst3host {
namespace {

constexpr size_t maxFrames = 2048;

} // namespace

LiveAudio::LiveAudio(Plugin& plugin, double rate, const Timing& timing)
    : plugin_(plugin), rate_(rate), timing_(timing) {
    if (!(rate >= 8000 && rate <= 192000))
        throw Problem(problem::sampleRate, "Unsupported live sample rate.");
    plugin_.handler().takeRestart();
    activate();
    if (plugin_.handler().takeRestart())
        restart();
}

LiveAudio::~LiveAudio() { processor_->stop(); }

void LiveAudio::activate() {
    plugin_.activate(Vst::kRealtime, rate_);
    processor_ = std::make_unique<BlockProcessor>(plugin_, Vst::kRealtime, rate_, timing_);
    processor_->start();
}

void LiveAudio::restart() {
    const std::lock_guard lock(access_);
    processor_->stop();
    plugin_.deactivate();
    activate();
    // Some effects report their latency on every activation. It is already read after this call.
    plugin_.handler().takeRestart();
}

std::string LiveAudio::process(const std::string& samples, int64 position, bool reset) {
    const auto count = samples.size() / sizeof(float);
    if (!count || count > 2 * maxFrames || samples.size() % (2 * sizeof(float)))
        throw Problem(problem::processing, "Invalid live stereo packet.");
    std::array<float, 2 * maxFrames> data;
    std::memcpy(data.data(), samples.data(), samples.size());
    const auto frames = static_cast<int32>(count / 2);
    {
        const std::lock_guard lock(access_);
        if (reset) {
            processor_->stop();
            processor_->start();
        }
        for (int32 offset = 0; offset < frames; offset += Plugin::maxBlock) {
            float* const channels[]{data.data() + offset, data.data() + frames + offset};
            const auto size = std::min(frames - offset, Plugin::maxBlock);
            if (!processor_->process(channels, channels, size, position + offset))
                throw Problem(problem::processing, "The plug-in could not process live audio.");
        }
    }
    for (size_t i = 0; i < count; ++i)
        if (!std::isfinite(data[i]))
            throw Problem(problem::processing, "The plug-in returned invalid samples.");
    return {reinterpret_cast<const char*>(data.data()), samples.size()};
}

/// Flush pending edits even while paused. Keep the potentially large preset serialization
/// on the UI thread, outside the processor lock, as in the stand-alone editor.
std::string LiveAudio::save() {
    {
        const std::lock_guard lock(access_);
        float unused = 0;
        float* const channels[]{&unused, &unused};
        if (!processor_->process(channels, channels, 0, 0))
            throw Problem(problem::settings, "Could not apply the last plug-in edit.");
    }
    return plugin_.saveState();
}

} // namespace vst3host
