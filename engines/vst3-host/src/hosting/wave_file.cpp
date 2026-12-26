#include "hosting/wave_file.h"

#include "hosting/problem.h"

#include <algorithm>
#include <array>
#include <bit>
#include <cstring>
#include <limits>

namespace vst3host {
namespace {

static_assert(std::endian::native == std::endian::little, "WAV files are little endian");

constexpr uint16_t floatFormat = 3;
constexpr uint16_t extensibleFormat = 0xfffe;
constexpr uint32_t frameSize = 2 * sizeof(float);

/// Place of the real encoding in the format chunk, if it says "extensible".
constexpr size_t extendedEncodingOffset = 24;

template <typename Value>
void put(std::ofstream& file, const Value& value) {
    file.write(reinterpret_cast<const char*>(&value), sizeof(value));
}

} // namespace

WaveReader::WaveReader(const std::string& path) : file_(path, std::ios::binary) {
    char riff[12]{};
    file_.read(riff, sizeof(riff));
    if (!file_ || std::memcmp(riff, "RIFF", 4) != 0 || std::memcmp(riff + 8, "WAVE", 4) != 0)
        throw Problem(problem::internal, "The audio file cannot be read.");
    const auto format = readFormat();
    if (format.encoding != floatFormat || format.bits != 32 || format.rate == 0 ||
        (format.channels != 1 && format.channels != 2))
        throw Problem(problem::internal, "The audio file is not a mono or stereo Float32 WAV file.");
    rate_ = format.rate;
    channels_ = format.channels;
    frames_ = remaining_ = findChunk("data") / (channels_ * sizeof(float));
}

WaveReader::Format WaveReader::readFormat() {
    std::array<char, 40> header{};
    const auto size = findChunk("fmt ");
    if (size < sizeof(Format) || size > header.size())
        throw Problem(problem::internal, "The audio file cannot be read.");
    file_.read(header.data(), size);
    Format format;
    std::memcpy(&format, header.data(), sizeof(format));
    if (format.encoding == extensibleFormat)
        std::memcpy(&format.encoding, header.data() + extendedEncodingOffset, sizeof(format.encoding));
    return format;
}

/// Move to the content of the next chunk with this name and return its size.
uint32_t WaveReader::findChunk(const char* name) {
    char id[4];
    uint32_t size = 0;
    while (file_.read(id, 4) && file_.read(reinterpret_cast<char*>(&size), 4)) {
        if (std::memcmp(id, name, 4) == 0)
            return size;
        file_.seekg(size + size % 2, std::ios::cur);
    }
    throw Problem(problem::internal, "The audio file cannot be read.");
}

void WaveReader::read(float* left, float* right, int frames) {
    const auto wanted = static_cast<size_t>(std::min<uint64_t>(remaining_, frames));
    samples_.assign(static_cast<size_t>(frames) * channels_, 0.f);
    file_.read(reinterpret_cast<char*>(samples_.data()),
               static_cast<std::streamsize>(wanted * channels_ * sizeof(float)));
    if (!file_)
        throw Problem(problem::internal, "The audio file ends too early.");
    remaining_ -= wanted;
    for (size_t frame = 0; frame < static_cast<size_t>(frames); ++frame) {
        left[frame] = samples_[frame * channels_];
        right[frame] = samples_[frame * channels_ + channels_ - 1];
    }
}

WaveWriter::WaveWriter(const std::string& path, uint32_t rate, uint64_t frames)
    : file_(path, std::ios::binary) {
    constexpr uint32_t headerSize = 48;
    if (frames > (std::numeric_limits<uint32_t>::max() - headerSize) / frameSize)
        throw Problem(problem::internal, "The audio is too long for a WAV file.");
    const auto size = static_cast<uint32_t>(frames * frameSize);
    file_.write("RIFF", 4);
    put(file_, size + headerSize);
    file_.write("WAVEfmt ", 8);
    put(file_, static_cast<uint32_t>(sizeof(WaveReader::Format)));
    put(file_, WaveReader::Format{floatFormat, 2, rate, rate * frameSize, frameSize, 32});
    file_.write("fact\4\0\0\0", 8);
    put(file_, static_cast<uint32_t>(frames));
    file_.write("data", 4);
    put(file_, size);
}

void WaveWriter::write(const float* left, const float* right, int frames) {
    samples_.resize(static_cast<size_t>(frames) * 2);
    for (size_t frame = 0; frame < static_cast<size_t>(frames); ++frame) {
        samples_[frame * 2] = left[frame];
        samples_[frame * 2 + 1] = right[frame];
    }
    file_.write(reinterpret_cast<const char*>(samples_.data()),
                static_cast<std::streamsize>(samples_.size() * sizeof(float)));
}

void WaveWriter::finish() {
    file_.close();
    if (!file_)
        throw Problem(problem::internal, "The processed audio could not be written.");
}

} // namespace vst3host
