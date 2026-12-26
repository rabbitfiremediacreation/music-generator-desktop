#include "check.h"

#include <cstdio>
#include <vector>

namespace check {
namespace {

struct Entry {
    std::string name;
    std::function<void()> body;
};

std::vector<Entry>& entries() {
    static std::vector<Entry> all;
    return all;
}

} // namespace

Test::Test(const char* name, std::function<void()> body) { entries().push_back({name, std::move(body)}); }

int runAll(const std::string& filter) {
    int failures = 0;
    for (const auto& [name, body] : entries()) {
        if (name.find(filter) == std::string::npos)
            continue;
        try {
            body();
            std::printf("ok      %s\n", name.c_str());
        } catch (const std::exception& problem) {
            ++failures;
            std::printf("FAILED  %s: %s\n", name.c_str(), problem.what());
        }
        std::fflush(stdout);
    }
    return failures == 0 ? 0 : 1;
}

} // namespace check

int main(int count, char** arguments) { return check::runAll(count > 1 ? arguments[1] : ""); }
