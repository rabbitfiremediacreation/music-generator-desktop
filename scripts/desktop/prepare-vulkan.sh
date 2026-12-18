#!/usr/bin/env bash
set -euo pipefail

# Download the pinned SDK archive and reject it unless its checksum matches.
fetch() {
  curl --fail --location --retry 3 "$1" -o "$3"
  echo "$2  $3" | sha256sum --check
}

# Make the SDK available to the following workflow steps.
publish() {
  echo "VULKAN_SDK=$1" >> "$GITHUB_ENV"
  echo "$2" >> "$GITHUB_PATH"
}

if [[ "$RUNNER_OS" == Windows ]]; then
  cd "$RUNNER_TEMP"
  fetch https://sdk.lunarg.com/sdk/download/1.4.357.0/windows/vulkansdk-windows-X64-1.4.357.0.exe \
    81f474711e9042f4cd22b31b2f7a8870db2e428b21586fb43dd80150be97310d vulkan-sdk.exe
  ./vulkan-sdk.exe --root 'C:\VulkanSDK\1.4.357.0' --accept-licenses --default-answer --confirm-command install
  publish 'C:\VulkanSDK\1.4.357.0' 'C:\VulkanSDK\1.4.357.0\Bin'
else
  fetch https://sdk.lunarg.com/sdk/download/1.4.309.0/linux/vulkansdk-linux-x86_64-1.4.309.0.tar.xz \
    616a25a9d8b33336e83957f97ca273b8e95461649723354300d02c26ae52a1f6 "$RUNNER_TEMP/vulkan.tar.xz"
  mkdir -p "$RUNNER_TEMP/vulkan"
  tar -xf "$RUNNER_TEMP/vulkan.tar.xz" -C "$RUNNER_TEMP/vulkan" 1.4.309.0/x86_64
  publish "$RUNNER_TEMP/vulkan/1.4.309.0/x86_64" "$RUNNER_TEMP/vulkan/1.4.309.0/x86_64/bin"
fi
