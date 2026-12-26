import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { homedir } from "node:os";
import path from "node:path";
import yue2 from "../../models/yue2-runtime.json" with { type: "json" };
import { aceMacPlugin, audioCppDirectory, isAppleSilicon, run, shipsNativeEngines, target } from "./common.mjs";
import { trainingFolder, trainingPlugins } from "./prepare-training.mjs";
import { vst3Programs } from "./vst3-host.mjs";
import { mlxBuilds } from "./mlx-plugin.mjs";

const entitlements = file => execFileSync("codesign",["-d","--entitlements",":-","--xml",file],{encoding:"utf8",stdio:["ignore","pipe","pipe"]});

/** Only the process that loads foreign effects may load code with other signatures, and nothing in the service has more rights. */
export async function verifyVst3Service(app) {
  const { service, host, launcher } = vst3Programs(app);
  await run("codesign", ["--verify", "--deep", "--strict", service]);
  assert.deepEqual(entitlements(host).match(/<key>[^<]+<\/key>/g), ["<key>com.apple.security.cs.disable-library-validation</key>"]);
  assert.equal(entitlements(launcher), "", "The effect service needs no entitlements");
  assert.equal((await readdir(path.join(service, "Contents/Resources/licenses"))).length, 2, "License texts of the effect host are missing");
}

export async function verifyMacSandbox(app, engines, utilities, probeWithArchives) {
  const enabled = (xml,key) => xml.includes(`<key>${key}</key><true/>`) || new RegExp(`<key>${key.replaceAll(".","\\.")}</key>\\s*<true\\s*/>`).test(xml);
  const parent = entitlements(app);
  assert(enabled(parent,"com.apple.security.app-sandbox"), "Main app is not sandboxed");
  assert(!enabled(parent,"com.apple.security.inherit"), "Main app must not use child inheritance");
  assert(!parent.includes("com.apple.security.cs."), "Foreign code must stay out of the main app");
  const cover = path.resolve(utilities, "../cover-art");
  await run("codesign", ["--verify", "--strict", path.join(cover, "libstable-diffusion.dylib")]);
  const helpers = [path.join(cover, "sd-cli"), path.join(path.dirname(app), "music-engine-supervisor"),
    path.join(utilities, "mp3-codec"), path.join(utilities, "title/music-title"), path.join(utilities, "title/music-vision")];
  const plugins = [path.join(engines["ace-step"], aceMacPlugin)];
  if (shipsNativeEngines()) plugins.push(path.join(engines["audio-cpp"], audioCppDirectory, "audiocpp_cli"));
  if (engines.magenta) plugins.push(path.join(engines.magenta, "magenta/mrt2-record"));
  if (engines["flash-mlx"]) plugins.push(...mlxBuilds.map(build => path.join(engines["flash-mlx"], "flash-mlx", build.folder, "flash-mlx")));
  if (engines["flash-runtime"]) plugins.push(...["flash-service", "flash-python"].map(name => path.join(engines["flash-runtime"], "flash-runtime", name)));
  if (engines.audiocraft) plugins.push(path.join(engines.audiocraft, "audiocraft/audiocraft-synth"));
  if (target.arch === "arm64") {
    plugins.push(path.join(engines.pytorch, "mimetic-synth"), path.join(engines.pytorch, "text2midi/text2midi-runner"), path.join(engines.pytorch, "pytorch/stem-runner"));
  }
  if (target.arch === "arm64") plugins.push(...trainingPlugins.map(name => path.join(utilities, trainingFolder, name)));
  if (shipsNativeEngines()) plugins.push(path.join(engines.yue2, yue2.executable), path.join(engines.yue2, yue2.planner));
  for (const file of plugins) {
    await run("codesign", ["--verify", "--strict", file]);
    const exports = execFileSync("nm", ["-gU", file], { encoding: "utf8" });
    assert.match(exports, /\b_music_generator_engine_main_v1\s*$/m, `Engine plug-in entry missing: ${file}`);
  }
  for (const file of helpers) {
    await run("codesign", ["--verify", "--strict", file]);
    const child = entitlements(file);
    assert(enabled(child,"com.apple.security.app-sandbox") && enabled(child,"com.apple.security.inherit"), "Engine helper must inherit the app sandbox");
    assert.equal((child.match(/<key>com\.apple\.security\./g) || []).length, 2, "Child must have only the two inheritance entitlements");
  }
  if (isAppleSilicon()) await verifyVst3Service(path.resolve(path.dirname(app), "../.."));
  const denied = await mkdtemp(path.join(homedir(),"Library/Application Support/MusicGenerator-SandboxProbe-"));
  try {
    const sentinel = path.join(denied,"unselected.txt"); await writeFile(sentinel,"Sandbox boundary fixture");
    console.log(await probeWithArchives(app, ["--sandbox-probe", sentinel]));
  } finally { await rm(denied,{recursive:true,force:true}); }
}
