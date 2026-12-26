#pragma once

#include "hosting/messages.h"

#include <chrono>
#include <string>
#include <vector>

namespace vst3host {

/// All VST 3 bundles in the usual folders and the given ones, each once.
std::vector<std::string> findBundles(const std::vector<std::string>& folders);

/// Report every usable effect. Each bundle is loaded in a process of its own, so one that crashes
/// or hangs is reported as failed and the scan goes on.
void scan(const std::vector<std::string>& folders, std::chrono::milliseconds limit,
          Messages& messages);

} // namespace vst3host
