#pragma once

#include <stdexcept>

#ifdef _WIN32
#include <windows.h>
#else
#include <dlfcn.h>
#endif

namespace audio_cpp {

using VersionFunction = const char *(*)();

#if defined(_WIN32)
/** Load SOXR from the launcher folder, where the native runtime finds it as well. */
inline VersionFunction bundled_resampler() {
    auto *bundled = LoadLibraryExA("soxr.dll", nullptr, LOAD_LIBRARY_SEARCH_APPLICATION_DIR);
    if (!bundled) throw std::runtime_error("Could not load bundled soxr.dll");
    return reinterpret_cast<VersionFunction>(
        reinterpret_cast<void *>(GetProcAddress(bundled, "soxr_version")));
}
#elif defined(__APPLE__)
/** The native runtime resolves SOXR by its install name. Load the signed sibling first. */
inline VersionFunction bundled_resampler() {
    auto *bundled = dlopen("@loader_path/libsoxr.dylib", RTLD_NOW | RTLD_LOCAL);
    if (!bundled) throw std::runtime_error("Could not load bundled libsoxr.dylib");
    auto *resolved = dlopen("libsoxr.dylib", RTLD_NOW | RTLD_NOLOAD);
    if (resolved != bundled) throw std::runtime_error("Could not resolve the bundled SOXR install name");
    dlclose(resolved);
    return reinterpret_cast<VersionFunction>(dlsym(bundled, "soxr_version"));
}
#else
/** The $ORIGIN search path selects the sibling, and its SONAME keeps it for the native runtime. */
inline VersionFunction bundled_resampler() {
    auto *bundled = dlopen("libsoxr.so.0", RTLD_NOW | RTLD_LOCAL);
    if (!bundled) throw std::runtime_error("Could not load bundled libsoxr.so.0");
    return reinterpret_cast<VersionFunction>(dlsym(bundled, "soxr_version"));
}
#endif

/** Load the bundled reference resampler for this process and return its version. */
inline const char *load_reference_resampler() {
    const auto version = bundled_resampler();
    if (!version) throw std::runtime_error("Bundled SOXR did not report its version");
    return version();
}

}  // namespace audio_cpp
