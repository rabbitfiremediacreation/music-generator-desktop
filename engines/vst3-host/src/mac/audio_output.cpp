#include "mac/audio_output.h"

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

} // namespace

AudioOutput::AudioOutput(Preview& preview) : unit_(createUnit()) {
    if (!unit_)
        return;
    const auto format = stereo(preview.rate());
    const AURenderCallbackStruct callback{render, &preview};
    ready_ = AudioUnitSetProperty(unit_, kAudioUnitProperty_StreamFormat, kAudioUnitScope_Input, 0,
                                  &format, sizeof(format)) == noErr &&
             AudioUnitSetProperty(unit_, kAudioUnitProperty_SetRenderCallback,
                                  kAudioUnitScope_Input, 0, &callback, sizeof(callback)) == noErr &&
             AudioUnitInitialize(unit_) == noErr;
}

AudioOutput::~AudioOutput() {
    if (!unit_)
        return;
    stop();
    AudioUnitUninitialize(unit_);
    AudioComponentInstanceDispose(unit_);
}

bool AudioOutput::start() { return ready_ && AudioOutputUnitStart(unit_) == noErr; }

void AudioOutput::stop() {
    if (ready_)
        AudioOutputUnitStop(unit_);
}

OSStatus AudioOutput::render(void* preview, AudioUnitRenderActionFlags*, const AudioTimeStamp*,
                             UInt32, UInt32 frames, AudioBufferList* buffers) {
    static_cast<Preview*>(preview)->render(static_cast<float*>(buffers->mBuffers[0].mData),
                                           static_cast<float*>(buffers->mBuffers[1].mData),
                                           static_cast<int>(frames));
    return noErr;
}

} // namespace vst3host
