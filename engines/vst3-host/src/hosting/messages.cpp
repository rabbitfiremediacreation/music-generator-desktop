#include "hosting/messages.h"

#include "hosting/problem.h"
#include "hosting/process.h"

#include <cstdint>
#include <cstdlib>

namespace vst3host {
namespace {

constexpr std::string_view digits = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

} // namespace

void Messages::effect(const Effect& effect) {
    send({{"effect",
           {{"bundle", effect.bundle},
            {"class_id", effect.classId},
            {"name", effect.name},
            {"vendor", effect.vendor},
            {"version", effect.version}}}});
}

void Messages::failed(const std::string& bundle, const std::string& problem,
                      const std::string& detail) {
    send({{"failed", {{"bundle", bundle}, {"problem", problem}, {"detail", detail}}}});
}

void Messages::progress(double done) { send({{"progress", done}}); }
void Messages::state(const std::string& state) { send({{"state", encodeBase64(state)}}); }
void Messages::error(const char* problem, const std::string& detail) {
    send({{"error", {{"problem", problem}, {"detail", detail}}}});
}
void Messages::loading() { send("loading"); }
void Messages::open() { send("open"); }
void Messages::silent() { send("silent"); }
void Messages::alive() { send("alive"); }
void Messages::finished() { send("finished"); }

/// Without a reader there is no one left to work for, so the process ends.
void Messages::send(const nlohmann::json& message) {
    // Names come from plug-ins and may contain broken UTF-8.
    const auto line = message.dump(-1, ' ', false, nlohmann::json::error_handler_t::replace) + "\n";
    const std::lock_guard lock(mutex_);
    std::fwrite(line.data(), 1, line.size(), output_);
    if (std::fflush(output_) != 0)
        endProcess(EXIT_FAILURE);
}

PluginId readPluginId(const nlohmann::json& value) { return {value.at("bundle"), value.at("class_id")}; }

Timing readTiming(const nlohmann::json& request) { return {request.at("tempo"), request.at("start")}; }

std::string readState(const nlohmann::json& request) {
    const auto state = request.find("state");
    return state == request.end() || state->is_null() ? "" : decodeBase64(state->get<std::string>());
}

std::string encodeBase64(const std::string& bytes) {
    std::string text;
    text.reserve((bytes.size() + 2) / 3 * 4);
    uint32_t buffer = 0;
    int bits = 0;
    for (const unsigned char byte : bytes) {
        buffer = buffer << 8 | byte;
        for (bits += 8; bits >= 6; bits -= 6)
            text += digits[buffer >> (bits - 6) & 63];
    }
    if (bits > 0)
        text += digits[buffer << (6 - bits) & 63];
    text.resize((text.size() + 3) / 4 * 4, '=');
    return text;
}

std::string decodeBase64(const std::string& text) {
    std::string bytes;
    uint32_t buffer = 0;
    int bits = 0;
    for (const char character : text.substr(0, text.find('='))) {
        const auto digit = digits.find(character);
        if (digit == std::string_view::npos)
            throw Problem(problem::settings, "The saved settings are damaged.");
        buffer = buffer << 6 | static_cast<uint32_t>(digit);
        bits += 6;
        if (bits >= 8) {
            bits -= 8;
            bytes += static_cast<char>(buffer >> bits);
        }
    }
    return bytes;
}

} // namespace vst3host
