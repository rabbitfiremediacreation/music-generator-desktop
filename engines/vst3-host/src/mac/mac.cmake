target_sources(vst3_hosting PRIVATE
    mac/application.mm
    mac/audio_output.cpp
    mac/child_process.cpp
    mac/editor_window.mm
    mac/main_loop.mm
    mac/process.cpp
    mac/usual_places.cpp
    ${sdk_hosting_sources}/module_mac.mm
)
target_compile_options(vst3_hosting PRIVATE -Wall -Wextra $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)
target_link_libraries(vst3_hosting PUBLIC "-framework AppKit" "-framework AudioToolbox")

# The XPC service. Starts vst3-host outside the sandbox of the app.
add_executable(vst3-host-service service/main.c)
target_compile_options(vst3-host-service PRIVATE -Wall -Wextra)
