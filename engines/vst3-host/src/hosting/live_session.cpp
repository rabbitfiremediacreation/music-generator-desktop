#include "hosting/live_session.h"

#include "hosting/editor_window.h"
#include "hosting/live_audio.h"
#include "hosting/main_loop.h"
#include "hosting/problem.h"
#include "hosting/stop_watcher.h"

#include <atomic>
#include <exception>
#include <functional>
#include <mutex>
#include <optional>
#include <string_view>

using namespace std::chrono_literals;

namespace vst3host {

/// Only the input pipe outlives the session. Disconnect waits for an in-flight packet.
class LiveInput {
public:
    void connect(std::function<void(const std::string&)> receive) {
        const std::lock_guard lock(mutex_);
        receive_ = std::move(receive);
    }

    void dispatch(const std::string& line) {
        const std::lock_guard lock(mutex_);
        if (!receive_ || closed)
            return;
        try {
            receive_(line);
        } catch (...) {
            failure = std::current_exception();
            closed = true;
        }
    }

    std::atomic<bool> closed{false};
    std::exception_ptr failure;

private:
    std::mutex mutex_;
    std::function<void(const std::string&)> receive_;
};

std::shared_ptr<LiveInput> watchLiveInput() {
    auto input = std::make_shared<LiveInput>();
    watchInput([input] { input->closed = true; },
               [input](const std::string& line) { input->dispatch(line); });
    return input;
}

namespace {

constexpr auto interval = 25ms;

class Session {
public:
    Session(Plugin& plugin, const nlohmann::json& job, LiveInput& input, Messages& messages)
        : plugin_(plugin), title_(job.at("title")), hidden_(job.at("hidden")), input_(input),
          messages_(messages), audio_(plugin, job.at("rate"), readTiming(job)) {
        input_.connect([this](const std::string& line) { receive(line); });
    }

    ~Session() { input_.connect({}); }

    void tick() {
        if (plugin_.handler().takeRestart()) {
            audio_.restart();
            messages_.send({{"ready", plugin_.latency()}});
        }
        audio_.updateController();
        const auto editor = editor_.exchange(0);
        if (editor > 0 && !window_)
            openWindow();
        const bool closed = window_ && (editor < 0 || window_->closed());
        if (plugin_.handler().takeChanged())
            saveIn_ = 300ms / interval;
        if (snapshot_.exchange(false)) {
            messages_.send({{"snapshot", encodeBase64(audio_.save())}});
            saveIn_ = 0;
        }
        if (closed || (saveIn_ && !--saveIn_)) {
            messages_.state(audio_.save());
            saveIn_ = 0;
        }
        if (closed) {
            window_.reset();
            messages_.send("closed");
        }
        if (++ticks_ % (1000ms / interval) == 0)
            messages_.alive();
    }

private:
    /// Process on the pipe thread so that dragging a plug-in window cannot starve the player.
    void receive(const std::string& line) {
        const auto request = nlohmann::json::parse(line);
        if (request == "show")
            editor_ = 1;
        else if (request == "hide")
            editor_ = -1;
        else if (request == "snapshot")
            snapshot_ = true;
        else {
            const auto samples = decodeBase64(request.at("samples"));
            const auto result = audio_.process(samples, request.at("position"), request.at("reset"));
            messages_.send({{"samples", encodeBase64(result)}});
        }
    }

    void openWindow() {
        try {
            window_.emplace(plugin_, title_);
            if (!hidden_)
                window_->show();
            messages_.open();
        } catch (const Problem& problem) {
            if (std::string_view(problem.kind) != problem::noWindow)
                throw;
            messages_.send("no_window");
        }
    }

    Plugin& plugin_;
    std::string title_;
    bool hidden_;
    LiveInput& input_;
    Messages& messages_;
    LiveAudio audio_;
    std::optional<EditorWindow> window_;
    std::atomic<int> editor_{0};
    std::atomic<bool> snapshot_{false};
    int saveIn_ = 0;
    int ticks_ = 0;
};

} // namespace

void live(Plugin& plugin, const nlohmann::json& job, const std::shared_ptr<LiveInput>& input,
          Messages& messages) {
    {
        Session session(plugin, job, *input, messages);
        messages.send({{"ready", plugin.latency()}});
        runEvery(interval, [&] {
            session.tick();
            return !input->closed;
        });
    }
    if (input->failure)
        std::rethrow_exception(input->failure);
}

} // namespace vst3host
