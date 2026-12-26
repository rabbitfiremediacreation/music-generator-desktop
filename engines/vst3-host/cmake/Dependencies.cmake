set(VST3_SDK "" CACHE PATH "Folder with the pinned VST 3 SDK, see scripts/desktop/prepare-vst3-sdk.mjs")
set(JSON_INCLUDE "" CACHE PATH "Folder with the pinned nlohmann/json.hpp")
if(NOT EXISTS "${VST3_SDK}/CMakeLists.txt" OR NOT EXISTS "${JSON_INCLUDE}/nlohmann/json.hpp")
    message(FATAL_ERROR "Build through scripts/desktop/vst3-host.mjs, it downloads the pinned sources")
endif()

# The SDK would otherwise link every build into the plug-in folder of the user.
set(SMTG_CREATE_PLUGIN_LINK OFF CACHE BOOL "" FORCE)
set(SMTG_RUN_VST_VALIDATOR OFF CACHE BOOL "" FORCE)
set(SMTG_CREATE_MODULE_INFO OFF CACHE BOOL "" FORCE)
set(SMTG_ENABLE_AUV2_BUILDS OFF CACHE BOOL "" FORCE)
set(SMTG_BUILD_UNIVERSAL_BINARY OFF CACHE BOOL "" FORCE)
set(SMTG_USE_STATIC_CRT ON CACHE BOOL "" FORCE)
# Only the tests need the example plug-ins, and only those for macOS the toolkit of their windows.
set(SMTG_ENABLE_VST3_PLUGIN_EXAMPLES ${BUILD_TESTING} CACHE BOOL "" FORCE)
set(SMTG_ENABLE_VSTGUI_SUPPORT OFF CACHE BOOL "" FORCE)
if(APPLE AND BUILD_TESTING)
    set(SMTG_ENABLE_VSTGUI_SUPPORT ON CACHE BOOL "" FORCE)
endif()

# Used by the SDK's functions to add the module entry point.
set(public_sdk_SOURCE_DIR ${VST3_SDK}/public.sdk)

add_subdirectory(${VST3_SDK} ${CMAKE_BINARY_DIR}/vst3sdk EXCLUDE_FROM_ALL SYSTEM)

add_library(json INTERFACE)
target_include_directories(json SYSTEM INTERFACE ${JSON_INCLUDE})
