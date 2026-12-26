if(APPLE)
    set(slider_view plugins/slider_view.mm)
else()
    set(slider_view plugins/slider_view_windows.cpp)
endif()

# The plug-ins for the tests: examples of the SDK and our own that misbehave on purpose.
smtg_add_vst3plugin(test-effects SOURCES_LIST plugins/effects.cpp ${slider_view})
# The effects of test-effects behind a wait, as if a dialog asked for a licence.
smtg_add_vst3plugin(slow-on-load SOURCES_LIST plugins/effects.cpp ${slider_view} plugins/slow_on_load.cpp)
foreach(name crash hang)
    smtg_add_vst3plugin(${name}-on-load SOURCES_LIST plugins/${name}_on_load.cpp)
endforeach()

set(own_plugins test-effects crash-on-load hang-on-load slow-on-load)
set(sdk_plugins adelay mda-vst3)
foreach(name ${own_plugins})
    target_link_libraries(${name} PRIVATE sdk)
endforeach()

add_executable(hosting_tests
    main.cpp
    support.cpp
    messages_test.cpp
    live_test.cpp
    preview_test.cpp
    render_test.cpp
    state_test.cpp
    wave_file_test.cpp
)
target_link_libraries(hosting_tests PRIVATE vst3_hosting)

if(APPLE)
    list(APPEND sdk_plugins again)
    foreach(name ${own_plugins})
        smtg_target_set_bundle(${name}
            BUNDLE_IDENTIFIER "de.alphatester.music-generator.vst3-host.${name}"
            COMPANY_NAME "Music Generator")
        target_link_libraries(${name} PRIVATE "-framework AppKit")
        target_compile_options(${name} PRIVATE $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)
    endforeach()
    # Only dyld lets a library count the locks and allocations of a whole process.
    add_library(audio_thread_guard SHARED audio_thread_guard.cpp)
    target_sources(hosting_tests PRIVATE audio_thread_test.cpp window_test.mm)
    target_compile_options(hosting_tests PRIVATE -Wall -Wextra $<$<COMPILE_LANGUAGE:OBJCXX>:-fobjc-arc>)
    target_link_libraries(hosting_tests PRIVATE audio_thread_guard)
else()
    target_sources(hosting_tests PRIVATE window_test_windows.cpp)
endif()

add_custom_target(test_plugins ALL DEPENDS ${own_plugins} ${sdk_plugins})
add_dependencies(hosting_tests test_plugins)
add_test(NAME hosting COMMAND hosting_tests)
set(plugin "$<TARGET_GENEX_EVAL:adelay,$<TARGET_PROPERTY:adelay,SMTG_PLUGIN_PACKAGE_PATH>>")
set_tests_properties(hosting PROPERTIES TIMEOUT 120 ENVIRONMENT "VST3_PLUGINS=${plugin}/..")
