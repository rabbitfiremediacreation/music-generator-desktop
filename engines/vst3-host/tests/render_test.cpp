#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/problem.h"
#include "hosting/render.h"
#include "hosting/wave_file.h"

using namespace vst3host;

namespace {

std::string renderNoise(Plugin& plugin, const TemporaryFolder& folder, const char* output,
                        size_t frames = 100'000) {
    write(folder.file("in.wav"), noise(frames));
    render(plugin, folder.file("in.wav"), folder.file(output), {}, [](double) {});
    return bytes(folder.file(output));
}

} // namespace

TEST("a delayed effect returns the song with the same start and length") {
    const TemporaryFolder folder;
    // Shorter than the latency, whole blocks, and a rest.
    for (const size_t frames : {1, 1000, 1234, 5120, 48'001}) {
        const auto plugin = openEffect("test-effects", "Delayed Gain");
        renderNoise(*plugin, folder, "out.wav", frames);
        CHECK(plugin->latency() == testLatency);
        CHECK(read(folder.file("out.wav")) == noise(frames));
    }
}

TEST("plug-ins are told that the song is processed offline") {
    const TemporaryFolder folder;
    renderNoise(*openEffect("test-effects", "Offline Only"), folder, "out.wav");
    CHECK(read(folder.file("out.wav")) == read(folder.file("in.wav")));
}

TEST("plug-ins learn the tempo and their place in the song") {
    const TemporaryFolder folder;
    const auto plugin = openEffect("test-effects", "Beat Reader");
    write(folder.file("in.wav"), noise(100), 48000);
    render(*plugin, folder.file("in.wav"), folder.file("out.wav"), {90, 96'000}, [](double) {});
    const auto result = read(folder.file("out.wav"));
    CHECK(result.left[0] == 90 && result.right[0] == 3); // Two seconds at 90 beats per minute.
}

TEST("the result keeps the sample rate") {
    const TemporaryFolder folder;
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    write(folder.file("in.wav"), noise(5000), 44100);
    render(*plugin, folder.file("in.wav"), folder.file("out.wav"), {}, [](double) {});
    CHECK(WaveReader(folder.file("out.wav")).rate() == 44100);
}

TEST("progress grows up to 1") {
    const TemporaryFolder folder;
    write(folder.file("in.wav"), noise(100'000));
    double last = 0;
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    render(*plugin, folder.file("in.wav"), folder.file("out.wav"), {}, [&](double done) {
        CHECK(done > last);
        last = done;
    });
    CHECK(last == 1);
}

// Only effects of the SDK that clear their memory: "mda Dynamics" and "mda Overdrive" start with
// whatever the memory held before, so their results differ from time to time.
TEST("the same settings give the same file") {
    const TemporaryFolder folder;
    for (const auto* const name : {"mda Combo", "mda DubDelay"}) {
        const auto first = renderNoise(*openEffect("mda-vst3", name), folder, "first.wav");
        const auto second = renderNoise(*openEffect("mda-vst3", name), folder, "second.wav");
        CHECK(first == second);
        CHECK(first != bytes(folder.file("in.wav")));
    }
}

TEST("invalid audio of a plug-in is refused") {
    const TemporaryFolder folder;
    const auto plugin = openEffect("test-effects", "No Numbers");
    CHECK(check::throws<Problem>([&] { renderNoise(*plugin, folder, "out.wav"); }));
}
