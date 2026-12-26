#include "hosting/child_process.h"

#include "hosting/problem.h"

#include <csignal>
#include <fcntl.h>
#include <mach-o/dyld.h>
#include <poll.h>
#include <spawn.h>
#include <sstream>
#include <sys/wait.h>
#include <unistd.h>

extern char** environ;

namespace vst3host {
namespace {

using Clock = std::chrono::steady_clock;

struct Pipe {
    Pipe() {
        int ends[2];
        if (pipe(ends) != 0)
            throw Problem(problem::internal, "The search for plug-ins could not start another process.");
        reader = ends[0];
        writer = ends[1];
        fcntl(reader, F_SETFD, FD_CLOEXEC);
        fcntl(writer, F_SETFD, FD_CLOEXEC);
    }
    ~Pipe() {
        close(reader);
        closeWriter();
    }
    void closeWriter() {
        if (writer >= 0)
            close(writer);
        writer = -1;
    }
    int reader, writer;
};

std::string ownPath() {
    std::string path(PATH_MAX, '\0');
    auto size = static_cast<uint32_t>(path.size());
    if (_NSGetExecutablePath(path.data(), &size) != 0)
        throw Problem(problem::internal, "The search for plug-ins could not start another process.");
    return path.c_str();
}

pid_t spawn(const Pipe& input, const Pipe& output) {
    auto path = ownPath();
    char* arguments[]{path.data(), nullptr};
    posix_spawn_file_actions_t actions;
    posix_spawn_file_actions_init(&actions);
    posix_spawn_file_actions_adddup2(&actions, input.reader, STDIN_FILENO);
    posix_spawn_file_actions_adddup2(&actions, output.writer, STDOUT_FILENO);
    pid_t child = 0;
    const auto error = posix_spawn(&child, path.c_str(), &actions, nullptr, arguments, environ);
    posix_spawn_file_actions_destroy(&actions);
    if (error != 0)
        throw Problem(problem::internal, "The search for plug-ins could not start another process.");
    return child;
}

/// Read until the other side closes. Returns false if that takes too long.
bool readAll(int reader, Clock::time_point deadline, std::string& text) {
    for (;;) {
        const auto left = std::chrono::duration_cast<std::chrono::milliseconds>(deadline - Clock::now());
        pollfd ready{reader, POLLIN, 0};
        if (left.count() <= 0 || poll(&ready, 1, static_cast<int>(left.count())) == 0)
            return false;
        char buffer[4096];
        const auto count = read(reader, buffer, sizeof(buffer));
        if (count == 0)
            return true;
        if (count > 0)
            text.append(buffer, static_cast<size_t>(count));
    }
}

std::vector<std::string> split(const std::string& text) {
    std::vector<std::string> lines;
    std::istringstream stream(text);
    for (std::string line; std::getline(stream, line);)
        lines.push_back(line);
    return lines;
}

} // namespace

ChildResult runChild(const std::string& request, std::chrono::milliseconds limit) {
    Pipe input, output;
    const auto child = spawn(input, output);
    output.closeWriter();
    const auto line = request + "\n";
    write(input.writer, line.data(), line.size());
    std::string text;
    const auto inTime = readAll(output.reader, Clock::now() + limit, text);
    if (!inTime)
        kill(child, SIGKILL);
    int status = 0;
    while (waitpid(child, &status, 0) < 0 && errno == EINTR) {
    }
    if (!inTime)
        return {ChildResult::End::timedOut, {}};
    auto lines = split(text);
    // The child always answers. One without an answer was ended by the plug-in.
    const auto answered = WIFEXITED(status) && !lines.empty();
    return {answered ? ChildResult::End::finished : ChildResult::End::crashed, std::move(lines)};
}

} // namespace vst3host
