#include <public.sdk/source/main/moduleinit.h>

#include <chrono>
#include <thread>

// Longer than the patience of the checks in client/examples/sandbox_app.
static const Steinberg::ModuleInitializer waitForUser([] { std::this_thread::sleep_for(std::chrono::seconds(4)); });
