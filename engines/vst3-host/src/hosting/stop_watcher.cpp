#include "hosting/stop_watcher.h"

#include <cstdlib>
#include <iostream>
#include <string>
#include <thread>

namespace vst3host {

void watchInput(std::function<void()> onClose) {
    std::thread([onClose = std::move(onClose)] {
        for (std::string line; std::getline(std::cin, line);)
            if (line == "\"close\"")
                onClose();
        std::_Exit(EXIT_FAILURE);
    }).detach();
}

} // namespace vst3host
