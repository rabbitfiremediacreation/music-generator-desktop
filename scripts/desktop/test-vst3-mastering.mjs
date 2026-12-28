// Masters songs through the real VST 3 host, and plays through its live insert.
import { runAppTests } from "./vst3-app-tests.mjs";

await runAppTests("mastering::effect::tests::real", "mastering::effect::live::tests::real");
