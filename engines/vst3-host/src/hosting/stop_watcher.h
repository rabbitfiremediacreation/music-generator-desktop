#pragma once

#include <functional>

namespace vst3host {

/// Follow the standard input on its own thread, which works even while a plug-in hangs. The line
/// "close" calls onClose. The end of the input means that the app is gone or no longer interested,
/// and ends this process at once.
void watchInput(std::function<void()> onClose);

} // namespace vst3host
