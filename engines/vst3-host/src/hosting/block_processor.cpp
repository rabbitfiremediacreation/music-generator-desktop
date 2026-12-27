#include "hosting/block_processor.h"

#include <algorithm>
#include <cstring>

using namespace Steinberg;

namespace vst3host {
namespace {

constexpr size_t queuedReports = 4096;

int32 parameterCount(const Plugin& plugin) {
    return plugin.controller() ? plugin.controller()->getParameterCount() : 0;
}

/// The buffers come uninitialised, and nobody else writes to those of the side chains.
void silence(Vst::AudioBusBuffers* buses, int32 count) {
    for (int32 bus = 0; bus < count; ++bus)
        for (int32 channel = 0; channel < buses[bus].numChannels; ++channel)
            std::fill_n(buses[bus].channelBuffers32[channel], Plugin::maxBlock, 0.f);
}

} // namespace

BlockProcessor::BlockProcessor(Plugin& plugin, Vst::ProcessModes mode, double rate, const Timing& timing)
    : plugin_(plugin),
      timing_(timing),
      changes_(parameterCount(plugin)),
      results_(parameterCount(plugin)),
      reported_(queuedReports) {
    data_.prepare(plugin.component(), Plugin::maxBlock, Vst::kSample32);
    silence(data_.inputs, data_.numInputs);
    silence(data_.outputs, data_.numOutputs);
    data_.processMode = mode;
    data_.processContext = &context_;
    data_.inputParameterChanges = &changes_;
    data_.outputParameterChanges = &results_;
    context_.state = Vst::ProcessContext::kPlaying | Vst::ProcessContext::kTempoValid |
                     Vst::ProcessContext::kTimeSigValid | Vst::ProcessContext::kProjectTimeMusicValid |
                     Vst::ProcessContext::kContTimeValid;
    context_.sampleRate = rate;
    context_.tempo = timing.tempo;
    context_.timeSigNumerator = context_.timeSigDenominator = 4;
}

void BlockProcessor::start() { plugin_.processor().setProcessing(true); }
void BlockProcessor::stop() { plugin_.processor().setProcessing(false); }

void BlockProcessor::updateController() {
    ParameterValue value;
    while (reported_.pop(value))
        if (plugin_.controller())
            plugin_.controller()->setParamNormalized(value.id, value.value);
}

bool BlockProcessor::process(const float* const input[2], float* const output[2], int32 frames,
                             int64 position) noexcept {
    const auto bytes = static_cast<size_t>(frames) * sizeof(float);
    data_.numSamples = frames;
    data_.inputs[0].silenceFlags = data_.outputs[0].silenceFlags = 0;
    for (int channel = 0; channel < 2; ++channel) {
        std::memcpy(data_.inputs[0].channelBuffers32[channel], input[channel], bytes);
        std::memset(data_.outputs[0].channelBuffers32[channel], 0, bytes);
    }
    context_.projectTimeSamples = timing_.start + position;
    context_.projectTimeMusic =
        static_cast<double>(context_.projectTimeSamples) / context_.sampleRate * timing_.tempo / 60;
    takeEdits();
    if (frames == 0 && changes_.getParameterCount() == 0)
        return true;
    const auto done = plugin_.processor().process(data_) == kResultOk;
    for (int channel = 0; channel < 2; ++channel)
        std::memcpy(output[channel], data_.outputs[0].channelBuffers32[channel], bytes);
    context_.continousTimeSamples += frames;
    reportValues();
    return done;
}

/// Hand over the changes from the window. The last value of a parameter wins.
void BlockProcessor::takeEdits() noexcept {
    changes_.clearQueue();
    ParameterValue edit;
    while (plugin_.handler().edits().pop(edit)) {
        int32 index = 0;
        changes_.addParameterData(edit.id, index)->addPoint(0, edit.value, index);
    }
}

void BlockProcessor::reportValues() noexcept {
    for (int32 index = 0; index < results_.getParameterCount(); ++index) {
        auto* const values = results_.getParameterData(index);
        ParameterValue value{values->getParameterId(), 0};
        int32 offset = 0;
        if (values->getPoint(values->getPointCount() - 1, offset, value.value) == kResultOk)
            reported_.push(value);
    }
    results_.clearQueue();
}

} // namespace vst3host
