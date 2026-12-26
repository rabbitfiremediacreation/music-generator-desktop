#pragma once

#include "hosting/messages.h"
#include "hosting/plugin.h"

#include <atomic>
#include <string>

namespace vst3host {

struct EditRequest {
    /// The WAV file to play in a loop.
    std::string excerpt;
    std::string title;
    /// Neither show the window nor play sound. Lets the tests run everything else.
    bool hidden = false;
    Timing timing{};
};

/// Open the window of the plug-in and play the excerpt until the user closes the window or close
/// becomes true. The window may take long to open, as a dialog can come first. Reports the settings
/// shortly after every change and once more at the end.
void edit(Plugin& plugin, const EditRequest& request, const std::atomic<bool>& close,
          Messages& messages);

} // namespace vst3host
