// Sends a track of the stem mixer through the real VST 3 host.
import { runAppTests } from "./vst3-app-tests.mjs";

await runAppTests("stems::effect::tests::real");
