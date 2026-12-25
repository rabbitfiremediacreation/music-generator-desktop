#pragma once

#include "hosting/block_processor.h"

#include <functional>
#include <string>

namespace vst3host {

/// Send a WAV file through the plug-in as fast as possible. The result has the same length and
/// starts at the same sample, whatever latency the plug-in has. Reports progress from 0 to 1 on
/// the thread that processes. Call it on the main thread, whose event loop runs meanwhile.
void render(Plugin& plugin, const std::string& input, const std::string& output,
            const Timing& timing, const std::function<void(double)>& onProgress);

} // namespace vst3host
