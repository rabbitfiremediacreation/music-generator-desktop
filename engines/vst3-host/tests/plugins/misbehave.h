#pragma once

#include <chrono>
#include <thread>

/// Write to an address that no process may use.
inline void crash() { *static_cast<volatile int*>(nullptr) = 0; }

[[noreturn]] inline void hang() {
    for (;;)
        std::this_thread::sleep_for(std::chrono::hours(1));
}
