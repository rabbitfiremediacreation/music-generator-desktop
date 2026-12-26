#pragma once

#include <stdexcept>
#include <string>

namespace vst3host {

/// What the app tells its user about a failure. The app knows these names and translates them.
namespace problem {
inline constexpr auto crashed = "crashed";
inline constexpr auto hung = "hung";
inline constexpr auto missing = "missing";
inline constexpr auto notLoaded = "not_loaded";
inline constexpr auto notStereo = "not_stereo";
inline constexpr auto noWindow = "no_window";
inline constexpr auto settings = "settings";
inline constexpr auto sampleRate = "sample_rate";
inline constexpr auto processing = "processing";
/// Nothing the plug-in could be blamed for.
inline constexpr auto internal = "internal";
} // namespace problem

/// A failure with the name of its kind and an English detail for the log.
struct Problem : std::runtime_error {
    Problem(const char* kind, const std::string& detail) : std::runtime_error(detail), kind(kind) {}
    const char* kind;
};

} // namespace vst3host
