#pragma once

#include <chrono>
#include <string>

namespace vst3host {

/// How a child process ended.
struct ChildResult {
    enum class End { finished, crashed, timedOut };
    End end;
    /// What the child wrote.
    std::string output;
};

/// Start this program again with one line of input and wait for it, but not longer than the limit.
ChildResult runChild(const std::string& request, std::chrono::milliseconds limit);

} // namespace vst3host
