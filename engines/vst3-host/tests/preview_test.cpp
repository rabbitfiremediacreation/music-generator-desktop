#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/preview.h"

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
