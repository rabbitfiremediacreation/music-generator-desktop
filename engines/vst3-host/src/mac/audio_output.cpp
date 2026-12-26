#include "hosting/audio_output.h"

#include <AudioToolbox/AudioToolbox.h>

namespace vst3host {
namespace {

/// Two separate Float32 channels at the rate of the excerpt. macOS converts to the device.
AudioStreamBasicDescription stereo(double rate) {
    AudioStreamBasicDescription format{};
    format.mSampleRate = rate;
    format.mFormatID = kAudioFormatLinearPCM;
    format.mFormatFlags = AudioFormatFlags{kAudioFormatFlagsNativeFloatPacked} |
                          kAudioFormatFlagIsNonInterleaved;
    format.mBytesPerPacket = format.mBytesPerFrame = sizeof(float);
    format.mFramesPerPacket = 1;
    format.mChannelsPerFrame = 2;
    format.mBitsPerChannel = 32;
    return format;
}

AudioUnit createUnit() {
    const AudioComponentDescription wanted{kAudioUnitType_Output, kAudioUnitSubType_DefaultOutput,
                                           kAudioUnitManufacturer_Apple, 0, 0};
    const auto component = AudioComponentFindNext(nullptr, &wanted);
    AudioUnit unit = nullptr;
    if (component)
        AudioComponentInstanceNew(component, &unit);
    return unit;
}

OSStatus render(void* preview, AudioUnitRenderActionFlags*, const AudioTimeStamp*, UInt32,
                UInt32 frames, AudioBufferList* buffers) {
    static_cast<Preview*>(preview)->render(static_cast<float*>(buffers->mBuffers[0].mData),
                                           static_cast<float*>(buffers->mBuffers[1].mData),
                                           static_cast<int>(frames));
    return noErr;
}

} // namespace

struct AudioOutput::Device {
    AudioUnit unit = createUnit();
    bool ready = false;
};

AudioOutput::AudioOutput(Preview& preview) : device_(std::make_unique<Device>()) {
    auto& [unit, ready] = *device_;
    if (!unit)
        return;
    const auto format = stereo(preview.rate());
    const AURenderCallbackStruct callback{render, &preview};
    ready = AudioUnitSetProperty(unit, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0,
                                 &format, sizeof(format)) == noErr &&
            AudioUnitSetProperty(unit, kAudioUnitProperty_SetRenderCallback, kAudioUnitScope_Input,
                                 0, &callback, sizeof(callback)) == noErr &&
            AudioUnitInitialize(unit) == noErr;
}

AudioOutput::~AudioOutput() {
    if (!device_->unit)
        return;
    stop();
    AudioUnitUninitialize(device_->unit);
    AudioComponentInstanceDispose(device_->unit);
}

bool AudioOutput::ready() const { return device_->ready; }

bool AudioOutput::start() { return ready() && AudioOutputUnitStart(device_->unit) == noErr; }

void AudioOutput::stop() {
    if (ready())
        AudioOutputUnitStop(device_->unit);
}

} // namespace vst3host
