target_sources(vst3_hosting PRIVATE
    windows/audio_output.cpp
    windows/child_process.cpp
    windows/editor_window.cpp
    windows/main_loop.cpp
    windows/process.cpp
    windows/usual_places.cpp
    ${sdk_hosting_sources}/module_win32.cpp
)
target_compile_definitions(vst3_hosting PUBLIC NOMINMAX UNICODE)
target_link_libraries(vst3_hosting PUBLIC winmm)
if(MSVC)
    target_compile_options(vst3_hosting PUBLIC /utf-8 /Zc:__cplusplus PRIVATE /W4)
endif()

# Every program that loads plug-ins needs the manifest.
target_sources(vst3_hosting INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/windows/vst3-host.manifest)
