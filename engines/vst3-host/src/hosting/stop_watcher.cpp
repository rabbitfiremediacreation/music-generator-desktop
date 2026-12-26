#include "hosting/stop_watcher.h"

#include "hosting/process.h"

#include <cstdlib>
#include <iostream>
#include <string>
#include <thread>

namespace vst3host {

void watchInput(std::function<void()> onClose, std::function<void(std::string)> onLine) {
    std::thread([onClose = std::move(onClose), onLine = std::move(onLine)] {
        for (std::string line; std::getline(std::cin, line);) {
            if (line == "\"close\"")
                onClose();
            else if (onLine)
                onLine(std::move(line));
        }
        endProcess(EXIT_FAILURE);
    }).detach();
}

} // namespace vst3host
