#pragma once

#include <chrono>
#include <functional>

namespace vst3host {

/// Run the event loop of the main thread, which plug-ins expect in every host, until work has
/// returned on a thread of its own. Passes on what work throws.
void runBeside(const std::function<void()>& work);

/// Run the event loop of the main thread and call tick regularly until it
/// returns false. Dialogs that are still open then are closed first.
void runEvery(std::chrono::milliseconds interval, const std::function<bool()>& tick);

} // namespace vst3host
