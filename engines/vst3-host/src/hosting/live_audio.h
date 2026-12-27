#pragma once

#include "hosting/block_processor.h"

#include <memory>
#include <mutex>
#include <string>

namespace vst3host {

/// One real-time insert, without an audio device. The player supplies planar stereo Float32
/// packets and compensates the latency. Keep the processor alive between packets and edits.
class LiveAudio {
public:
    LiveAudio(Plugin& plugin, double rate, const Timing& timing);
    ~LiveAudio();
    std::string process(const std::string& samples, Steinberg::int64 position, bool reset);
    /// These three methods belong to the main thread.
    void updateController() { processor_->updateController(); }
    void restart();
    std::string save();

private:
    void activate();

    Plugin& plugin_;
    double rate_;
    Timing timing_;
    std::unique_ptr<BlockProcessor> processor_;
    std::mutex access_;
};

} // namespace vst3host
