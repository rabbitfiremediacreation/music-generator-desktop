#include "slider_view.h"

#import <AppKit/AppKit.h>

using namespace Steinberg;

@interface TestEffectSlider : NSSlider
@property(nonatomic, copy) void (^onChange)(double);
@end

@implementation TestEffectSlider
- (void)report {
    self.onChange(self.doubleValue);
}
@end

namespace {

class SliderView : public Vst::EditorView {
public:
    SliderView(Vst::EditController* controller, Vst::ParamID parameter)
        : EditorView(controller), parameter_(parameter) {
        rect = ViewRect(0, 0, 320, 80);
    }

    tresult PLUGIN_API isPlatformTypeSupported(FIDString type) override {
        return FIDStringsEqual(type, kPlatformTypeNSView) ? kResultTrue : kResultFalse;
    }

    tresult PLUGIN_API attached(void* parent, FIDString type) override {
        slider_ = [[TestEffectSlider alloc] initWithFrame:NSMakeRect(20, 20, 280, 40)];
        slider_.doubleValue = controller->getParamNormalized(parameter_);
        slider_.target = slider_;
        slider_.action = @selector(report);
        Vst::EditController* const owner = controller;
        const auto parameter = parameter_;
        slider_.onChange = ^(double value) {
          owner->beginEdit(parameter);
          owner->setParamNormalized(parameter, value);
          owner->performEdit(parameter, value);
          owner->endEdit(parameter);
        };
        [(__bridge NSView*)parent addSubview:slider_];
        return EditorView::attached(parent, type);
    }

    tresult PLUGIN_API removed() override {
        [slider_ removeFromSuperview];
        slider_ = nil;
        return EditorView::removed();
    }

private:
    Vst::ParamID parameter_;
    TestEffectSlider* slider_ = nil;
};

} // namespace

IPlugView* createSliderView(Vst::EditController* controller, Vst::ParamID parameter) {
    return new SliderView(controller, parameter);
}
