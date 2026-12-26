#pragma once

#include <pluginterfaces/base/funknownimpl.h>
#include <pluginterfaces/vst/ivsteditcontroller.h>
#include <public.sdk/source/vst/utility/ringbuffer.h>

#include <atomic>

namespace vst3host {

struct ParameterValue {
    Steinberg::Vst::ParamID id = 0;
    Steinberg::Vst::ParamValue value = 0;
};

using ParameterQueue = Steinberg::OneReaderOneWriter::RingBuffer<ParameterValue>;

/// Receives what the plug-in reports from its window.
class ComponentHandler
    : public Steinberg::U::Implements<Steinberg::U::Directly<Steinberg::Vst::IComponentHandler,
                                                            Steinberg::Vst::IComponentHandler2>> {
public:
    ComponentHandler();

    /// Changes from the window on their way to the audio thread.
    ParameterQueue& edits() { return edits_; }
    /// Whether the state changed since the last call.
    bool takeChanged() { return changed_.exchange(false); }
    /// Whether the plug-in asked for a restart since the last call, for example for a new latency.
    bool takeRestart() { return restart_.exchange(false); }

    Steinberg::tresult PLUGIN_API beginEdit(Steinberg::Vst::ParamID id) override;
    Steinberg::tresult PLUGIN_API performEdit(Steinberg::Vst::ParamID id,
                                              Steinberg::Vst::ParamValue value) override;
    Steinberg::tresult PLUGIN_API endEdit(Steinberg::Vst::ParamID id) override;
    Steinberg::tresult PLUGIN_API restartComponent(Steinberg::int32 flags) override;

    Steinberg::tresult PLUGIN_API setDirty(Steinberg::TBool state) override;
    Steinberg::tresult PLUGIN_API requestOpenEditor(Steinberg::FIDString name) override;
    Steinberg::tresult PLUGIN_API startGroupEdit() override;
    Steinberg::tresult PLUGIN_API finishGroupEdit() override;

private:
    ParameterQueue edits_;
    std::atomic<bool> changed_{false};
    std::atomic<bool> restart_{false};
};

} // namespace vst3host
