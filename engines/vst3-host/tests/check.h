#pragma once

#include <functional>
#include <stdexcept>
#include <string>

// A few lines instead of a test framework.

namespace check {

struct Test {
    Test(const char* name, std::function<void()> body);
};

/// Run all tests whose name contains the filter. Returns the exit code.
int runAll(const std::string& filter);

[[noreturn]] inline void fail(const char* condition, const char* file, int line) {
    throw std::runtime_error(std::string(condition) + " (" + file + ":" + std::to_string(line) + ")");
}

template <typename Exception, typename Body>
bool throws(Body&& body) {
    try {
        body();
    } catch (const Exception&) {
        return true;
    }
    return false;
}

} // namespace check

#define CHECK(condition) \
    do { \
        if (!(condition)) \
            check::fail(#condition, __FILE__, __LINE__); \
    } while (false)

#define JOIN_(a, b) a##b
#define JOIN(a, b) JOIN_(a, b)
#define TEST(name) \
    static void JOIN(test, __LINE__)(); \
    static const check::Test JOIN(entry, __LINE__)(name, JOIN(test, __LINE__)); \
    static void JOIN(test, __LINE__)()
