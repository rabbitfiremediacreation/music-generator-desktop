#pragma once

#include "hosting/preview.h"

#include <memory>

namespace vst3host {

/// Plays a preview on the output device that the user has chosen in the system, and follows changes.
class AudioOutput {
public:
    explicit AudioOutput(Preview& preview);
    ~AudioOutput();
    AudioOutput(const AudioOutput&) = delete;
    AudioOutput& operator=(const AudioOutput&) = delete;

    /// Whether the system offers an output device for this preview.
    bool ready() const;
    /// Returns false if the device cannot play.
    bool start();
    /// When it returns, the audio thread no longer uses the preview.
    void stop();

private:
    struct Device;
    std::unique_ptr<Device> device_;
};

} // namespace vst3host
