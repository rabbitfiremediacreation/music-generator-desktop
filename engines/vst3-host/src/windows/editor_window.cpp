#include "hosting/editor_window.h"

#include "hosting/problem.h"

#include <pluginterfaces/base/funknownimpl.h>
#include <pluginterfaces/gui/iplugviewcontentscalesupport.h>
#include <public.sdk/source/vst/utility/stringconvert.h>

#include <windows.h>

using namespace Steinberg;

namespace vst3host {
namespace {

struct DestroyIt {
    void operator()(HWND window) const { DestroyWindow(window); }
};
using Window = std::unique_ptr<std::remove_pointer_t<HWND>, DestroyIt>;

/// The size of the whole window around a content of this size.
SIZE sizeAround(HWND window, const ViewRect& content) {
    RECT frame{0, 0, content.getWidth(), content.getHeight()};
    AdjustWindowRectExForDpi(&frame, static_cast<DWORD>(GetWindowLongPtrW(window, GWL_STYLE)), FALSE,
                             static_cast<DWORD>(GetWindowLongPtrW(window, GWL_EXSTYLE)),
                             GetDpiForWindow(window));
    return {frame.right - frame.left, frame.bottom - frame.top};
}

/// The top left corner stays where it is.
void resizeContent(HWND window, const ViewRect& content) {
    const auto size = sizeAround(window, content);
    SetWindowPos(window, nullptr, 0, 0, size.cx, size.cy, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
}

ViewRect sizeOf(IPlugView& view) {
    ViewRect size;
    view.getSize(&size);
    return size;
}

/// Tell the plug-in how large the user wants to see everything. Not every plug-in follows.
void scaleContent(IPlugView& view, UINT dpi) {
    if (const auto scaled = U::cast<IPlugViewContentScaleSupport>(&view))
        scaled->setContentScaleFactor(static_cast<float>(dpi) / USER_DEFAULT_SCREEN_DPI);
}

/// Resizes the window when the plug-in asks for it.
class Frame : public U::Implements<U::Directly<IPlugFrame>> {
public:
    explicit Frame(HWND window) : window_(window) {}

    tresult PLUGIN_API resizeView(IPlugView*, ViewRect* size) override {
        resizeContent(window_, *size);
        return kResultOk;
    }

private:
    HWND window_;
};

/// Passes the size, the scale and the closing of the window on to the plug-in.
class Events {
public:
    Events(HWND window, IPlugView& view) : window_(window), view_(view) {
        SetWindowLongPtrW(window, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(this));
    }
    ~Events() { SetWindowLongPtrW(window_, GWLP_USERDATA, 0); }
    Events(const Events&) = delete;
    Events& operator=(const Events&) = delete;

    bool closed() const { return closed_; }

    /// The procedure of the window class. Only WM_SIZING expects another answer than 0.
    static LRESULT CALLBACK receive(HWND window, UINT message, WPARAM first, LPARAM second) {
        auto* const events = reinterpret_cast<Events*>(GetWindowLongPtrW(window, GWLP_USERDATA));
        if (events && events->handle(message, first, second))
            return message == WM_SIZING;
        return DefWindowProcW(window, message, first, second);
    }

private:
    /// Returns false for messages that Windows shall handle itself.
    bool handle(UINT message, WPARAM first, LPARAM second) {
        switch (message) {
        case WM_SIZE:
            if (first != SIZE_MINIMIZED)
                onSize(LOWORD(second), HIWORD(second));
            return true;
        case WM_SIZING:
            onSizing(first, *reinterpret_cast<RECT*>(second));
            return true;
        case WM_DPICHANGED:
            onScale(HIWORD(first), *reinterpret_cast<const RECT*>(second));
            return true;
        case WM_CLOSE:
            closed_ = true;
            ShowWindow(window_, SW_HIDE);
            return true;
        default:
            return false;
        }
    }

    void onSize(int width, int height) {
        ViewRect current(0, 0, width, height);
        view_.onSize(&current);
    }

    /// Let the plug-in choose the nearest size it supports. The edge opposite to the mouse stays.
    void onSizing(WPARAM edge, RECT& frame) {
        const auto border = sizeAround(window_, {});
        ViewRect wanted(0, 0, frame.right - frame.left - border.cx, frame.bottom - frame.top - border.cy);
        if (view_.checkSizeConstraint(&wanted) != kResultTrue)
            return;
        const auto size = sizeAround(window_, wanted);
        if (edge == WMSZ_LEFT || edge == WMSZ_TOPLEFT || edge == WMSZ_BOTTOMLEFT)
            frame.left = frame.right - size.cx;
        else
            frame.right = frame.left + size.cx;
        if (edge == WMSZ_TOP || edge == WMSZ_TOPLEFT || edge == WMSZ_TOPRIGHT)
            frame.top = frame.bottom - size.cy;
        else
            frame.bottom = frame.top + size.cy;
    }

    /// The window is now on a screen with another scale, where Windows suggests a place.
    void onScale(UINT dpi, const RECT& place) {
        SetWindowPos(window_, nullptr, place.left, place.top, 0, 0,
                     SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        scaleContent(view_, dpi);
        resizeContent(window_, sizeOf(view_));
    }

    HWND window_;
    IPlugView& view_;
    bool closed_ = false;
};

const wchar_t* windowClass() {
    static constexpr auto name = L"MusicGeneratorEffect";
    static const auto registered = [] {
        WNDCLASSEXW description{};
        description.cbSize = sizeof(description);
        description.style = CS_DBLCLKS;
        description.lpfnWndProc = Events::receive;
        description.hInstance = GetModuleHandleW(nullptr);
        description.hCursor = LoadCursorW(nullptr, IDC_ARROW);
        description.hbrBackground = static_cast<HBRUSH>(GetStockObject(BLACK_BRUSH));
        description.lpszClassName = name;
        return RegisterClassExW(&description);
    }();
    return registered ? name : nullptr;
}

/// An empty window that is not visible yet.
Window createWindow(IPlugView& view, const std::string& title) {
    DWORD style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    if (view.canResize() == kResultTrue)
        style |= WS_THICKFRAME | WS_MAXIMIZEBOX;
    const auto text = Vst::StringConvert::convert(title);
    return Window(CreateWindowExW(0, windowClass(), reinterpret_cast<const wchar_t*>(text.c_str()), style,
                                  CW_USEDEFAULT, CW_USEDEFAULT, 0, 0, nullptr, nullptr,
                                  GetModuleHandleW(nullptr), nullptr));
}

} // namespace

struct EditorWindow::Parts {
    IPtr<IPlugView> view;
    IPtr<Frame> frame;
    Window window;
    Events events;
};

EditorWindow::EditorWindow(const Plugin& plugin, const std::string& title) {
    auto view = plugin.createView();
    if (!view || view->isPlatformTypeSupported(kPlatformTypeHWND) != kResultTrue)
        throw Problem(problem::noWindow, "The plug-in has no window of its own.");
    auto window = createWindow(*view, title);
    if (!window)
        throw Problem(problem::internal, "Windows could not create a window.");
    auto frame = owned(new Frame(window.get()));
    view->setFrame(frame);
    scaleContent(*view, GetDpiForWindow(window.get()));
    resizeContent(window.get(), sizeOf(*view));
    if (view->attached(window.get(), kPlatformTypeHWND) != kResultOk) {
        view->setFrame(nullptr);
        throw Problem(problem::noWindow, "The window of the plug-in could not be opened.");
    }
    const auto handle = window.get();
    parts_.reset(new Parts{view, frame, std::move(window), {handle, *view}});
}

EditorWindow::~EditorWindow() {
    parts_->view->setFrame(nullptr);
    parts_->view->removed();
}

void EditorWindow::show() {
    ShowWindow(parts_->window.get(), SW_SHOWNORMAL);
    SetForegroundWindow(parts_->window.get());
}

bool EditorWindow::closed() const { return parts_->events.closed(); }

void* EditorWindow::content() const { return parts_->window.get(); }

} // namespace vst3host
