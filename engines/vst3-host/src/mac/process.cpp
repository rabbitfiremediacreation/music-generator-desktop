#include "hosting/process.h"

#include <cstdlib>
#include <fcntl.h>
#include <unistd.h>

namespace vst3host {

std::FILE* prepareProcess() {
    const auto output = fcntl(STDOUT_FILENO, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
    dup2(STDERR_FILENO, STDOUT_FILENO);
    return fdopen(output, "w");
}

void endProcess(int code) { std::_Exit(code); }

} // namespace vst3host
