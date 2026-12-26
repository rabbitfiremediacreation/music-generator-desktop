#include "slider_view.h"

#include <pluginterfaces/gui/iplugviewcontentscalesupport.h>

#include <windows.h>

using namespace Steinberg;

namespace {

class SliderView : public Vst::EditorView, public IPlugViewContentScaleSupport {
public:
    SliderView(Vst::EditController* controller, Vst::ParamID parameter)
        : EditorView(controller), parameter_(parameter) {
        rect = ViewRect(0, 0, 320, 80);
    }

    tresult PLUGIN_API isPlatformTypeSupported(FIDString type) override {
        return FIDStringsEqual(type, kPlatformTypeHWND) ? kResultTrue : kResultFalse;
    }

    tresult PLUGIN_API attached(void* parent, FIDString type) override {
        slider_ = CreateWindowExW(0, L"STATIC", nullptr, WS_CHILD | WS_VISIBLE, 0, 0, rect.getWidth(),
                                  rect.getHeight(), static_cast<HWND>(parent), nullptr, nullptr, nullptr);
        SetWindowLongPtrW(slider_, GWLP_USERDATA, reinterpret_cast<LONG_PTR>(this));
        SetWindowLongPtrW(slider_, GWLP_WNDPROC, reinterpret_cast<LONG_PTR>(receive));
        return EditorView::attached(parent, type);
    }

    tresult PLUGIN_API removed() override {
        DestroyWindow(slider_);
        return EditorView::removed();
    }

    tresult PLUGIN_API setContentScaleFactor(ScaleFactor factor) override {
        ViewRect scaled(0, 0, static_cast<int32>(320 * factor), static_cast<int32>(80 * factor));
        return plugFrame->resizeView(this, &scaled);
    }

    tresult PLUGIN_API onSize(ViewRect* size) override {
        SetWindowPos(slider_, nullptr, 0, 0, size->getWidth(), size->getHeight(), SWP_NOZORDER);
        return EditorView::onSize(size);
    }

    OBJ_METHODS(SliderView, EditorView)
    DEFINE_INTERFACES
        DEF_INTERFACE(IPlugViewContentScaleSupport)
    END_DEFINE_INTERFACES(EditorView)
    REFCOUNT_METHODS(EditorView)

private:
    /// A click sets the value: 0 on the left, 1 on the right.
    static LRESULT CALLBACK receive(HWND window, UINT message, WPARAM first, LPARAM second) {
        if (message == WM_LBUTTONDOWN) {
            auto* const view = reinterpret_cast<SliderView*>(GetWindowLongPtrW(window, GWLP_USERDATA));
            view->turnTo(static_cast<double>(LOWORD(second)) / view->rect.getWidth());
            return 0;
        }
        return DefWindowProcW(window, message, first, second);
    }

    void turnTo(double value) {
        controller->beginEdit(parameter_);
        controller->setParamNormalized(parameter_, value);
        controller->performEdit(parameter_, value);
        controller->endEdit(parameter_);
    }

    Vst::ParamID parameter_;
    HWND slider_ = nullptr;
};

} // namespace

IPlugView* createSliderView(Vst::EditController* controller, Vst::ParamID parameter) {
    return new SliderView(controller, parameter);
}
