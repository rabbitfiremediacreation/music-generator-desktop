#include "audio_thread_guard.h"
#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/preview.h"

#include <atomic>
#include <cstdlib>
#include <mutex>
#include <thread>

using namespace vst3host;

TEST("the guard notices locks and allocations") {
    std::mutex mutex;
    const AudioThreadGuard guard;
    void* volatile memory = std::malloc(64);
    std::free(memory);
    CHECK(guard.violations() == 2);
    mutex.lock();
    mutex.unlock();
    CHECK(guard.violations() == 3);
}

/// Changes parameters on one thread while another one plays, like window and sound card.
void playWhileTurning(const std::string& bundle, const std::string& name) {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(3000));
    const auto plugin = openEffect(bundle, name);
    Preview preview(*plugin, folder.file("loop.wav"), {});
    std::atomic<bool> done{false};
    int violations = -1;
    std::thread audio([&] {
        std::vector<float> left(441), right(441);
        const AudioThreadGuard guard;
        for (int round = 0; round < 20'000; ++round)
            preview.render(left.data(), right.data(), 441);
        violations = guard.violations();
        done = true;
    });
    const auto count = plugin->controller()->getParameterCount();
    for (int step = 0; !done; ++step) {
        Steinberg::Vst::ParameterInfo info;
        plugin->controller()->getParameterInfo(step % count, info);
        turn(*plugin, info.id, step % 100 / 100.0);
        std::this_thread::sleep_for(std::chrono::microseconds(50));
    }
    audio.join();
    CHECK(violations == 0);
}

TEST("the audio thread neither locks nor allocates") {
    playWhileTurning("test-effects", "Delayed Gain");
    playWhileTurning("mda-vst3", "mda Dynamics");
}
