#include "check.h"
#include "plugins/effect_ids.h"
#include "support.h"

#include "hosting/edit_session.h"
#include "hosting/editor_window.h"

#include <sstream>
#include <thread>

#include <windows.h>

using namespace std::chrono_literals;
using namespace vst3host;
using nlohmann::json;

// No window comes to the screen here, and no sound is played.

namespace {

HWND handleOf(const EditorWindow& window) { return static_cast<HWND>(window.content()); }

SIZE contentOf(HWND window) {
    RECT content;
    GetClientRect(window, &content);
    return {content.right, content.bottom};
}

bool operator==(const SIZE& one, const SIZE& other) { return one.cx == other.cx && one.cy == other.cy; }

/// Click into the slider of the test effect. Neither the screen nor the real mouse take part.
void click(HWND window, double value) {
    const auto place = static_cast<int>(contentOf(window).cx * value);
    SendMessageW(GetWindow(window, GW_CHILD), WM_LBUTTONDOWN, 0, MAKELPARAM(place, 10));
}

/// What a session reports while a user on another thread does something with its window.
std::vector<std::string> statesOfSession(const std::function<void(HWND, std::atomic<bool>&)>& use) {
    const TemporaryFolder folder;
    write(folder.file("loop.wav"), noise(4800));
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    auto* const output = std::fopen(folder.file("messages").c_str(), "wb");
    Messages messages(output);
    std::atomic<bool> close{false};
    std::thread user([&] {
        HWND window = nullptr;
        while (!(window = FindWindowW(nullptr, L"Prüfung")))
            std::this_thread::sleep_for(10ms);
        use(window, close);
    });
    edit(*plugin, {folder.file("loop.wav"), "Prüfung", true}, close, messages);
    user.join();
    std::fclose(output);
    std::vector<std::string> states;
    std::istringstream lines(bytes(folder.file("messages")));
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

/// The size of the test effect on the screen of this window.
SIZE expectedIn(HWND window) {
    const auto dpi = static_cast<int>(GetDpiForWindow(window));
    return {MulDiv(320, dpi, USER_DEFAULT_SCREEN_DPI), MulDiv(80, dpi, USER_DEFAULT_SCREEN_DPI)};
}

/// A loop inside the loop, which ends and passes on the message to quit like the one of a dialog.
void CALLBACK runDialog(HWND, UINT, UINT_PTR timer, DWORD) {
    KillTimer(nullptr, timer);
    MSG message;
    while (GetMessageW(&message, nullptr, 0, 0) > 0)
        DispatchMessageW(&message);
    PostQuitMessage(0);
}

} // namespace

TEST("the window of a plug-in can be opened and closed repeatedly") {
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    for (int round = 0; round < 3; ++round) {
        const EditorWindow window(*plugin, "Test");
        const auto handle = handleOf(window);
        CHECK(GetWindow(handle, GW_CHILD) && contentOf(handle) == expectedIn(handle));
        CHECK(!IsWindowVisible(handle) && !window.closed());
        SendMessageW(handle, WM_CLOSE, 0, 0);
        CHECK(window.closed());
    }
}

TEST("the content grows on a screen with a larger scale") {
    const auto plugin = openEffect("test-effects", "Delayed Gain");
    const EditorWindow window(*plugin, "Test");
    const auto handle = handleOf(window);
    RECT place{50, 60, 400, 200};
    SendMessageW(handle, WM_DPICHANGED, MAKEWPARAM(192, 192), reinterpret_cast<LPARAM>(&place));
    CHECK(contentOf(handle) == SIZE(640, 160));
    CHECK(contentOf(GetWindow(handle, GW_CHILD)) == SIZE(640, 160));
}

TEST("a session reports changes soon and once more when the user closes the window") {
    const auto states = statesOfSession([](HWND window, std::atomic<bool>&) {
        click(window, 0.5);
        std::this_thread::sleep_for(800ms);
        click(window, 0.25);
        SendMessageW(window, WM_CLOSE, 0, 0);
    });
    CHECK(states.size() == 2);
    CHECK(gainIn(states[0]) == 0.5 && gainIn(states[1]) == 0.25);
}

TEST("a session can be closed while a dialog of the plug-in is open") {
    SetTimer(nullptr, 0, 200, runDialog);
    const auto states = statesOfSession([](HWND, std::atomic<bool>& close) {
        std::this_thread::sleep_for(500ms);
        close = true;
    });
    CHECK(states.size() == 1);
}
