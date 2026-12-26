#include "misbehave.h"

#include <public.sdk/source/main/pluginfactory.h>

// Hangs while the system still loads it, when it also blocks a normal exit of the process.
static const bool loaded = [] {
    hang();
    return true;
}();

SMTG_EXPORT_SYMBOL Steinberg::IPluginFactory* PLUGIN_API GetPluginFactory() { return nullptr; }
