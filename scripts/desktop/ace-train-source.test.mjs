import { test } from "node:test";
import assert from "node:assert/strict";
import { withPlugin } from "./ace-train-source.mjs";

const rule = "# " + "─".repeat(77);
const cmake = `project(acestep-ggml LANGUAGES C CXX)
add_executable(ace-train tools/ace-train.cpp)

${rule}
# VST3 Hosting Library + vst-host tool
${rule}
add_library(vst3-hosting STATIC missing.cpp)
`;

test("the plug-in replaces only the VST3 host", () => {
  assert.equal(withPlugin(cmake, "/scripts/plugin.cmake"), `project(acestep-ggml LANGUAGES C CXX OBJC OBJCXX)
add_executable(ace-train tools/ace-train.cpp)

include("/scripts/plugin.cmake")
`);
});

test("a changed project is noticed", () => {
  assert.throws(() => withPlugin(cmake.replace("VST3 Hosting", "Plug-in Hosting"), ""), /changed/);
  assert.throws(() => withPlugin(cmake.replace("acestep-ggml", "other"), ""), /changed/);
});
