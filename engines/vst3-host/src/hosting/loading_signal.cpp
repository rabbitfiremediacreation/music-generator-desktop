#include "hosting/loading_signal.h"

using namespace std::chrono_literals;

namespace vst3host {

LoadingSignal::LoadingSignal(Messages& messages) : thread_([this, &messages] { repeat(messages); }) {}

LoadingSignal::~LoadingSignal() {
    {
        const std::lock_guard lock(mutex_);
        loaded_ = true;
    }
    changed_.notify_one();
    thread_.join();
}

void LoadingSignal::repeat(Messages& messages) {
    std::unique_lock lock(mutex_);
    do
        messages.loading();
    while (!changed_.wait_for(lock, 500ms, [this] { return loaded_; }));
}

} // namespace vst3host
