// Opens the window of an effect and plays a groove through it. Give the path of a .vst3 bundle to
// use your own effect instead of an example of the VST 3 SDK.
import { realpath } from "node:fs/promises";
import path from "node:path";
import { run } from "./native-build.mjs";
import { buildTestApp, testPlugins, testProgram } from "./vst3-test-app.mjs";

await buildTestApp();
const bundle = await realpath(process.argv[2] ?? path.join(await testPlugins(), "again.vst3"));
await run(testProgram, ["demo", bundle]);
