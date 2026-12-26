#include "hosting/audio_output.h"

#include "windows/handles.h"

#include <array>
#include <atomic>
#include <thread>

#include <mmreg.h>
#include <mmsystem.h>

namespace vst3host {
namespace {

constexpr int frames = Plugin::maxBlock;

/// Interleaved Float32 stereo at the rate of the excerpt. Windows converts to the device.
WAVEFORMATEX stereo(uint32_t rate) {
    WAVEFORMATEX format{};
    format.wFormatTag = WAVE_FORMAT_IEEE_FLOAT;
    format.nChannels = 2;
    format.nSamplesPerSec = rate;
    format.wBitsPerSample = 32;
    format.nBlockAlign = 2 * sizeof(float);
    format.nAvgBytesPerSec = rate * format.nBlockAlign;
    return format;
}

/// A short piece of audio on its way to the device.
struct Block {
    WAVEHDR header{};
    std::array<float, 2 * frames> samples{};
};

} // namespace

/// The mapper of Windows stands for the current default device.
struct AudioOutput::Device {
    explicit Device(Preview& preview) : preview(preview) {
        const auto format = stereo(preview.rate());
        if (waveOutOpen(&output, WAVE_MAPPER, &format, reinterpret_cast<DWORD_PTR>(played.get()), 0,
                        CALLBACK_EVENT) != MMSYSERR_NOERROR) {
            output = nullptr;
            return;
        }
        for (auto& [header, samples] : blocks) {
            header.lpData = reinterpret_cast<LPSTR>(samples.data());
            header.dwBufferLength = sizeof(samples);
            waveOutPrepareHeader(output, &header, sizeof(header));
        }
    }

    ~Device() {
        if (!output)
            return;
        stop();
        for (auto& block : blocks)
            waveOutUnprepareHeader(output, &block.header, sizeof(block.header));
        waveOutClose(output);
    }

    void start() {
        playing = true;
        thread = std::thread([this] { play(); });
    }

    void stop() {
        playing = false;
        if (thread.joinable())
            thread.join();
        waveOutReset(output);
    }

    /// Keep all blocks on their way. One the device refuses is tried again soon.
    void play() {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL);
        while (playing) {
            for (auto& block : blocks)
                if (!(block.header.dwFlags & WHDR_INQUEUE))
                    send(block);
            WaitForSingleObject(played.get(), 50);
        }
    }

    void send(Block& block) {
        std::array<float, frames> left, right;
        preview.render(left.data(), right.data(), frames);
        for (size_t frame = 0; frame < frames; ++frame) {
            block.samples[2 * frame] = left[frame];
            block.samples[2 * frame + 1] = right[frame];
        }
        waveOutWrite(output, &block.header, sizeof(block.header));
    }

    Preview& preview;
    Handle played{CreateEventW(nullptr, FALSE, FALSE, nullptr)};
    HWAVEOUT output = nullptr;
    std::array<Block, 4> blocks;
    std::atomic<bool> playing{false};
    std::thread thread;
};

AudioOutput::AudioOutput(Preview& preview) : device_(std::make_unique<Device>(preview)) {}
AudioOutput::~AudioOutput() = default;

bool AudioOutput::ready() const { return device_->output != nullptr; }

bool AudioOutput::start() {
    if (ready())
        device_->start();
    return ready();
}

void AudioOutput::stop() {
    if (ready())
        device_->stop();
}

} // namespace vst3host
