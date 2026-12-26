#pragma once

#include "hosting/messages.h"

#include <memory>

namespace vst3host {

class LiveInput;
/// Start observing the app before the plug-in can open a licensing dialog.
std::shared_ptr<LiveInput> watchLiveInput();

/// The plug-in window may open and close many times while the same player keeps running.
void live(Plugin& plugin, const nlohmann::json& job, const std::shared_ptr<LiveInput>& input,
          Messages& messages);

} // namespace vst3host
