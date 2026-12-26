#pragma once

#include <memory>

#include <windows.h>

namespace vst3host {

struct CloseIt {
    void operator()(HANDLE handle) const { CloseHandle(handle); }
};

/// A handle of Windows that is closed with its owner. Empty handles are null.
using Handle = std::unique_ptr<void, CloseIt>;

} // namespace vst3host
