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

namespace {

constexpr size_t loopLength = 3000;

Audio play(Preview& preview, int frames) {
    Audio audio{std::vector<float>(frames), std::vector<float>(frames)};
    preview.render(audio.left.data(), audio.right.data(), frames);
    return audio;
}

} // namespace

TEST("the excerpt plays in a loop") {
    const TemporaryFolder folder;
    const auto loop = noise(loopLength);
    write(folder.file("loop.wav"), loop);
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    Preview preview(*plugin, folder.file("loop.wav"), {});
    const auto played = play(preview, 10'000);
    for (size_t frame = testLatency; frame < 10'000; ++frame)
        CHECK(played.right[frame] == loop.right[(frame - testLatency) % loopLength]);
}

TEST("a change in the window is audible with the next block") {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(loopLength));
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    Preview preview(*plugin, folder.file("loop.wav"), {});
    play(preview, 5000);
    turn(*plugin, gainParameter, 0);
    const auto played = play(preview, 64);
    CHECK(played.left == std::vector<float>(64, 0.f));
}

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
    write(folder.file("loop.wav"), noise(loopLength));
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
