#pragma once

#include "hosting/plugin.h"

#include <pluginterfaces/base/funknownimpl.h>

#include <memory>
#include <string>

namespace vst3host {

/// A window with the controls of the plug-in. Throws a Problem if the plug-in has none.
class EditorWindow {
public:
    EditorWindow(const Plugin& plugin, const std::string& title);
    ~EditorWindow();
    EditorWindow(const EditorWindow&) = delete;
    EditorWindow& operator=(const EditorWindow&) = delete;

    void show();
    /// Whether the user has closed the window.
    bool closed() const;
    /// The NSView that contains the view of the plug-in.
    void* content() const;

private:
    struct Parts;
    std::unique_ptr<Parts> parts_;
};

} // namespace vst3host
