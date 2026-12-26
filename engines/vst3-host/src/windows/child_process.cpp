#include "hosting/child_process.h"

#include "hosting/problem.h"
#include "windows/handles.h"

#include <cstdlib>
#include <thread>

namespace vst3host {
namespace {

void require(bool success) {
    if (!success)
        throw Problem(problem::internal, "The search for plug-ins could not start another process.");
}

struct Pipe {
    Handle reader, writer;
};

/// Only the end for the child can be inherited.
Pipe createPipe(Handle Pipe::*own) {
    SECURITY_ATTRIBUTES inheritable{sizeof(inheritable), nullptr, TRUE};
    HANDLE reader = nullptr, writer = nullptr;
    require(CreatePipe(&reader, &writer, &inheritable, 0));
    Pipe pipe{Handle(reader), Handle(writer)};
    require(SetHandleInformation((pipe.*own).get(), HANDLE_FLAG_INHERIT, 0));
    return pipe;
}

/// Ends its process when its last handle closes, so also if this process crashes. Programs that a
/// plug-in starts, such as a browser for a login, do not belong to it.
Handle createJob() {
    Handle job(CreateJobObjectW(nullptr, nullptr));
    require(job != nullptr);
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits{};
    limits.BasicLimitInformation.LimitFlags =
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
    require(SetInformationJobObject(job.get(), JobObjectExtendedLimitInformation, &limits, sizeof(limits)));
    return job;
}

std::wstring ownPath() {
    std::wstring path(32'768, L'\0');
    path.resize(GetModuleFileNameW(nullptr, path.data(), static_cast<DWORD>(path.size())));
    require(!path.empty());
    return path;
}

Handle spawn(const Pipe& input, const Pipe& output) {
    STARTUPINFOW startup{};
    startup.cb = sizeof(startup);
    startup.dwFlags = STARTF_USESTDHANDLES;
    startup.hStdInput = input.reader.get();
    startup.hStdOutput = output.writer.get();
    startup.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    PROCESS_INFORMATION child{};
    require(CreateProcessW(ownPath().c_str(), nullptr, nullptr, nullptr, TRUE, CREATE_NO_WINDOW,
                           nullptr, nullptr, &startup, &child));
    CloseHandle(child.hThread);
    return Handle(child.hProcess);
}

/// Read until the other side closes.
std::string readAll(HANDLE reader) {
    std::string text;
    char buffer[4096];
    for (DWORD count = 0; ReadFile(reader, buffer, sizeof(buffer), &count, nullptr);)
        text.append(buffer, count);
    return text;
}

/// A crash leaves the code of its exception.
bool endedItself(HANDLE process) {
    DWORD code = 0;
    GetExitCodeProcess(process, &code);
    return code == EXIT_SUCCESS || code == EXIT_FAILURE;
}

} // namespace

ChildResult runChild(const std::string& request, std::chrono::milliseconds limit) {
    auto input = createPipe(&Pipe::writer), output = createPipe(&Pipe::reader);
    const auto job = createJob();
    const auto child = spawn(input, output);
    require(AssignProcessToJobObject(job.get(), child.get()));
    input.reader.reset();
    output.writer.reset();
    const auto line = request + "\n";
    DWORD written = 0;
    WriteFile(input.writer.get(), line.data(), static_cast<DWORD>(line.size()), &written, nullptr);
    std::string text;
    std::thread reading([&] { text = readAll(output.reader.get()); });
    const auto inTime = WaitForSingleObject(child.get(), static_cast<DWORD>(limit.count())) == WAIT_OBJECT_0;
    if (!inTime)
        TerminateJobObject(job.get(), EXIT_FAILURE);
    reading.join();
    if (!inTime)
        return {ChildResult::End::timedOut, {}};
    const auto answered = endedItself(child.get()) && !text.empty();
    return {answered ? ChildResult::End::finished : ChildResult::End::crashed, std::move(text)};
}

} // namespace vst3host
