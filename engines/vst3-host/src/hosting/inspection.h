#pragma once

#include <string>
#include <vector>

namespace vst3host {

/// What the app shows about an effect it can use.
struct Effect {
    std::string bundle;
    std::string classId;
    std::string name;
    std::string vendor;
    std::string version;
};

/// Load a bundle and list its effects with a stereo input and output. Runs foreign code, which
/// can crash or hang.
std::vector<Effect> inspect(const std::string& bundle);

} // namespace vst3host
