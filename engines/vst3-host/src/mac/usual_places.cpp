#include "hosting/usual_places.h"

#include <public.sdk/source/vst/hosting/module.h>

namespace vst3host {

std::vector<std::string> usualPlaces() { return VST3::Hosting::Module::getModulePaths(); }

} // namespace vst3host
