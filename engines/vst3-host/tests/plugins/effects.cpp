#include "effect_ids.h"
#include "slider_view.h"

#include <base/source/fstreamer.h>
#include <pluginterfaces/vst/ivstparameterchanges.h>
#include <pluginterfaces/vst/ivstprocesscontext.h>
#include <public.sdk/source/main/pluginfactory.h>
#include <public.sdk/source/vst/vstaudioeffect.h>

#include <algorithm>
#include <csignal>
#include <limits>
#include <unistd.h>
#include <vector>

using namespace Steinberg;
using namespace Steinberg::Vst;

namespace {

const FUID controllerId(0x37600001, 0x4d474b48, 0x9b2ac1f0, 0x00000001);

/// Delays the audio by a latency it reports, and multiplies it with its gain parameter.
class DelayedGain : public AudioEffect {
public:
    DelayedGain() { setControllerClass(controllerId); }
    static FUnknown* create(void*) { return static_cast<IAudioProcessor*>(new DelayedGain); }

    tresult PLUGIN_API initialize(FUnknown* context) override {
        const auto result = AudioEffect::initialize(context);
        addAudioInput(STR16("Input"), SpeakerArr::kStereo);
        addAudioOutput(STR16("Output"), SpeakerArr::kStereo);
        return result;
    }

    uint32 PLUGIN_API getLatencySamples() override { return testLatency; }

    tresult PLUGIN_API setActive(TBool state) override {
        for (auto& channel : delayed_)
            channel.assign(testLatency, 0.f);
        place_ = 0;
        return AudioEffect::setActive(state);
    }

    tresult PLUGIN_API process(ProcessData& data) override {
        takeGain(data.inputParameterChanges);
        for (int32 frame = 0; frame < data.numSamples; ++frame) {
            for (int channel = 0; channel < 2; ++channel) {
                auto& slot = delayed_[channel][place_];
                const auto sample = data.inputs[0].channelBuffers32[channel][frame];
                data.outputs[0].channelBuffers32[channel][frame] = slot * static_cast<float>(gain_);
                slot = sample;
            }
            place_ = (place_ + 1) % testLatency;
        }
        return kResultOk;
    }

    tresult PLUGIN_API setState(IBStream* state) override {
        return IBStreamer(state, kLittleEndian).readDouble(gain_) ? kResultOk : kResultFalse;
    }

    tresult PLUGIN_API getState(IBStream* state) override {
        return IBStreamer(state, kLittleEndian).writeDouble(gain_) ? kResultOk : kResultFalse;
    }

private:
    void takeGain(IParameterChanges* changes) {
        for (int32 index = 0; changes && index < changes->getParameterCount(); ++index) {
            auto* const values = changes->getParameterData(index);
            int32 offset = 0;
            if (values->getParameterId() == gainParameter)
                values->getPoint(values->getPointCount() - 1, offset, gain_);
        }
    }

    std::vector<float> delayed_[2];
    size_t place_ = 0;
    double gain_ = 1;
};

/// Has a state of its own besides the gain: how often it was changed in the window.
class Controller : public EditController {
public:
    static FUnknown* create(void*) { return static_cast<IEditController*>(new Controller); }

    tresult PLUGIN_API initialize(FUnknown* context) override {
        const auto result = EditController::initialize(context);
        parameters.addParameter(STR16("Gain"), nullptr, 0, 1, ParameterInfo::kCanAutomate, gainParameter);
        return result;
    }

    tresult PLUGIN_API setComponentState(IBStream* state) override {
        double gain = 0;
        if (!IBStreamer(state, kLittleEndian).readDouble(gain))
            return kResultFalse;
        return setParamNormalized(gainParameter, gain);
    }

    tresult PLUGIN_API setState(IBStream* state) override {
        return IBStreamer(state, kLittleEndian).readInt32(changes_) ? kResultOk : kResultFalse;
    }

    tresult PLUGIN_API getState(IBStream* state) override {
        return IBStreamer(state, kLittleEndian).writeInt32(changes_) ? kResultOk : kResultFalse;
    }

