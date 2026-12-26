#include <public.sdk/source/main/pluginfactory.h>

#include <unistd.h>

// Never returns when a host asks for its content.
SMTG_EXPORT_SYMBOL Steinberg::IPluginFactory* PLUGIN_API GetPluginFactory() {
    for (;;)
        pause();
}
