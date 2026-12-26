// Masters songs through the real VST 3 host, from the tests of the app inside a sandboxed bundle.
// Opens no window and plays no sound. macOS on Apple Silicon only.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import path from "node:path";
import { root } from "./native-build.mjs";
import { packTestApp, runTestApp, testPlugins } from "./vst3-test-app.mjs";

const manifest = path.join(root, "src-tauri/Cargo.toml");
const built = execFileSync("cargo", ["test", "--locked", "--lib", "--no-run", "--message-format", "json", "--manifest-path", manifest],
  { encoding: "utf8", maxBuffer: 2 ** 28, stdio: ["ignore", "pipe", "inherit"] });
const { executable } = built.trim().split("\n").map(line => JSON.parse(line)).findLast(message => message.executable);
await packTestApp(executable);
const report = await runTestApp(["mastering::effect::tests::real", "--ignored", "--nocapture"], { VST3_PLUGINS: await testPlugins() });
console.log(report);
assert.match(report, /^test result: ok\. 1 passed/m);
