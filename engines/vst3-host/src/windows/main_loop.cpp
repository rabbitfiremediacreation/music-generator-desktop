#include "hosting/main_loop.h"

#include <exception>
#include <thread>

#include <windows.h>

namespace vst3host {
namespace {

/// Windows only creates the queue of a thread, which others can post to, once it is asked for messages.
void createMessageQueue() {
    MSG message;
    PeekMessageW(&message, nullptr, 0, 0, PM_NOREMOVE);
}

/// Runs until the message to quit. Dialogs have loops of their own, which pass this message on.
void runLoop() {
    MSG message;
    while (GetMessageW(&message, nullptr, 0, 0) > 0) {
        TranslateMessage(&message);
        DispatchMessageW(&message);
    }
}

/// What the timer calls. It also runs inside the loops of menus and dialogs.
struct Ticking {
    const std::function<bool()>& tick;
    std::exception_ptr failure;
};

Ticking* ticking = nullptr;

/// Windows would swallow an exception that leaves this function.
void CALLBACK onTimer(HWND, UINT, UINT_PTR, DWORD) {
    try {
        if (!ticking->failure && ticking->tick())
            return;
    } catch (...) {
        ticking->failure = std::current_exception();
    }
    PostQuitMessage(0);
}

} // namespace

void runBeside(const std::function<void()>& work) {
    createMessageQueue();
    std::exception_ptr failure;
    std::thread thread([&, loop = GetCurrentThreadId()] {
        try {
            work();
        } catch (...) {
            failure = std::current_exception();
        }
        PostThreadMessageW(loop, WM_QUIT, 0, 0);
    });
    runLoop();
    thread.join();
    if (failure)
        std::rethrow_exception(failure);
}

void runEvery(std::chrono::milliseconds interval, const std::function<bool()>& tick) {
    Ticking current{tick, nullptr};
    ticking = &current;
    const auto timer = SetTimer(nullptr, 0, static_cast<UINT>(interval.count()), onTimer);
    runLoop();
    KillTimer(nullptr, timer);
    if (current.failure)
        std::rethrow_exception(current.failure);
}

} // namespace vst3host
