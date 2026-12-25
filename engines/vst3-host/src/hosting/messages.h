#pragma once

#include "hosting/inspection.h"
#include "hosting/plugin.h"

#include <nlohmann/json.hpp>

#include <mutex>
#include <string>

namespace vst3host {

/// Writes messages to the app, one JSON value per line. Safe to use from several threads.
class Messages {
public:
    explicit Messages(int output) : output_(output) {}

    void effect(const Effect& effect);
    void failed(const std::string& bundle, const char* problem, const std::string& detail);
    void progress(double done);
    void state(const std::string& state);
    void error(const std::string& message);
    /// Tells the app that this process still responds.
    void alive();
    /// The job is complete, and its results are written.
    void finished();

    void send(const nlohmann::json& message);

private:
    int output_;
    std::mutex mutex_;
};

/// Keep the standard output for messages. What a plug-in prints goes to the error output instead.
int takeStandardOutput();

PluginId readPluginId(const nlohmann::json& value);
/// The saved settings in a request, empty if it has none.
std::string readState(const nlohmann::json& request);

std::string encodeBase64(const std::string& bytes);
std::string decodeBase64(const std::string& text);

} // namespace vst3host
