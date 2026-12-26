#include "misbehave.h"

#include <public.sdk/source/main/pluginfactory.h>

// Crashes as soon as a host asks for its content.
SMTG_EXPORT_SYMBOL Steinberg::IPluginFactory* PLUGIN_API GetPluginFactory() {
    crash();
    return nullptr;
}