    tresult performEdit(ParamID id, ParamValue value) override {
        ++changes_;
        return EditController::performEdit(id, value);
    }

    IPlugView* PLUGIN_API createView(FIDString) override { return createSliderView(this, gainParameter); }

private:
    int32 changes_ = 0;
};

/// Works until it gets audio, then does something no plug-in should do.
template <void (*misbehave)(ProcessData&)>
class Misbehaving : public DelayedGain {
public:
    static FUnknown* create(void*) { return static_cast<IAudioProcessor*>(new Misbehaving); }

    tresult PLUGIN_API process(ProcessData& data) override {
        misbehave(data);
        return kResultOk;
    }
};

void crash(ProcessData&) { std::raise(SIGSEGV); }

void hang(ProcessData&) {
    for (;;)
        pause();
}

void returnNoNumbers(ProcessData& data) {
    data.outputs[0].channelBuffers32[0][0] = std::numeric_limits<float>::quiet_NaN();
}

/// Refuses to work for a host that does not announce offline processing everywhere.
class OfflineOnly : public DelayedGain {
public:
    static FUnknown* create(void*) { return static_cast<IAudioProcessor*>(new OfflineOnly); }

    tresult PLUGIN_API process(ProcessData& data) override {
        const auto offline = processSetup.processMode == kOffline && data.processMode == kOffline;
        return offline ? DelayedGain::process(data) : kResultFalse;
    }
};

/// Returns the tempo on the left and the current quarter note on the right.
class BeatReader : public AudioEffect {
public:
    BeatReader() { setControllerClass(controllerId); }
    static FUnknown* create(void*) { return static_cast<IAudioProcessor*>(new BeatReader); }

    tresult PLUGIN_API initialize(FUnknown* context) override {
        const auto result = AudioEffect::initialize(context);
        addAudioInput(STR16("Input"), SpeakerArr::kStereo);
        addAudioOutput(STR16("Output"), SpeakerArr::kStereo);
        return result;
    }

    tresult PLUGIN_API process(ProcessData& data) override {
        auto** const output = data.outputs[0].channelBuffers32;
        std::fill_n(output[0], data.numSamples, static_cast<float>(data.processContext->tempo));
        std::fill_n(output[1], data.numSamples, static_cast<float>(data.processContext->projectTimeMusic));
        return kResultOk;
    }
};

/// Refuses stereo, so the host must not offer it.
class MonoOnly : public DelayedGain {
public:
    static FUnknown* create(void*) { return static_cast<IAudioProcessor*>(new MonoOnly); }

    tresult PLUGIN_API initialize(FUnknown* context) override {
        const auto result = AudioEffect::initialize(context);
        addAudioInput(STR16("Input"), SpeakerArr::kMono);
        addAudioOutput(STR16("Output"), SpeakerArr::kMono);
        return result;
    }

    tresult PLUGIN_API setBusArrangements(SpeakerArrangement*, int32, SpeakerArrangement*, int32) override {
        return kResultFalse;
    }
};

} // namespace

#define EFFECT(number, name, type) \
    DEF_CLASS2(INLINE_UID(0x37600002, 0x4d474b48, 0x9b2ac1f0, number), PClassInfo::kManyInstances, \
               kVstAudioEffectClass, name, Vst::kDistributable, Vst::PlugType::kFx, "1.2.3", \
               kVstVersionString, type::create)

BEGIN_FACTORY_DEF("Music Generator Tests", "", "")
EFFECT(1, "Delayed Gain", DelayedGain)
EFFECT(2, "Crash", Misbehaving<crash>)
EFFECT(3, "Hang", Misbehaving<hang>)
EFFECT(4, "No Numbers", Misbehaving<returnNoNumbers>)
EFFECT(5, "Mono Only", MonoOnly)
EFFECT(6, "Offline Only", OfflineOnly)
EFFECT(7, "Beat Reader", BeatReader)
DEF_CLASS2(INLINE_UID_FROM_FUID(controllerId), PClassInfo::kManyInstances, kVstComponentControllerClass,
           "Controller", 0, "", "1.2.3", kVstVersionString, Controller::create)
END_FACTORY
