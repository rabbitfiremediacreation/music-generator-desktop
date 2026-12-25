#pragma once

#include <cstdint>
#include <fstream>
#include <string>
#include <vector>

namespace vst3host {

/// Reads the Float32 WAV files of the app, mono or stereo, always as stereo.
class WaveReader {
public:
    /// The format chunk as it is in the file.
    struct Format {
        uint16_t encoding;
        uint16_t channels;
        uint32_t rate;
        uint32_t bytesPerSecond;
        uint16_t frameSize;
        uint16_t bits;
    };
    static_assert(sizeof(Format) == 16);

    explicit WaveReader(const std::string& path);

    uint32_t rate() const { return rate_; }
    uint64_t frames() const { return frames_; }

    /// Read the next frames. After the end of the file follows silence.
    void read(float* left, float* right, int frames);

private:
    Format readFormat();
    uint32_t findChunk(const char* name);

    std::ifstream file_;
    uint32_t rate_ = 0;
    uint16_t channels_ = 0;
    uint64_t frames_ = 0;
    uint64_t remaining_ = 0;
    std::vector<float> samples_;
};

/// Writes a stereo Float32 WAV file of a known length.
class WaveWriter {
public:
    WaveWriter(const std::string& path, uint32_t rate, uint64_t frames);

    void write(const float* left, const float* right, int frames);
    void finish();

private:
    std::ofstream file_;
    std::vector<float> samples_;
};

} // namespace vst3host
