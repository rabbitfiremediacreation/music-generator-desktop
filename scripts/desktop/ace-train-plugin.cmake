# Appended to the pinned CMakeLists.txt of HOT-Step-CPP by prepare-ace-train.mjs. It builds
# ace-train as a library that the app's sandboxed helper loads, with all backends linked in.
set(DESKTOP_SCRIPTS ${CMAKE_CURRENT_LIST_DIR})

add_library(ace-train-plugin SHARED
    ${CMAKE_CURRENT_SOURCE_DIR}/tools/ace-train.cpp
    ${DESKTOP_SCRIPTS}/engine-sandbox.mm
    ${DESKTOP_SCRIPTS}/macos-plugin-main.cpp)
target_compile_definitions(ace-train-plugin PRIVATE main=music_generator_upstream_main)
target_link_libraries(ace-train-plugin PRIVATE yyjson luajit yue2-aitk-kernels "-framework Foundation")
link_ggml_backends(ace-train-plugin)
target_link_options(ace-train-plugin PRIVATE "LINKER:-exported_symbol,_music_generator_engine_main_v1")
set_target_properties(ace-train-plugin PROPERTIES
    OUTPUT_NAME ace-train PREFIX "" SUFFIX ""
    LIBRARY_OUTPUT_DIRECTORY ${CMAKE_CURRENT_BINARY_DIR}/plugin)
