#pragma once

#include "hosting/plugin.h"

#include <pluginterfaces/vst/ivstprocesscontext.h>
#include <public.sdk/source/vst/hosting/parameterchanges.h>
#include <public.sdk/source/vst/hosting/processdata.h>

namespace vst3host {

/// Sends audio through an active plug-in, block by block. Everything it needs is allocated up
/// front, so process() is safe on an audio thread.
class BlockProcessor {
public:
    BlockProcessor(Plugin& plugin, Steinberg::Vst::ProcessModes mode, double rate);

    /// Tell the plug-in that processing starts or ends. Belongs to the thread of process().
    void start();
    void stop();

    /// Process up to Plugin::maxBlock samples. position is the place in the song.
    bool process(const float* const input[2], float* const output[2], Steinberg::int32 frames,
                 Steinberg::int64 position) noexcept;

    /// Values the plug-in reported while processing, for the meters in its window.
    ParameterQueue& reported() { return reported_; }

private:
    void takeEdits() noexcept;
    void reportValues() noexcept;

    Plugin& plugin_;
    Steinberg::Vst::HostProcessData data_;
    Steinberg::Vst::ProcessContext context_{};
    Steinberg::Vst::ParameterChanges changes_;
    Steinberg::Vst::ParameterChanges results_;
    ParameterQueue reported_;
};

} // namespace vst3host
