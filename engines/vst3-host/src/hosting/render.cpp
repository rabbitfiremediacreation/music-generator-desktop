#include "hosting/render.h"

#include "hosting/main_loop.h"
#include "hosting/problem.h"
#include "hosting/wave_file.h"

#include <algorithm>
#include <array>
#include <cmath>

using namespace Steinberg;

namespace vst3host {
namespace {

using Channel = std::array<float, Plugin::maxBlock>;

bool isFinite(const Channel& samples, int32 frames) {
    return std::all_of(samples.begin(), samples.begin() + frames,
                       [](float sample) { return std::isfinite(sample); });
}

/// Some plug-ins only know their latency once they are active, and ask to start again.
void activate(Plugin& plugin, double rate) {
    plugin.handler().takeRestart();
    plugin.activate(Vst::kOffline, rate);
    if (!plugin.handler().takeRestart())
        return;
    plugin.deactivate();
    plugin.activate(Vst::kOffline, rate);
}

void process(Plugin& plugin, WaveReader& source, WaveWriter& target, const Timing& timing,
             const std::function<void(double)>& onProgress) {
    const uint64_t latency = plugin.latency();
    const auto total = source.frames() + latency;
    BlockProcessor processor(plugin, Vst::kOffline, source.rate(), timing);
    Channel left, right;
    const float* const in[]{left.data(), right.data()};
    float* const out[]{left.data(), right.data()};
    uint64_t percent = 0;

    processor.start();
    for (uint64_t position = 0; position < total;) {
        const auto count = std::min<uint64_t>(total - position, Plugin::maxBlock);
        const auto frames = static_cast<int32>(count);
        source.read(left.data(), right.data(), frames);
        if (!processor.process(in, out, frames, static_cast<int64>(position)))
            throw Problem(problem::processing, "The plug-in stopped processing.");
        if (!isFinite(left, frames) || !isFinite(right, frames))
            throw Problem(problem::processing, "The plug-in returned invalid audio.");
        // Until its latency has passed, the plug-in returns nothing that belongs to the song.
        const auto early = static_cast<int32>(std::min(latency - std::min(latency, position), count));
        target.write(left.data() + early, right.data() + early, frames - early);
        position += count;
        if (const auto done = position * 100 / total; done > percent) {
            percent = done;
            onProgress(static_cast<double>(done) / 100);
        }
    }
    processor.stop();
    if (plugin.latency() != latency)
        throw Problem(problem::processing, "The plug-in changed its latency while processing.");
    target.finish();
}

} // namespace

void render(Plugin& plugin, const std::string& input, const std::string& output,
            const Timing& timing, const std::function<void(double)>& onProgress) {
    WaveReader source(input);
    WaveWriter target(output, source.rate(), source.frames());
    activate(plugin, source.rate());
    runBeside([&] { process(plugin, source, target, timing, onProgress); });
    plugin.deactivate();
}

} // namespace vst3host
