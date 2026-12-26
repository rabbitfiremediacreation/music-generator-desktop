#pragma once

#include <cstdio>

namespace vst3host {

/// Set up this process before the first plug-in loads, and return where messages for the app go.
/// What a plug-in prints goes to the error output instead.
std::FILE* prepareProcess();

/// Let this process show windows and take text, without an entry in the Dock. Call it before a
/// plug-in loads, which may already ask for a login or a licence.
void allowWindows();

/// End this process at once, without the cleanup of a normal exit, where the code of loaded
/// plug-ins tends to crash or hang.
[[noreturn]] void endProcess(int code);

} // namespace vst3host
