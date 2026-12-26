#include "hosting/process.h"

#include <cstdlib>
#include <fcntl.h>
#include <io.h>

#include <windows.h>

#include <ole2.h>

namespace vst3host {
namespace {

/// The app reports crashes and missing libraries. Windows must not wait with a message of its own.
void silenceErrorDialogs() {
    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX);
}

/// The runtime library in many plug-ins looks at the standard input while it loads. That would
/// block, as another thread is always reading there. This process itself keeps its access.
void hideStandardInput() { SetStdHandle(STD_INPUT_HANDLE, nullptr); }

/// Return the standard output in a form that programs started by plug-ins do not inherit, and put
/// the error output in its place.
std::FILE* takeStandardOutput() {
    const auto process = GetCurrentProcess();
    HANDLE output = nullptr;
    DuplicateHandle(process, GetStdHandle(STD_OUTPUT_HANDLE), process, &output, 0, FALSE,
                    DUPLICATE_SAME_ACCESS);
    _dup2(_fileno(stderr), _fileno(stdout));
    return _fdopen(_open_osfhandle(reinterpret_cast<intptr_t>(output), _O_BINARY), "wb");
}

} // namespace

std::FILE* prepareProcess() {
    silenceErrorDialogs();
    hideStandardInput();
    OleInitialize(nullptr);
    return takeStandardOutput();
}

/// Every process may show windows here.
void allowWindows() {}

/// A normal end would wait for a plug-in that hangs while Windows loads it.
void endProcess(int code) {
    TerminateProcess(GetCurrentProcess(), static_cast<UINT>(code));
    std::abort();
}

} // namespace vst3host
