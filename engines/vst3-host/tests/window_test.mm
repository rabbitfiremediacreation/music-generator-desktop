#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/preview.h"
#include "mac/application.h"
#include "mac/audio_output.h"
#include "mac/edit_session.h"
#include "mac/editor_window.h"

#import <AppKit/AppKit.h>

#include <fcntl.h>
#include <sstream>
#include <thread>
#include <unistd.h>

using namespace vst3host;
using nlohmann::json;

// No window is ordered to the screen here, and no sound is played.

namespace {

NSView* contentOf(const EditorWindow& window) { return (__bridge NSView*)window.content(); }

/// Send the clicks to the view itself. Neither the screen nor the real pointer take part.
void drag(NSView* view, NSPoint from, NSPoint to) {
    const auto event = [&](NSEventType type, NSPoint place) {
        return [NSEvent mouseEventWithType:type
                                  location:[view convertPoint:place toView:nil]
                             modifierFlags:0
                                 timestamp:NSProcessInfo.processInfo.systemUptime
                              windowNumber:view.window.windowNumber
                                   context:nil
                               eventNumber:0
                                clickCount:1
                                  pressure:1];
    };
    [view mouseDown:event(NSEventTypeLeftMouseDown, from)];
    [view mouseDragged:event(NSEventTypeLeftMouseDragged, to)];
    [view mouseUp:event(NSEventTypeLeftMouseUp, to)];
}

/// Move the slider of the test effect like a user, including what it reports to the host.
void moveSlider(NSView* content, double value) {
    NSSlider* const slider = static_cast<NSSlider*>(content.subviews.firstObject);
    slider.doubleValue = value;
    [slider sendAction:slider.action to:slider.target];
}

void after(double seconds, dispatch_block_t action) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, static_cast<int64_t>(seconds * NSEC_PER_SEC)),
                   dispatch_get_main_queue(), action);
}

/// The settings in the messages of a session, in their order.
std::vector<std::string> statesIn(const std::string& path) {
    std::vector<std::string> states;
    std::istringstream lines(bytes(path));
    for (std::string line; std::getline(lines, line);)
        if (const auto message = json::parse(line); message.contains("state"))
            states.push_back(decodeBase64(message["state"]));
    return states;
}

double gainIn(const std::string& state) {
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    plugin->loadState(state);
    return plugin->controller()->getParamNormalized(gainParameter);
}

} // namespace

TEST("the window of a plug-in can be opened and closed repeatedly") {
    const auto plugin = openEffect("again", "AGain VST3");
    for (int round = 0; round < 3; ++round) {
        const EditorWindow window(*plugin, "Test");
        NSView* const content = contentOf(window);
        CHECK(content.subviews.count == 1 && NSWidth(content.frame) == 350 && NSHeight(content.frame) == 120);
        CHECK(!content.window.visible && !window.closed());
    }
}

TEST("a drag in the window of an SDK example changes its settings") {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(4800));
    const auto plugin = openEffect("again", "AGain VST3");
    Preview preview(*plugin, folder.file("loop.wav"), {});
    const EditorWindow window(*plugin, "Test");
    const auto before = plugin->saveState();
    drag(contentOf(window).subviews.firstObject, NSMakePoint(120, 99), NSMakePoint(180, 99));
    preview.flush();
    CHECK(plugin->handler().takeChanged());
    CHECK(plugin->saveState() != before);
}

TEST("a session reports changes soon and once more when the user closes the window") {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(4800));
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    const auto output = open(folder.file("messages").c_str(), O_CREAT | O_WRONLY, 0600);
    Messages messages(output);
    __block NSWindow* window = nil;
    after(0.2, ^{
      for (NSWindow* candidate in NSApp.windows)
          if ([candidate.title isEqualToString:@"Session"])
              window = candidate;
      moveSlider(window.contentView, 0.5);
    });
    after(1.0, ^{ moveSlider(window.contentView, 0.25); });
    after(1.05, ^{ [window close]; });
    edit(*plugin, {folder.file("loop.wav"), "Session", true}, false, messages);
    close(output);
    const auto states = statesIn(folder.file("messages"));
    CHECK(window != nil && states.size() == 2);
    CHECK(gainIn(states[0]) == 0.5 && gainIn(states[1]) == 0.25);
}

TEST("a session can be closed while a dialog of the plug-in is open") {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(4800));
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    const auto output = open(folder.file("messages").c_str(), O_CREAT | O_WRONLY, 0600);
    Messages messages(output);
    std::atomic<bool> close{false};
    __block bool dialogClosed = false;
    after(0.2, ^{
      [NSApp run]; // A loop inside the loop, like the one of a dialog.
      dialogClosed = true;
    });
    std::thread user([&] {
        std::this_thread::sleep_for(std::chrono::milliseconds(500));
        close = true;
    });
    edit(*plugin, {folder.file("loop.wav"), "Session", true}, close, messages);
    user.join();
    ::close(output);
    CHECK(dialogClosed && statesIn(folder.file("messages")).size() == 1);
}

TEST("the menu knows the usual shortcuts") {
    installMenu();
    NSMenu* const edit = NSApp.mainMenu.itemArray.firstObject.submenu;
    const auto actionFor = [&](NSString* key) {
        for (NSMenuItem* item in edit.itemArray)
            if ([item.keyEquivalent isEqualToString:key])
                return item.action;
        return static_cast<SEL>(nullptr);
    };
    CHECK(actionFor(@"c") == @selector(copy:) && actionFor(@"v") == @selector(paste:));
    CHECK(actionFor(@"w") == @selector(performClose:));
}

TEST("the sound output accepts the format of the preview") {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(4800), 44100);
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    Preview preview(*plugin, folder.file("loop.wav"), {});
    const AudioOutput output(preview); // Never started, so it stays silent.
    CHECK(output.ready());
}
