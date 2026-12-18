import { audioCppRuntime, executableName, shipsNativeEngines } from "./native-build.mjs";

const libraries = {
  macos: { required: ["libaudiocpp.0.dylib", "libsoxr.dylib"], optional: /^$/ },
  windows: {
    required: ["audiocpp.dll", "ggml.dll", "ggml-base.dll", "ggml-vulkan.dll", "ggml-cpu-x64.dll", "soxr.dll"],
    optional: /^(ggml-cpu-\w+|msvcp140\w*|vcruntime140\w*|vcomp140)\.dll$/,
  },
  linux: {
    required: ["libaudiocpp.so.0", "libggml.so.0", "libggml-base.so.0", "libggml-vulkan.so", "libggml-cpu-x64.so", "libsoxr.so.0"],
    optional: /^libggml-cpu-\w+\.so$/,
  },
};

/** Files of the audio.cpp package; optional ones are the processor variants and the Windows C++ runtime. */
export function audioCppInventory(buildTarget) {
  if (!shipsNativeEngines(buildTarget)) return { required: [], optional: /^$/ };
  const { required, optional } = libraries[buildTarget.platform];
  return {
    required: [
      "LICENSE", "LICENSE.soxr", "soxr-0.1.3-Source.tar.xz", executableName("audiocpp_cli", buildTarget),
      ...audioCppRuntime.model_specs.map(spec => spec.path), ...required,
    ],
    optional,
  };
}
