#include <public.sdk/source/main/pluginfactory.h>

#include <csignal>

// Crashes as soon as a host asks for its content.
SMTG_EXPORT_SYMBOL Steinberg::IPluginFactory* PLUGIN_API GetPluginFactory() {
    std::raise(SIGSEGV);
    return nullptr;
}
