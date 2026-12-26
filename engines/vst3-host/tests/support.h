#pragma once

#include "hosting/plugin.h"

#include <memory>
#include <string>
#include <vector>

/// A folder for the files of one test, deleted at the end. Its name is not plain ASCII.
class TemporaryFolder {
public:
    TemporaryFolder();
    ~TemporaryFolder();
    std::string file(const char* name) const { return path_ + "/" + name; }

private:
    std::string path_;
};

/// Open an effect of the test plug-ins by its name.
std::unique_ptr<vst3host::Plugin> openEffect(const std::string& bundle, const std::string& name);

/// Set a parameter the way a window does it.
void turn(vst3host::Plugin& plugin, Steinberg::Vst::ParamID id, double value);

struct Audio {
    std::vector<float> left, right;
    bool operator==(const Audio&) const = default;
};

/// Reproducible noise, different on both channels.
Audio noise(size_t frames);
void write(const std::string& path, const Audio& audio, uint32_t rate = 48000);
Audio read(const std::string& path);
std::string bytes(const std::string& path);
