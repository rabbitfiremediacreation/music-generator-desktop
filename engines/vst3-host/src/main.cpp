#include "hosting/edit_session.h"
#include "hosting/live_session.h"
#include "hosting/loading_signal.h"
#include "hosting/messages.h"
#include "hosting/problem.h"
#include "hosting/process.h"
#include "hosting/render.h"
#include "hosting/scan.h"
#include "hosting/stop_watcher.h"

#include <cstdlib>
#include <iostream>
#include <string>

// Runs one job, described by one JSON line on the standard input. See README.md for the messages.

using nlohmann::json;
using namespace vst3host;

namespace {

std::atomic<bool> closeRequested{false};

void runScan(const json& job, Messages& messages) {
    const std::chrono::duration<double> limit(job.at("seconds_per_bundle").get<double>());
    scan(job.at("folders"), std::chrono::duration_cast<std::chrono::milliseconds>(limit), messages);
}

/// Belongs to the search, which gives every bundle a process and a time limit.
void runInspect(const json& job, Messages& messages) {
    for (const auto& effect : inspect(job.at("bundle")))
        messages.effect(effect);
}

/// Look at one bundle and give the user all the time its dialogs need.
void runCheck(const json& job, Messages& messages) {
    if (!job.at("hidden"))
        allowWindows();
    for (const auto& effect : whileLoading(messages, [&] { return inspect(job.at("bundle")); }))
        messages.effect(effect);
}

std::unique_ptr<Plugin> open(const json& job) {
    auto plugin = openPlugin(readPluginId(job.at("plugin")));
    if (const auto state = readState(job); !state.empty())
        plugin->loadState(state);
    return plugin;
}

void runRender(const json& job, Messages& messages) {
    // Never taken apart: a crash while cleaning up would only spoil a finished file.
    auto& plugin = *open(job).release();
    render(plugin, job.at("input"), job.at("output"), readTiming(job),
           [&](double done) { messages.progress(done); });
}

void runEdit(const json& job, Messages& messages) {
    const EditRequest request{job.at("input"), job.at("title"), job.at("hidden"), readTiming(job)};
    if (!request.hidden)
        allowWindows();
    const auto plugin = whileLoading(messages, [&] { return open(job); });
    edit(*plugin, request, closeRequested, messages);
}

void run(const json& request, Messages& messages) {
    if (request.contains("live")) {
        const auto& job = request.at("live");
        auto input = watchLiveInput();
        if (!job.at("hidden"))
            allowWindows();
        const auto plugin = whileLoading(messages, [&] { return open(job); });
        live(*plugin, job, input, messages);
        return;
    }
    watchInput([] { closeRequested = true; });
    if (request.contains("scan"))
        runScan(request["scan"], messages);
    else if (request.contains("inspect"))
        runInspect(request["inspect"], messages);
    else if (request.contains("check"))
        runCheck(request["check"], messages);
    else if (request.contains("render"))
        runRender(request["render"], messages);
    else
        runEdit(request.at("edit"), messages);
}

} // namespace

int main() {
    Messages messages(prepareProcess());
    std::string line;
    std::getline(std::cin, line);
    try {
        run(json::parse(line), messages);
        messages.finished();
    } catch (const Problem& problem) {
        messages.error(problem.kind, problem.what());
        endProcess(EXIT_FAILURE);
    } catch (const std::exception& problem) {
        messages.error(problem::internal, problem.what());
        endProcess(EXIT_FAILURE);
    }
    endProcess(EXIT_SUCCESS);
}
