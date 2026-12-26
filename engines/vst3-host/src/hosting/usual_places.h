#pragma once

#include <string>
#include <vector>

namespace vst3host {

/// Where VST 3 plug-ins usually are on this system: folders to search, or bundles found in them.
std::vector<std::string> usualPlaces();

} // namespace vst3host
