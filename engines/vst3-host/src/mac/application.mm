#include "mac/application.h"

#include "hosting/process.h"

#import <AppKit/AppKit.h>

namespace vst3host {
namespace {

void add(NSMenu* menu, SEL action, NSString* key) {
    [menu addItemWithTitle:NSStringFromSelector(action) action:action keyEquivalent:key];
}

} // namespace

void installMenu() {
    NSMenu* const edit = [[NSMenu alloc] initWithTitle:@"Edit"];
    add(edit, @selector(undo:), @"z");
    add(edit, @selector(redo:), @"Z");
    add(edit, @selector(cut:), @"x");
    add(edit, @selector(copy:), @"c");
    add(edit, @selector(paste:), @"v");
    add(edit, @selector(selectAll:), @"a");
    add(edit, @selector(performClose:), @"w");
    NSMenu* const bar = [[NSMenu alloc] init];
    [bar addItemWithTitle:@"Edit" action:nil keyEquivalent:@""].submenu = edit;
    [NSApplication sharedApplication].mainMenu = bar;
}

void allowWindows() {
    [NSApplication sharedApplication];
    installMenu();
    [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
    [NSApp finishLaunching]; // The event loop only starts later.
    [NSApp activate];
}

} // namespace vst3host
