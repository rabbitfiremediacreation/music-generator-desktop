#pragma once

#include "hosting/preview.h"

#include <AudioToolbox/AudioToolbox.h>

namespace vst3host {

/// Plays a preview on the output device that the user has chosen in macOS, and follows changes.
class AudioOutput {
public:
    explicit AudioOutput(Preview& preview);
    ~AudioOutput();
    AudioOutput(const AudioOutput&) = delete;
    AudioOutput& operator=(const AudioOutput&) = delete;

    /// Whether macOS offers an output device for this preview.
    bool ready() const { return ready_; }
    /// Returns false if the device cannot play.
    bool start();
    /// When it returns, the audio thread no longer uses the preview.
    void stop();

private:
    static OSStatus render(void* preview, AudioUnitRenderActionFlags* flags,
                           const AudioTimeStamp* time, UInt32 bus, UInt32 frames,
                           AudioBufferList* buffers);

    AudioUnit unit_ = nullptr;
    bool ready_ = false;
};

} // namespace vst3host
