#pragma once

#include "hosting/messages.h"

#include <condition_variable>
#include <mutex>
#include <thread>

namespace vst3host {

/// Reports regularly that a plug-in is still loading, from a thread of its own: the main thread
/// may be waiting for the user in a dialog of the plug-in. Ends with its destruction.
class LoadingSignal {
public:
    explicit LoadingSignal(Messages& messages);
    ~LoadingSignal();

private:
    void repeat(Messages& messages);

    std::mutex mutex_;
    std::condition_variable changed_;
    bool loaded_ = false;
    std::thread thread_;
};

/// Report signs of life for as long as load takes, and return its result.
template <typename Load>
auto whileLoading(Messages& messages, const Load& load) {
    const LoadingSignal signal(messages);
    return load();
}

} // namespace vst3host
