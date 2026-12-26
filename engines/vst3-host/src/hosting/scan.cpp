#include "hosting/scan.h"

#include "hosting/child_process.h"
#include "hosting/problem.h"
#include "hosting/usual_places.h"

#include <filesystem>
#include <set>
#include <sstream>

namespace fs = std::filesystem;
using nlohmann::json;

namespace vst3host {
namespace {

constexpr auto extension = ".vst3";

/// Search a folder and everything below it, but not inside bundles.
void findIn(const fs::path& folder, std::set<std::string>& found) {
    if (folder.extension() == extension) {
        found.insert(fs::weakly_canonical(folder).string());
        return;
    }
    std::error_code error;
    constexpr auto options = fs::directory_options::skip_permission_denied;
    for (fs::recursive_directory_iterator entry(folder, options, error), end; !error && entry != end;
         entry.increment(error)) {
        if (entry->path().extension() != extension)
            continue;
        found.insert(fs::weakly_canonical(entry->path()).string());
        entry.disable_recursion_pending();
    }
}

void report(const std::string& bundle, const ChildResult& result, Messages& messages) {
    switch (result.end) {
    case ChildResult::End::crashed:
        return messages.failed(bundle, problem::crashed, "");
    case ChildResult::End::timedOut:
        return messages.failed(bundle, problem::hung, "");
    case ChildResult::End::finished:
        break;
    }
    std::istringstream lines(result.output);
    for (std::string line; std::getline(lines, line);) {
        const auto message = json::parse(line);
        if (message.contains("error"))
            messages.failed(bundle, message["error"]["problem"], message["error"]["detail"]);
        else if (message.contains("effect"))
            messages.send(message);
    }
}

} // namespace

std::vector<std::string> findBundles(const std::vector<std::string>& folders) {
    std::set<std::string> found;
    for (const auto& place : usualPlaces())
        findIn(place, found);
    for (const auto& folder : folders)
        findIn(folder, found);
    return {found.begin(), found.end()};
}

void scan(const std::vector<std::string>& folders, std::chrono::milliseconds limit,
          Messages& messages) {
    for (const auto& bundle : findBundles(folders)) {
        const json request{{"inspect", {{"bundle", bundle}}}};
        report(bundle, runChild(request.dump(), limit), messages);
        messages.alive();
    }
}

} // namespace vst3host
