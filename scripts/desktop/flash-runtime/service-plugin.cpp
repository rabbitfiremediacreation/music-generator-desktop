#include <crt_externs.h>

// The unchanged program of the publisher, linked as a library.
extern "C" int service_main(int argc, char **argv) __asm("_main");

/// Show the service its own arguments: Rust reads them from the process, not from main.
extern "C" int music_generator_engine_main_v1(int argc, char **argv) {
    *_NSGetArgc() = argc;
    *_NSGetArgv() = argv;
    return service_main(argc, argv);
}
