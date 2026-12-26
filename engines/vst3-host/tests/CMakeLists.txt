# The plug-ins for the tests: examples of the SDK and our own that misbehave on purpose.
smtg_add_vst3plugin(test-effects SOURCES_LIST
    plugins/effects.cpp
    plugins/slider_view.mm
)
target_link_libraries(test-effects PRIVATE sdk "-framework AppKit")
target_compile_options(test-effects PRIVATE $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)
foreach(name crash hang)
    smtg_add_vst3plugin(${name}-on-load SOURCES_LIST plugins/${name}_on_load.cpp)
    target_link_libraries(${name}-on-load PRIVATE sdk)
endforeach()

# The effects of test-effects behind a wait, as if a dialog asked for a licence.
smtg_add_vst3plugin(slow-on-load SOURCES_LIST
    plugins/effects.cpp
    plugins/slider_view.mm
    plugins/slow_on_load.cpp
)
target_link_libraries(slow-on-load PRIVATE sdk "-framework AppKit")
target_compile_options(slow-on-load PRIVATE $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)

set(own_plugins test-effects crash-on-load hang-on-load slow-on-load)
set(sdk_plugins adelay again mda-vst3)
foreach(name ${own_plugins})
    smtg_target_set_bundle(${name}
        BUNDLE_IDENTIFIER "de.alphatester.music-generator.vst3-host.${name}"
        COMPANY_NAME "Music Generator")
endforeach()
add_custom_target(test_plugins ALL DEPENDS ${own_plugins} ${sdk_plugins})

add_library(audio_thread_guard SHARED audio_thread_guard.cpp)

add_executable(hosting_tests
    main.cpp
    support.cpp
    messages_test.cpp
    preview_test.cpp
    render_test.cpp
    state_test.cpp
    wave_file_test.cpp
    window_test.mm
)
target_compile_options(hosting_tests PRIVATE -Wall -Wextra $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)
target_link_libraries(hosting_tests PRIVATE vst3_hosting audio_thread_guard)
add_dependencies(hosting_tests test_plugins)
add_test(NAME hosting COMMAND hosting_tests)
set_tests_properties(hosting PROPERTIES TIMEOUT 120 ENVIRONMENT "VST3_PLUGINS=$<TARGET_PROPERTY:adelay,SMTG_PLUGIN_PACKAGE_PATH>/..")
