#include <Python.h>

#include <climits>
#include <cstdint>
#include <filesystem>
#include <mach-o/dyld.h>

namespace {
void check(PyStatus status) {
    if (PyStatus_Exception(status)) Py_ExitStatusException(status);
}

void preferPackages(const std::filesystem::path &folder) {
    PyObject *entry = PyUnicode_DecodeFSDefault(folder.c_str());
    if (!entry || PyList_Insert(PySys_GetObject("path"), 0, entry) != 0) Py_FatalError("Invalid package folder");
    Py_DECREF(entry);
}
}  // namespace

/// Python's own command line on the packaged environment next to this plug-in.
/// The service starts its workers through sys.executable, so that names the signed host program.
/// MLX ships a separate build for macOS 26.2 and later, which comes first where it runs.
extern "C" int music_generator_engine_main_v1(int argc, char **argv) {
    const auto home = std::filesystem::path(argv[0]).parent_path() / "python";
    char host[PATH_MAX];
    uint32_t size = sizeof(host);
    if (_NSGetExecutablePath(host, &size) != 0) return 1;

    PyPreConfig preconfig;
    PyPreConfig_InitIsolatedConfig(&preconfig);
    preconfig.utf8_mode = 1;
    check(Py_PreInitialize(&preconfig));

    PyConfig config;
    PyConfig_InitIsolatedConfig(&config);
    config.parse_argv = 1;
    config.write_bytecode = 0;
    check(PyConfig_SetBytesString(&config, &config.home, home.c_str()));
    check(PyConfig_SetBytesString(&config, &config.executable, host));
    check(PyConfig_SetBytesArgv(&config, argc, argv));
    check(Py_InitializeFromConfig(&config));
    PyConfig_Clear(&config);
    if (__builtin_available(macOS 26.2, *)) preferPackages(home / "macos26");
    return Py_RunMain();
}
