#pragma once

#include <chrono>
#include <string>
#include <vector>

namespace vst3host {

/// How a child process ended.
struct ChildResult {
    enum class End { finished, crashed, timedOut };
    End end;
    /// The lines the child wrote.
    std::vector<std::string> lines;
};

/// Start this program again with one line of input and wait for it, but not longer than the limit.
ChildResult runChild(const std::string& request, std::chrono::milliseconds limit);

} // namespace vst3host
