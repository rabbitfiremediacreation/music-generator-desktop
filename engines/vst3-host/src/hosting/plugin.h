#pragma once

#include "hosting/component_handler.h"

#include <pluginterfaces/gui/iplugview.h>
#include <pluginterfaces/vst/ivstaudioprocessor.h>
#include <pluginterfaces/vst/ivstcomponent.h>
#include <public.sdk/source/vst/hosting/connectionproxy.h>
#include <public.sdk/source/vst/hosting/module.h>

#include <memory>
#include <string>

namespace vst3host {

/// Names one effect: a bundle can hold several.
struct PluginId {
    std::string bundle;
    std::string classId;
};

/// Load the code of a bundle. Throws a Problem.
VST3::Hosting::Module::Ptr loadModule(const std::string& bundle);

/// One instance of an effect with a stereo input and output. All failures are thrown as a Problem.
class Plugin {
public:
    Plugin(VST3::Hosting::Module::Ptr module, const VST3::Hosting::ClassInfo& info);
    ~Plugin();
    Plugin(const Plugin&) = delete;
    Plugin& operator=(const Plugin&) = delete;

    /// Prepare for blocks of up to maxBlock samples and switch the effect on.
    void activate(Steinberg::Vst::ProcessModes mode, double rate);
    void deactivate();

    /// The delay of the active effect in samples.
    Steinberg::uint32 latency() const { return processor_->getLatencySamples(); }

    /// The settings of processor and controller in the format of .vstpreset files.
    std::string saveState() const;
    void loadState(const std::string& state);

    /// The window content of the plug-in, or null if it has none.
    Steinberg::IPtr<Steinberg::IPlugView> createView() const;

    Steinberg::Vst::IComponent& component() const { return *component_; }
    Steinberg::Vst::IAudioProcessor& processor() const { return *processor_; }
    /// Null for plug-ins without one.
    Steinberg::Vst::IEditController* controller() const { return controller_; }
    ComponentHandler& handler() const { return *handler_; }

    static constexpr Steinberg::int32 maxBlock = 512;

private:
    void createController();
    void connect();
    void useStereo();
    void terminate();

    VST3::Hosting::Module::Ptr module_;
    VST3::UID classId_;
    Steinberg::IPtr<ComponentHandler> handler_;
    Steinberg::IPtr<Steinberg::Vst::IComponent> component_;
    Steinberg::IPtr<Steinberg::Vst::IAudioProcessor> processor_;
    Steinberg::IPtr<Steinberg::Vst::IEditController> controller_;
    Steinberg::IPtr<Steinberg::Vst::ConnectionProxy> fromComponent_;
    Steinberg::IPtr<Steinberg::Vst::ConnectionProxy> fromController_;
    bool separateController_ = false;
    bool active_ = false;
};

/// Load a bundle and create one of its effects.
std::unique_ptr<Plugin> openPlugin(const PluginId& id);

} // namespace vst3host
