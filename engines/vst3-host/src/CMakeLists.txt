set(sdk_hosting_sources ${public_sdk_SOURCE_DIR}/source/vst/hosting)

# Everything that knows plug-ins. Knows neither XPC nor the app.
add_library(vst3_hosting STATIC
    hosting/block_processor.cpp
    hosting/component_handler.cpp
    hosting/inspection.cpp
    hosting/loading_signal.cpp
    hosting/messages.cpp
    hosting/plugin.cpp
    hosting/preview.cpp
    hosting/render.cpp
    hosting/scan.cpp
    hosting/stop_watcher.cpp
    hosting/wave_file.cpp
    mac/application.mm
    mac/audio_output.cpp
    mac/child_process.cpp
    mac/edit_session.mm
    mac/editor_window.mm
    mac/main_loop.mm
    ${sdk_hosting_sources}/module_mac.mm
    ${public_sdk_SOURCE_DIR}/source/common/memorystream.cpp
    ${public_sdk_SOURCE_DIR}/source/vst/vstpresetfile.cpp
)
target_include_directories(vst3_hosting PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_compile_options(vst3_hosting PRIVATE -Wall -Wextra $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)
target_link_libraries(vst3_hosting PUBLIC sdk_hosting json
    "-framework AppKit" "-framework AudioToolbox")

# Loads the plug-ins. One process for every job.
add_executable(vst3-host main.cpp)
target_link_libraries(vst3-host PRIVATE vst3_hosting)

# The XPC service. Starts vst3-host outside the sandbox of the app.
add_executable(vst3-host-service service/main.c)
target_compile_options(vst3-host-service PRIVATE -Wall -Wextra)
