#pragma once

namespace vst3host {

/// Let this process show windows and take text, without an entry in the Dock. Call it before a
/// plug-in loads, which may already ask for a login or a licence.
void allowWindows();

/// The menu behind the usual shortcuts for editing text and closing a window. It is never visible,
/// as this process has no menu bar.
void installMenu();

} // namespace vst3host
