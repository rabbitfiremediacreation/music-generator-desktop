#include "hosting/edit_session.h"

#include "hosting/audio_output.h"
#include "hosting/editor_window.h"
#include "hosting/loading_signal.h"
#include "hosting/main_loop.h"
#include "hosting/preview.h"

#include <optional>

using namespace std::chrono_literals;

namespace vst3host {
namespace {

constexpr auto interval = 50ms;
/// Wait for a pause in the changes before saving, as a turned knob reports many of them.
constexpr int ticksUntilSaved = 300ms / interval;
constexpr int ticksBetweenSigns = 1000ms / interval;

class Session {
public:
    Session(Plugin& plugin, const EditRequest& request, Messages& messages)
        : plugin_(plugin), messages_(messages), preview_(plugin, request.excerpt, request.timing),
          window_(plugin, request.title) {
        if (request.hidden)
            return;
        output_.emplace(preview_);
        playing_ = output_->start();
        if (!playing_)
            messages_.silent();
        window_.show();
    }

    bool closed() const { return window_.closed(); }

    void tick() {
        if (!playing_)
            preview_.flush();
        if (plugin_.handler().takeRestart())
            restart();
        showReportedValues();
        saveAfterPause();
        if (++ticks_ % ticksBetweenSigns == 0)
            messages_.alive();
    }

    void finish() {
        if (playing_)
            output_->stop();
        preview_.flush();
        messages_.state(plugin_.saveState());
    }

private:
    void restart() {
        if (playing_)
            output_->stop();
        preview_.restart();
        if (playing_)
            playing_ = output_->start();
    }

    /// Update the meters and displays in the window.
    void showReportedValues() {
        ParameterValue value;
        while (preview_.processor().reported().pop(value))
            if (plugin_.controller())
                plugin_.controller()->setParamNormalized(value.id, value.value);
    }

    void saveAfterPause() {
        if (plugin_.handler().takeChanged())
            ticksToSave_ = ticksUntilSaved;
        else if (ticksToSave_ > 0 && --ticksToSave_ == 0)
            messages_.state(plugin_.saveState());
    }

    Plugin& plugin_;
    Messages& messages_;
    Preview preview_;
    EditorWindow window_;
    std::optional<AudioOutput> output_;
    bool playing_ = false;
    int ticks_ = 0;
    int ticksToSave_ = 0;
};

} // namespace

void edit(Plugin& plugin, const EditRequest& request, const std::atomic<bool>& close,
          Messages& messages) {
    auto session = whileLoading(messages, [&] { return Session(plugin, request, messages); });
    messages.open();
    runEvery(interval, [&] {
        session.tick();
        return !close && !session.closed();
    });
    session.finish();
}

} // namespace vst3host
