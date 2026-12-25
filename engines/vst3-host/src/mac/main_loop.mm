#include "hosting/main_loop.h"

#import <AppKit/AppKit.h>

#include <exception>
#include <thread>

namespace vst3host {
namespace {

/// Has to run on the main thread. The loop only notices the stop with the next event.
void stopLoop() {
    [NSApp stop:nil];
    [NSApp postEvent:[NSEvent otherEventWithType:NSEventTypeApplicationDefined
                                        location:NSZeroPoint
                                   modifierFlags:0
                                       timestamp:0
                                    windowNumber:0
                                         context:nil
                                         subtype:0
                                           data1:0
                                           data2:0]
             atStart:YES];
}

} // namespace

void runBeside(const std::function<void()>& work) {
    [NSApplication sharedApplication];
    std::exception_ptr failure;
    std::thread thread([&] {
        @autoreleasepool {
            try {
                work();
            } catch (...) {
                failure = std::current_exception();
            }
        }
        dispatch_async(dispatch_get_main_queue(), ^{ stopLoop(); });
    });
    [NSApp run];
    thread.join();
    if (failure)
        std::rethrow_exception(failure);
}

void runEvery(std::chrono::milliseconds interval, const std::function<bool()>& tick) {
    [NSApplication sharedApplication];
    NSTimer* const timer = [NSTimer timerWithTimeInterval:static_cast<double>(interval.count()) / 1000
                                                  repeats:YES
                                                    block:^(NSTimer* running) {
                                                      if (tick())
                                                          return;
                                                      [running invalidate];
                                                      stopLoop();
                                                    }];
    // Common modes keep the timer running while a menu or a dialog of the plug-in is open.
    [NSRunLoop.mainRunLoop addTimer:timer forMode:NSRunLoopCommonModes];
    [NSApp run];
}

} // namespace vst3host
