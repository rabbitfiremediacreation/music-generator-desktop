#include "hosting/inspection.h"

#include "hosting/plugin.h"
#include "hosting/problem.h"

#include <algorithm>

namespace vst3host {
namespace {

bool isInstrument(const VST3::Hosting::ClassInfo& info) {
    const auto& kinds = info.subCategories();
    const auto has = [&](const char* kind) { return std::ranges::find(kinds, kind) != kinds.end(); };
    return has("Instrument") && !has("Fx");
}

/// Only an instance knows whether it can process stereo.
bool processesStereo(const VST3::Hosting::Module::Ptr& module, const VST3::Hosting::ClassInfo& info) {
    try {
        Plugin plugin(module, info);
        return true;
    } catch (const Problem&) {
        return false;
    }
}

} // namespace

std::vector<Effect> inspect(const std::string& bundle) {
    const auto module = loadModule(bundle);
    const auto maker = module->getFactory().info().vendor();
    std::vector<Effect> effects;
    for (const auto& info : module->getFactory().classInfos()) {
        if (info.category() != kVstAudioEffectClass || isInstrument(info) ||
            !processesStereo(module, info))
            continue;
        effects.push_back({bundle, info.ID().toString(), info.name(),
                           info.vendor().empty() ? maker : info.vendor(), info.version()});
    }
    return effects;
}

} // namespace vst3host
