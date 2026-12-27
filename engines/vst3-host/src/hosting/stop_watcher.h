#pragma once

#include <functional>
#include <string>

namespace vst3host {

/// Follow the standard input on its own thread, which works even while a plug-in hangs. The line
/// "close" calls onClose. The end of the input means that the app is gone or no longer interested,
/// and ends this process at once. Live jobs receive other lines on that same pipe thread.
void watchInput(std::function<void()> onClose, std::function<void(std::string)> onLine = {});

} // namespace vst3host
