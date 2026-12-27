set(sdk_hosting_sources ${public_sdk_SOURCE_DIR}/source/vst/hosting)

# Everything that knows plug-ins. Knows neither XPC nor the app.
add_library(vst3_hosting STATIC
    hosting/block_processor.cpp
    hosting/component_handler.cpp
    hosting/edit_session.cpp
    hosting/inspection.cpp
    hosting/live_audio.cpp
    hosting/live_session.cpp
    hosting/loading_signal.cpp
    hosting/messages.cpp
    hosting/plugin.cpp
    hosting/preview.cpp
    hosting/render.cpp
    hosting/scan.cpp
    hosting/stop_watcher.cpp
    hosting/wave_file.cpp
    ${public_sdk_SOURCE_DIR}/source/common/memorystream.cpp
    ${public_sdk_SOURCE_DIR}/source/vst/vstpresetfile.cpp
)
target_include_directories(vst3_hosting PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_link_libraries(vst3_hosting PUBLIC sdk_hosting json)

# Loads the plug-ins. One process for every job.
add_executable(vst3-host main.cpp)
target_link_libraries(vst3-host PRIVATE vst3_hosting)

if(APPLE)
    include(mac/mac.cmake)
else()
    include(windows/windows.cmake)
endif()
