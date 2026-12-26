#include "hosting/usual_places.h"

#include <filesystem>

#include <windows.h>

#include <shlobj.h>

namespace vst3host {

/// The folders of the user and of the computer. The search of the SDK is not used, as it gives up
/// at the first folder it may not read.
std::vector<std::string> usualPlaces() {
    std::vector<std::string> folders;
    for (const auto& id : {FOLDERID_UserProgramFilesCommon, FOLDERID_ProgramFilesCommon}) {
        PWSTR folder = nullptr;
        if (SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY, nullptr, &folder) == S_OK)
            folders.push_back((std::filesystem::path(folder) / "VST3").string());
        CoTaskMemFree(folder);
    }
    return folders;
}

} // namespace vst3host
