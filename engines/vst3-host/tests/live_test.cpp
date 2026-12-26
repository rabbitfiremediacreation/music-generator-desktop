#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/live_audio.h"
#include "hosting/problem.h"

using namespace vst3host;

namespace {

std::string packet(const Audio& audio) {
    const auto bytes = audio.left.size() * sizeof(float);
    return std::string(reinterpret_cast<const char*>(audio.left.data()), bytes) +
           std::string(reinterpret_cast<const char*>(audio.right.data()), bytes);
}

} // namespace

TEST("the live insert keeps history across packets, applies edits and saves paused edits") {
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    LiveAudio insert(*plugin, 48000, {});
    CHECK(plugin->latency() == testLatency);
    const auto input = noise(testLatency);
    CHECK(insert.process(packet(input), 0, true) == std::string(packet(input).size(), 0));
    turn(*plugin, gainParameter, 0.5);
    auto half = input;
    for (auto* channel : {&half.left, &half.right})
        for (auto& sample : *channel)
            sample *= 0.5f;
    CHECK(insert.process(packet(input), testLatency, false) == packet(half));
    turn(*plugin, gainParameter, 0.25);
    const auto state = insert.save();
    const auto restored = openEffect("test-effects", "Delayed Gain");
    restored->loadState(state);
    CHECK(restored->controller()->getParamNormalized(gainParameter) == 0.25);
    LiveAudio next(*restored, 44100, {});
    next.process(packet(input), 0, true);
    for (auto* channel : {&half.left, &half.right})
        for (auto& sample : *channel)
            sample *= 0.5f;
    CHECK(next.process(packet(input), testLatency, false) == packet(half));
}

TEST("invalid packets and plug-in samples never reach the live bus") {
    const auto plugin = openEffect("test-effects", "No Numbers");
    LiveAudio insert(*plugin, 44100, {});
    for (const auto& data : {std::string(), std::string(7, 0), packet(noise(2049)), packet(noise(512))})
        CHECK(check::throws<Problem>([&] { insert.process(data, 0, false); }));
}
