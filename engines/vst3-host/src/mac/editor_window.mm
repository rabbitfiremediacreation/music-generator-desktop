#include "mac/editor_window.h"

#include "hosting/problem.h"

#import <AppKit/AppKit.h>

using namespace Steinberg;

/// Passes the size and the closing of the window on to the plug-in.
@interface PluginWindowDelegate : NSObject <NSWindowDelegate>
- (instancetype)initWithView:(IPlugView*)view;
@property(nonatomic, readonly) BOOL closed;
@end

@implementation PluginWindowDelegate {
    IPtr<IPlugView> _view;
}

- (instancetype)initWithView:(IPlugView*)view {
    if ((self = [super init]))
        _view = view;
    return self;
}

/// Let the plug-in choose the nearest size it supports.
- (NSSize)windowWillResize:(NSWindow*)window toSize:(NSSize)size {
    const NSRect content = [window contentRectForFrameRect:{NSZeroPoint, size}];
    ViewRect wanted(0, 0, static_cast<int32>(NSWidth(content)), static_cast<int32>(NSHeight(content)));
    if (_view->checkSizeConstraint(&wanted) != kResultTrue)
        return size;
    return [window frameRectForContentRect:NSMakeRect(0, 0, wanted.getWidth(), wanted.getHeight())].size;
}

- (void)windowDidResize:(NSNotification*)notification {
    const NSSize size = static_cast<NSWindow*>(notification.object).contentView.frame.size;
    ViewRect current(0, 0, static_cast<int32>(size.width), static_cast<int32>(size.height));
    _view->onSize(&current);
}

- (void)windowWillClose:(NSNotification*)__unused notification {
    _closed = YES;
}

@end

namespace vst3host {
namespace {

/// Resizes the window when the plug-in asks for it. The top edge stays where it is.
class Frame : public U::Implements<U::Directly<IPlugFrame>> {
public:
    explicit Frame(NSWindow* window) : window_(window) {}

    tresult PLUGIN_API resizeView(IPlugView*, ViewRect* size) override {
        NSRect frame = [window_ frameRectForContentRect:NSMakeRect(0, 0, size->getWidth(), size->getHeight())];
        frame.origin = {NSMinX(window_.frame), NSMaxY(window_.frame) - NSHeight(frame)};
        [window_ setFrame:frame display:YES];
        return kResultOk;
    }

private:
    __weak NSWindow* window_;
};

NSWindow* createWindow(IPlugView& view, const std::string& title) {
    ViewRect size;
    view.getSize(&size);
    NSWindowStyleMask style = NSWindowStyleMaskTitled | NSWindowStyleMaskClosable;
    if (view.canResize() == kResultTrue)
        style |= NSWindowStyleMaskResizable;
    NSWindow* const window =
        [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, size.getWidth(), size.getHeight())
                                    styleMask:style
                                      backing:NSBackingStoreBuffered
                                        defer:YES];
    window.releasedWhenClosed = NO;
    window.title = [NSString stringWithUTF8String:title.c_str()] ?: @"";
    [window center];
    return window;
}

} // namespace

struct EditorWindow::Parts {
    IPtr<IPlugView> view;
    IPtr<Frame> frame;
    NSWindow* window;
    PluginWindowDelegate* delegate;
};

EditorWindow::EditorWindow(const Plugin& plugin, const std::string& title) {
    [NSApplication sharedApplication];
    auto view = plugin.createView();
    if (!view || view->isPlatformTypeSupported(kPlatformTypeNSView) != kResultTrue)
        throw Problem("The plug-in has no window of its own.");
    NSWindow* const window = createWindow(*view, title);
    auto frame = owned(new Frame(window));
    view->setFrame(frame);
    if (view->attached((__bridge void*)window.contentView, kPlatformTypeNSView) != kResultOk) {
        view->setFrame(nullptr);
        throw Problem("The window of the plug-in could not be opened.");
    }
    PluginWindowDelegate* const delegate = [[PluginWindowDelegate alloc] initWithView:view];
    window.delegate = delegate;
    parts_ = std::make_unique<Parts>(Parts{view, frame, window, delegate});
}

EditorWindow::~EditorWindow() {
    parts_->window.delegate = nil;
    parts_->view->setFrame(nullptr);
    parts_->view->removed();
    [parts_->window close];
}

void EditorWindow::show() {
    // Without an entry in the Dock, but still able to come to the front and take text.
    [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
    [NSApp finishLaunching]; // The event loop only starts later.
    [parts_->window makeKeyAndOrderFront:nil];
    [NSApp activate];
}

bool EditorWindow::closed() const { return parts_->delegate.closed; }

void* EditorWindow::content() const { return (__bridge void*)parts_->window.contentView; }

} // namespace vst3host
