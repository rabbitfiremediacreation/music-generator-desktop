#include "hosting/component_handler.h"

using namespace Steinberg;

namespace vst3host {
namespace {

/// Enough for a plug-in that sets all its parameters at once, for example with a preset.
constexpr size_t queuedEdits = 16384;

} // namespace

ComponentHandler::ComponentHandler() : edits_(queuedEdits) {}

tresult PLUGIN_API ComponentHandler::beginEdit(Vst::ParamID) { return kResultOk; }

tresult PLUGIN_API ComponentHandler::performEdit(Vst::ParamID id, Vst::ParamValue value) {
    changed_ = true;
    return edits_.push(ParameterValue{id, value}) ? kResultOk : kResultFalse;
}

tresult PLUGIN_API ComponentHandler::endEdit(Vst::ParamID) { return kResultOk; }

tresult PLUGIN_API ComponentHandler::restartComponent(int32 flags) {
    if (flags & (Vst::kReloadComponent | Vst::kIoChanged | Vst::kLatencyChanged))
        restart_ = true;
    changed_ = true;
    return kResultOk;
}

tresult PLUGIN_API ComponentHandler::setDirty(TBool state) {
    if (state)
        changed_ = true;
    return kResultOk;
}

tresult PLUGIN_API ComponentHandler::requestOpenEditor(FIDString) { return kNotImplemented; }
tresult PLUGIN_API ComponentHandler::startGroupEdit() { return kResultOk; }
tresult PLUGIN_API ComponentHandler::finishGroupEdit() { return kResultOk; }

} // namespace vst3host
