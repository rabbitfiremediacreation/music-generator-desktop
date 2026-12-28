// Runs ignored tests of the app through the real VST 3 host. On macOS they run inside a sandboxed
// bundle. Opens no window and plays no sound. macOS on Apple Silicon and Windows x64.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import path from "node:path";
import { platform, root } from "./native-build.mjs";

const testApp = platform === "windows" ? "./vst3-test-app-windows.mjs" : "./vst3-test-app.mjs";
const { packTestApp, runTestApp, testPlugins } = await import(testApp);

/** Run the Rust tests whose names start with `tests`, exactly one each. */
export async function runAppTests(...tests) {
  const manifest = path.join(root, "src-tauri/Cargo.toml");
  const built = execFileSync("cargo", ["test", "--locked", "--lib", "--no-run", "--message-format", "json", "--manifest-path", manifest],
    { encoding: "utf8", maxBuffer: 2 ** 28, stdio: ["ignore", "pipe", "inherit"] });
  const { executable } = built.trim().split("\n").map(line => JSON.parse(line)).findLast(message => message.executable);
  await packTestApp(executable);
  const report = await runTestApp([...tests, "--ignored", "--nocapture"], { VST3_PLUGINS: await testPlugins() });
  console.log(report);
  assert.match(report, new RegExp(`^test result: ok\\. ${tests.length} passed`, "m"));
}
