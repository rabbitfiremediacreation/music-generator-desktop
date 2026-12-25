#include "check.h"
#include "support.h"

#include "hosting/problem.h"
#include "hosting/wave_file.h"

#include <fstream>

using namespace vst3host;

TEST("a WAV file survives writing and reading") {
    const TemporaryFolder folder;
    const auto audio = noise(1001);
    write(folder.file("a.wav"), audio, 44100);
    CHECK(WaveReader(folder.file("a.wav")).rate() == 44100);
    CHECK(read(folder.file("a.wav")) == audio);
}

TEST("a mono file is read on both channels") {
    const TemporaryFolder folder;
    write(folder.file("a.wav"), noise(100));
    auto content = bytes(folder.file("a.wav"));
    content[22] = 1; // The 100 stereo frames now count as 200 mono ones.
    std::ofstream(folder.file("mono.wav"), std::ios::binary) << content;
    const auto audio = read(folder.file("mono.wav"));
    CHECK(audio.left.size() == 200 && audio.left == audio.right);
}

TEST("other files are refused") {
    const TemporaryFolder folder;
    write(folder.file("a.wav"), noise(100));
    auto content = bytes(folder.file("a.wav"));
    content[20] = 1; // PCM
    std::ofstream(folder.file("pcm.wav"), std::ios::binary) << content;
    std::ofstream(folder.file("text.wav")) << "no audio";
    CHECK(check::throws<Problem>([&] { WaveReader(folder.file("pcm.wav")); }));
    CHECK(check::throws<Problem>([&] { WaveReader(folder.file("text.wav")); }));
    CHECK(check::throws<Problem>([&] { WaveReader(folder.file("missing.wav")); }));
}
