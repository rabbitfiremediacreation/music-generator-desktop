#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/preview.h"
#include "hosting/problem.h"
#include "hosting/render.h"

#include <cmath>

using namespace vst3host;

namespace {

/// Turn the gain down as in the window and save.
std::string stateWithGain(double gain, const TemporaryFolder& folder) {
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    write(folder.file("loop.wav"), noise(4800));
    Preview preview(*plugin, folder.file("loop.wav"), {});
    turn(*plugin, gainParameter, gain);
    preview.flush();
    return plugin->saveState();
}

} // namespace

TEST("saved settings return in both parts of the plug-in and in the audio") {
    const TemporaryFolder folder;
    const auto state = stateWithGain(0.25, folder);
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    CHECK(plugin->controller()->getParamNormalized(gainParameter) == 1);
    plugin->loadState(state);
    CHECK(plugin->controller()->getParamNormalized(gainParameter) == 0.25);
    CHECK(plugin->saveState() == state);
    write(folder.file("in.wav"), noise(10'000));
    render(*plugin, folder.file("in.wav"), folder.file("out.wav"), {}, [](double) {});
    const auto expected = noise(10'000), result = read(folder.file("out.wav"));
    for (size_t frame = 0; frame < expected.left.size(); ++frame)
        CHECK(result.left[frame] == expected.left[frame] * 0.25f);
}

TEST("settings of another plug-in and damaged ones are refused") {
    const TemporaryFolder folder;
    const auto state = stateWithGain(0.25, folder);
    const auto other = openEffect("adelay", "ADelay");
    CHECK(check::throws<Problem>([&] { other->loadState(state); }));
    CHECK(check::throws<Problem>([&] { other->loadState("damaged"); }));
}

TEST("plug-ins without a state of the controller can be saved") {
    const auto state = openEffect("adelay", "ADelay")->saveState();
    openEffect("adelay", "ADelay")->loadState(state);
}
