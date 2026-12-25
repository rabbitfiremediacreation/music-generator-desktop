#include "hosting/plugin.h"

#include "hosting/problem.h"

#include <public.sdk/source/common/memorystream.h>
#include <public.sdk/source/vst/hosting/hostclasses.h>
#include <public.sdk/source/vst/utility/stringconvert.h>
#include <public.sdk/source/vst/vstpresetfile.h>

#include <algorithm>
#include <filesystem>
#include <vector>

using namespace Steinberg;

namespace vst3host {
namespace {

class Host : public Vst::HostApplication {
public:
    tresult PLUGIN_API getName(Vst::String128 name) override {
        return Vst::StringConvert::convert("Music Generator", name) ? kResultOk : kInternalError;
    }
};

FUnknown* hostContext() {
    static Host host;
    return &host;
}

VST3::Hosting::ClassInfo findClass(const VST3::Hosting::Module& module, const std::string& id) {
    for (const auto& info : module.getFactory().classInfos())
        if (info.category() == kVstAudioEffectClass && info.ID().toString() == id)
            return info;
    throw Problem(problem::missing, "The bundle does not contain this effect.");
}

std::vector<Vst::SpeakerArrangement> arrangements(Vst::IComponent& component,
                                                  Vst::IAudioProcessor& processor,
                                                  Vst::BusDirection direction) {
    std::vector<Vst::SpeakerArrangement> result(
        static_cast<size_t>(component.getBusCount(Vst::kAudio, direction)));
    for (size_t bus = 0; bus < result.size(); ++bus)
        processor.getBusArrangement(direction, static_cast<int32>(bus), result[bus]);
    return result;
}

/// Use the main bus only. Further ones are side chains.
void activateMainBus(Vst::IComponent& component, Vst::BusDirection direction) {
    for (int32 bus = 0; bus < component.getBusCount(Vst::kAudio, direction); ++bus)
        component.activateBus(Vst::kAudio, direction, bus, bus == 0);
}

} // namespace

VST3::Hosting::Module::Ptr loadModule(const std::string& bundle) {
    if (!std::filesystem::exists(bundle))
        throw Problem(problem::missing, "The bundle does not exist.");
    std::string reason;
    auto module = VST3::Hosting::Module::create(bundle, reason);
    if (!module)
        throw Problem(problem::notLoaded, reason);
    module->getFactory().setHostContext(hostContext());
    return module;
}

std::unique_ptr<Plugin> openPlugin(const PluginId& id) {
    auto module = loadModule(id.bundle);
    const auto info = findClass(*module, id.classId);
    return std::make_unique<Plugin>(std::move(module), info);
}

Plugin::Plugin(VST3::Hosting::Module::Ptr module, const VST3::Hosting::ClassInfo& info)
    : module_(std::move(module)), classId_(info.ID()), handler_(owned(new ComponentHandler)) {
    component_ = module_->getFactory().createInstance<Vst::IComponent>(classId_);
    if (!component_ || component_->initialize(hostContext()) != kResultOk)
        throw Problem(problem::notLoaded, "The plug-in could not be started.");
    try {
        processor_ = U::cast<Vst::IAudioProcessor>(component_);
        if (!processor_)
            throw Problem(problem::notStereo, "The plug-in does not process audio.");
        createController();
        useStereo();
    } catch (...) {
        terminate();
        throw;
    }
}

Plugin::~Plugin() {
    deactivate();
    terminate();
}

/// Create the part with parameters and window, and give it the settings of the processor.
void Plugin::createController() {
    controller_ = U::cast<Vst::IEditController>(component_);
    TUID id;
    if (!controller_ && component_->getControllerClassId(id) == kResultOk) {
        controller_ = module_->getFactory().createInstance<Vst::IEditController>(VST3::UID(id));
        if (controller_ && controller_->initialize(hostContext()) != kResultOk) {
            controller_ = nullptr;
            throw Problem(problem::notLoaded, "The controls of the plug-in could not be started.");
        }
        separateController_ = controller_ != nullptr;
    }
    if (!controller_)
        return;
    controller_->setComponentHandler(handler_);
    if (separateController_)
        connect();
    MemoryStream state;
    if (component_->getState(&state) == kResultOk) {
        state.seek(0, IBStream::kIBSeekSet, nullptr);
        controller_->setComponentState(&state);
    }
}

/// Let both parts of the plug-in exchange messages. Not every plug-in offers this.
void Plugin::connect() {
    const auto component = U::cast<Vst::IConnectionPoint>(component_);
    const auto controller = U::cast<Vst::IConnectionPoint>(controller_);
    if (!component || !controller)
        return;
    fromComponent_ = owned(new Vst::ConnectionProxy(component));
    fromController_ = owned(new Vst::ConnectionProxy(controller));
    fromComponent_->connect(controller);
    fromController_->connect(component);
}

/// Ask for stereo on both main buses and leave every other bus as it is.
void Plugin::useStereo() {
    auto inputs = arrangements(*component_, *processor_, Vst::kInput);
    auto outputs = arrangements(*component_, *processor_, Vst::kOutput);
    if (inputs.empty() || outputs.empty())
        throw Problem(problem::notStereo, "The plug-in is not an effect with a stereo input and output.");
    inputs[0] = outputs[0] = Vst::SpeakerArr::kStereo;
    processor_->setBusArrangements(inputs.data(), static_cast<int32>(inputs.size()),
                                   outputs.data(), static_cast<int32>(outputs.size()));
    if (arrangements(*component_, *processor_, Vst::kInput)[0] != Vst::SpeakerArr::kStereo ||
        arrangements(*component_, *processor_, Vst::kOutput)[0] != Vst::SpeakerArr::kStereo)
        throw Problem(problem::notStereo, "The plug-in is not an effect with a stereo input and output.");
    activateMainBus(*component_, Vst::kInput);
    activateMainBus(*component_, Vst::kOutput);
}

void Plugin::activate(Vst::ProcessModes mode, double rate) {
    Vst::ProcessSetup setup{mode, Vst::kSample32, maxBlock, rate};
    if (processor_->canProcessSampleSize(Vst::kSample32) != kResultOk ||
        processor_->setupProcessing(setup) != kResultOk || component_->setActive(true) != kResultOk)
        throw Problem(problem::sampleRate, "The plug-in does not support the sample rate of this audio.");
    active_ = true;
}

void Plugin::deactivate() {
    if (active_)
        component_->setActive(false);
    active_ = false;
}

std::string Plugin::saveState() const {
    MemoryStream stream;
    if (!Vst::PresetFile::savePreset(&stream, FUID::fromTUID(classId_.data()), component_,
                                     controller_))
        throw Problem(problem::settings, "The plug-in could not save its settings.");
    return {stream.getData(), static_cast<size_t>(stream.getSize())};
}

void Plugin::loadState(const std::string& state) {
    MemoryStream stream(const_cast<char*>(state.data()), static_cast<TSize>(state.size()));
    if (!Vst::PresetFile::loadPreset(&stream, FUID::fromTUID(classId_.data()), component_,
                                     controller_))
        throw Problem(problem::settings, "The plug-in could not load the saved settings.");
}

IPtr<IPlugView> Plugin::createView() const {
    return controller_ ? owned(controller_->createView(Vst::ViewType::kEditor)) : nullptr;
}

void Plugin::terminate() {
    if (fromComponent_)
        fromComponent_->disconnect();
    if (fromController_)
        fromController_->disconnect();
    if (controller_)
        controller_->setComponentHandler(nullptr);
    if (separateController_)
        controller_->terminate();
    component_->terminate();
}

} // namespace vst3host
