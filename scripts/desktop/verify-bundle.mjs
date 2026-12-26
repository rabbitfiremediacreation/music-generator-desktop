import { verifyTitle } from "./prepare-title.mjs";
import { verifyYue2Binary } from "./prepare-yue2.mjs";
import { verifyAudioCpp } from "./prepare-audio-cpp.mjs";
import { verifyPortableText2midi } from "./prepare-portable-text2midi.mjs";
import assert from "node:assert/strict";
import { once } from "node:events";
import { execFileSync, spawn } from "node:child_process";
import { createReadStream } from "node:fs";
import { chmod, mkdtemp, mkdir, readFile, readdir, readlink, realpath, rename, rm, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import path from "node:path";
import { pipeline } from "node:stream/promises";
import { architecture, audioCppDirectory, executableName, exists, files, hash, isAppleSilicon, platform, root, run, shipsNativeEngines, target } from "./common.mjs";
import { releaseTarget } from "./engine-packages.mjs";
import { engineManifestName } from "./release-assets.mjs";
import { verifyMacSandbox } from "./verify-macos-sandbox.mjs";
import { verifyLinuxRuntime } from "./linux-runtime.mjs";
import { verifyIterationContract } from "./engine-contract.mjs";
import { msiArguments } from "./windows-msi.mjs";
import { pathTestGguf } from "./windows-unicode.mjs";
import { diffrhythm2ArtifactSuffix, diffrhythm2Enabled, verifyDiffRhythm2 } from "./prepare-diffrhythm2.mjs";
import { appcastUrl, macUpdateRelease } from "./macos-updater.mjs";
import { appcastName } from "./release-assets.mjs";
import { verifyFlashMlx } from "./prepare-flash-mlx.mjs";
import { packagedLabsEngines, verifyLabsFolder } from "./labs-packages.mjs";
import { trainingFolder, verifyTraining } from "./prepare-training.mjs";
import { verifyFlashRuntime } from "./prepare-flash-runtime.mjs";
import { shipsFlash } from "./engine-recipes.mjs";
import { flashModels, verifyFlashBoundary } from "./flash-boundary.mjs";
import { verifyVst3Folder } from "./vst3-host.mjs";

function startupLocation(app) {
  return JSON.parse(execFileSync(app, ["--startup-location-probe"], { encoding: "utf8", timeout: 15000 }));
}

// Exercise the distributed files from a relocated directory.
const output = path.resolve(process.env.MUSIC_GENERATOR_RELEASE_DIR || path.join(root, "release"));
const diskImage = process.argv.includes("--dmg");
const installer = process.argv.includes("--msi");
const diffRhythm2 = diffrhythm2Enabled(process.env.MUSIC_GENERATOR_DIFFRHYTHM2, target);
const audioCraftBundle = process.argv.includes("--audiocraft");
const audioCraft = audioCraftBundle || process.env.MUSIC_GENERATOR_AUDIOCRAFT === "1";
assert(!installer || platform === "windows", "MSI verification requires Windows");
assert(!diskImage || platform === "macos", "DMG verification requires macOS");
assert(!audioCraft || (platform === "macos" && architecture === "arm64"), "AudioCraft bundle verification requires macOS arm64");
const packageKind = audioCraftBundle ? "-audiocraft" : "";
const linuxSuffix = diffRhythm2 ? diffrhythm2ArtifactSuffix : target.artifactSuffix;
const suffix = installer ? "-windows-x64.msi" : diskImage ? `-macos-${architecture}${packageKind}.dmg` : platform === "linux" ? `-${linuxSuffix}` : `-${platform}-${architecture}${packageKind}.zip`;
const { version } = JSON.parse(await readFile(path.join(root, "package.json"), "utf8"));
const filename = `Music-Generator-${version}${suffix}`;
const artifact = path.join(output, filename);
assert(await exists(artifact), `Platform bundle is missing: ${filename}`);
assert.equal(await hash(artifact), (await readFile(`${artifact}.sha256`, "utf8")).split(/\s/)[0]);
const packageManifest = path.join(output, engineManifestName(releaseTarget));
assert.equal(await hash(packageManifest), (await readFile(`${packageManifest}.sha256`, "utf8")).split(/\s/)[0]);
const { packages } = JSON.parse(await readFile(packageManifest, "utf8"));
const archives = packages.map(({ file }) => path.join(output, file));
for (const [index, { sha256 }] of packages.entries()) {
  assert.equal(await hash(archives[index]), sha256, "Archive differs from the engine manifest");
}
async function probeWithArchives(app, args) {
  const child = spawn(app, args, { stdio: ["pipe", "pipe", "inherit"] });
  const closed = once(child, "close");
  const output = [];
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", data => { output.push(data); });
  async function* input() {
    for (const archive of archives) yield* createReadStream(archive);
  }
  const [[code]] = await Promise.all([closed, pipeline(input(), child.stdin)]);
  assert.equal(code, 0, output.join(""));
  return output.join("");
}
const work = await mkdtemp(path.join(tmpdir(), platform === "windows" ? "Music Generator M\u00fcller \u6771\u4eac \ud83c\udfb5 " : "Music Generator portable test "));
const mount = path.join(work, "mounted");
let mounted = false;
let installed = false;
const installDir = path.join(work, "installed app");
const installerLogs = path.join(root, "test-results/windows-msi");
if (installer) await mkdir(installerLogs, { recursive: true });
async function msiexec(operation, logName, directory) {
  const log = path.join(installerLogs, logName);
  console.log(`Windows Installer ${operation}: ${artifact}; log: ${log}`);
  try {
    await run("msiexec.exe", msiArguments(operation, artifact, log, directory), {
      windowsVerbatimArguments: true, timeout: 10 * 60 * 1000,
    });
    console.log(`Windows Installer ${operation} completed.`);
  } catch (error) {
    if (await exists(log)) {
      const bytes = await readFile(log);
      const text = bytes[0] === 0xff && bytes[1] === 0xfe ? bytes.toString("utf16le") : bytes.toString("utf8");
      console.error(text.slice(-24000));
    }
    throw error;
  }
}
try {
  if (installer) {
    await msiexec("/i", "install.log", installDir);
    installed = true;
  } else if (diskImage) {
    await run("hdiutil", ["verify", artifact]);
    await mkdir(mount);
    await run("hdiutil", ["attach", "-readonly", "-nobrowse", "-mountpoint", mount, artifact]);
    mounted = true;
    assert.equal(await readlink(path.join(mount, "Applications")), "/Applications");
    const mountedApp = path.join(mount, "Music Generator.app/Contents/MacOS/music-generator");
    assert.equal(startupLocation(mountedApp).installation_required, true, "App must require installation while running from the read-only DMG");
    await run("ditto", [path.join(mount, "Music Generator.app"), path.join(work, "Music Generator.app")]);
    await run("hdiutil", ["detach", mount]); mounted = false;
  } else if (platform === "linux") {
    await chmod(artifact, 0o755);
    await run(artifact, ["--appimage-extract"], { cwd: work });
  } else if (platform === "windows") {
    // Windows tar uses ANSI argv. Extract in an ASCII staging folder, then
    // relocate through Node's Unicode filesystem APIs before testing the bundle.
    const staging = await mkdtemp(path.join(tmpdir(), "music-zip-"));
    try {
      await run("tar.exe", ["-xf", artifact, "-C", staging]);
      for (const entry of await readdir(staging)) await rename(path.join(staging, entry), path.join(work, entry));
    } finally { await rm(staging, { recursive: true, force: true }); }
  } else {
    await run("ditto", ["-x", "-k", artifact, work]);
  }
  const extracted = await files(installer ? installDir : work);
  const record = extracted.find(file => path.basename(file) === "TITLE_RUNTIME.json");
  assert(record, "Bundled title runtime manifest is missing");
  const utilities = path.dirname(path.dirname(record));
  assert(!extracted.some(file => /^(libace-server-plugin\.dylib|(ace-server|yue-synth|mimetic-synth|audiocpp_cli|audiocraft-synth|diffrhythm2-synth|mrt2-record|flash-mlx|flash-service|flash-python|text2midi-runner|stem-runner)(?:\.exe)?)$/.test(path.basename(file))), "An optional engine is still in the application bundle");
  const app = extracted.find(file => path.basename(file) === (platform === "windows" ? (installer ? "music-generator.exe" : "Music Generator.exe") : "music-generator"));
  assert(app, "Application executable is missing");
  if (!installer && platform !== "macos" && process.env.MUSIC_GENERATOR_VERIFY_MEGA53 === "1") {
    const result = execFileSync(app, ["--stem-separation-probe"], {
      cwd: path.dirname(app), encoding: "utf8", timeout: 20 * 60 * 1000,
    }).trim().split(/\r?\n/).at(-1);
    const probe = JSON.parse(result);
    assert.equal(probe.model, "mvsep-mega-53");
    assert.equal(probe.backend, "cpu");
    assert.deepEqual(probe.outputs, ["vocal", "lead-vocal", "saxophone", "residual"]);
    console.log(`Verified Mega 53 ${probe.revision} CPU inference from the relocated ${platform} app`);
  }
  const labsEngines = packagedLabsEngines(process.env.MUSIC_GENERATOR_UPDATE_BUILD);
  const labsPrograms = extracted.filter(file => /^(one-ace-flash|am-synth)(\.exe)?$/.test(path.basename(file)));
  assert.equal(labsPrograms.length, labsEngines.length, "Unexpected Labs engine availability");
  if (labsEngines.length) await verifyLabsFolder(path.join(path.dirname(utilities), "labs"), labsEngines);
  let engines;
  if (platform === "macos") {
    engines = {};
    for (const [index, { id }] of packages.entries()) {
      const destination = path.join(work, "archives", id);
      await mkdir(destination, { recursive: true });
      await run("unzip", ["-q", archives[index], "-d", destination]);
      engines[id] = path.join(destination, "engine");
    }
  } else {
    const destination = path.join(work, "installed engines");
    const result = await probeWithArchives(app, ["--engine-package-probe", destination]);
    engines = JSON.parse(result.trim().split(/\r?\n/).at(-1));
  }
  const distributed = [...extracted, ...(await Promise.all(Object.values(engines).map(files))).flat()];
  await verifyFlashBoundary(distributed, flashModels, hash);
  const engine = engines["ace-step"];
  assert(engine, "ACE-Step engine package is missing");
  assert.equal(Boolean(engines.diffrhythm2), diffRhythm2, "Unexpected DiffRhythm 2 runtime availability");
  if (diffRhythm2) {
    const directory = engines.diffrhythm2;
    const inventory = Object.fromEntries((await files(directory)).map(file => [path.relative(directory, file).split(path.sep).join("/"), true]));
    await verifyDiffRhythm2(directory, { files: inventory }, true);
  }
  assert.equal(Boolean(engines.audiocraft), audioCraft, "Unexpected AudioCraft runtime availability");
  assert.equal(Boolean(engines.magenta), process.env.MUSIC_GENERATOR_MAGENTA === "1", "Unexpected Magenta runtime availability");
  if (audioCraft) {
    const catalog = JSON.parse(await readFile(path.join(root, "models/catalog.json"), "utf8"));
    const profiles = catalog.profiles.filter(profile => profile.selection.provider === "audiocraft");
    const runtime = JSON.parse(await readFile(path.join(engines.audiocraft, "audiocraft/audiocraft-runtime.json"), "utf8"));
    assert(profiles.length && profiles.every(profile => profile.runtime.revision === runtime.revision), "Packaged AudioCraft revision differs from the model catalog");
    const adapterModule = path.join(engines.audiocraft, "audiocraft/python/lib/python3.11/site-packages/musicgen_lora.py");
    assert.equal(runtime.musicgen_peft_lora, true, "Packaged AudioCraft lacks MusicGen LoRA support");
    assert.equal(await hash(adapterModule), runtime.musicgen_lora_sha256, "Packaged MusicGen LoRA module differs from the runtime manifest");
  }
  for (const [id, verify] of [["flash-mlx", verifyFlashMlx], ["flash-runtime", verifyFlashRuntime]]) {
    assert.equal(Boolean(engines[id]), shipsFlash(), `Unexpected ${id} availability`);
    if (engines[id]) await verify(engines[id]);
  }
  if (engines["flash-runtime"]) {
    const { executable, additional_executables } = packages.find(({ id }) => id === "flash-runtime");
    assert.deepEqual([executable, ...additional_executables ?? []], ["engine/flash-runtime/flash-service", "engine/flash-runtime/flash-python"]);
  }
  if (shipsNativeEngines()) await verifyYue2Binary(engines.yue2);
  if (platform !== "macos") {
    await verifyAudioCpp(path.join(engines["audio-cpp"], audioCppDirectory, executableName("audiocpp_cli")));
    verifyPortableText2midi(path.join(engines.text2midi, "text2midi"));
  }
  await verifyTitle(path.join(utilities,"title"),false);
  if (isAppleSilicon()) await verifyTraining(utilities);
  if (platform !== "macos") {
    for (const name of ["music-title", "music-vision"]) {
      const executable = path.join(utilities, "title", platform === "windows" ? name + ".exe" : name);
      const text = execFileSync(executable, ["--self-test"], { encoding: "utf8", timeout: 30000 });
      assert(text.includes(`${name}=ready`), `${name} did not start`);
    }
  }
  if(platform==="linux")await verifyLinuxRuntime(engine,target.backend,path.join(work,"squashfs-root"));
  if (platform !== "macos") {
    await verifyIterationContract(path.join(engine, platform === "windows" ? "ace-server.exe" : "ace-server"), app);
    const probe = JSON.parse(execFileSync(app, ["--synthesis-backend-probe", engine, "--cpu"], { cwd: engine, encoding: "utf8", timeout: 15000 }).trim().split(/\r?\n/).at(-1));
    assert.equal(probe, "cpu", "Relocated model-free backend probe must initialize the CPU runtime");
  }
  if (platform === "macos") await run("codesign", ["--verify", "--deep", "--strict", path.dirname(path.dirname(path.dirname(app)))]);
  if (platform === "windows") {
    assert(await exists(path.join(path.dirname(app), "music-generator-mcp.exe")), "MCP stdio bridge is missing");
    assert(await exists(path.join(path.dirname(app), "WebView2/msedgewebview2.exe")), "Fixed WebView2 is missing");
    await verifyVst3Folder(path.join(path.dirname(app), "vst3-host"));
    for (const dll of ["vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll"]) {
      assert(await exists(path.join(engine, dll)), `Engine runtime ${dll} is missing`);
    }
  }
  if (platform === "macos") {
    assert.equal(startupLocation(app).installation_required, false, "Copied app must start after ejecting the DMG");
    if (shipsNativeEngines()) await run("codesign", ["--verify", "--strict", path.join(engines["audio-cpp"], audioCppDirectory, "libsoxr.dylib")]);
    const bundledPython = audioCraft ? path.join(engines.audiocraft, "audiocraft", "python") + path.sep : null;
    const packagedFiles = [...extracted, ...(await Promise.all(Object.values(engines).map(files))).flat()];
    const newerMlxFolders = [path.join(utilities, trainingFolder, "macos26"),
      engines["flash-mlx"] && path.join(engines["flash-mlx"], "flash-mlx/macos26"),
      engines["flash-runtime"] && path.join(engines["flash-runtime"], "flash-runtime/python/macos26")].filter(Boolean);
    for (const file of packagedFiles) {
      const bytes = await readFile(file);
      if (bytes.length < 4 || ![0xfeedfacf,0xcffaedfe,0xcafebabe].includes(bytes.readUInt32BE(0))) continue;
      const archs = execFileSync("lipo", ["-archs", file], { encoding: "utf8" }).trim().split(/\s+/);
      const sparkle = file.includes("/Contents/Frameworks/Sparkle.framework/");
      assert(archs.includes("arm64") && (sparkle || (bundledPython && file.startsWith(bundledPython)) || archs.length === 1), `Wrong Mach-O architecture: ${file}`);
      const headers = execFileSync("otool", ["-arch", "arm64", "-l", file], { encoding: "utf8" });
      const versions = [...headers.matchAll(/cmd LC_BUILD_VERSION[\s\S]*?\n\s+minos ([\d.]+)|cmd LC_VERSION_MIN_MACOSX[\s\S]*?\n\s+version ([\d.]+)/g)];
      assert(versions.length, `No macOS deployment target in ${file}`);
      for (const version of versions) {
        const actual = (version[1] || version[2]).split(".").map(Number); while (actual.length < 3) actual.push(0);
        const coverHelper = ["sd-cli", "libstable-diffusion.dylib"].some(name => file === path.resolve(utilities, "../cover-art", name));
        const newerMlx = newerMlxFolders.some(folder => file.startsWith(folder + path.sep));
        const limit = (newerMlx ? "26.2" : coverHelper ? "26.0" : target.minimumSystemVersion).split(".").map(Number); limit.push(0);
        assert(actual[0] < limit[0] || (actual[0] === limit[0] && (actual[1] < limit[1] || (actual[1] === limit[1] && actual[2] <= limit[2]))), `Higher deployment target in ${file}: ${version[1] || version[2]}`);
      }
    }
    const bundle = path.dirname(path.dirname(path.dirname(app)));
    const minimum = execFileSync("/usr/libexec/PlistBuddy", ["-c", "Print :LSMinimumSystemVersion", path.join(bundle, "Contents/Info.plist")], { encoding: "utf8" }).trim();
    assert.equal(minimum, target.minimumSystemVersion);
    const identifier = execFileSync("/usr/libexec/PlistBuddy", ["-c", "Print :CFBundleIdentifier", path.join(bundle, "Contents/Info.plist")], { encoding: "utf8" }).trim();
    assert.equal(identifier, "de.alphatester.music-generator", "Unexpected package identifier");
    const requiresNotarization = process.env.MUSIC_GENERATOR_REQUIRE_NOTARIZATION === "true";
    if (requiresNotarization) {
      await run("xcrun", ["stapler", "validate", bundle]);
      if (diskImage) await run("xcrun", ["stapler", "validate", artifact]);
    }
    const macTarget = `macos-${architecture}`;
    const hasAppcast = await exists(path.join(output, appcastName(macTarget)));
    if (!audioCraftBundle && (requiresNotarization || hasAppcast)) {
      const update = macUpdateRelease(process.env, version);
      assert(update && hasAppcast, "Missing Sparkle appcast");
      const plist = key => execFileSync("/usr/libexec/PlistBuddy", ["-c", `Print :${key}`, path.join(bundle, "Contents/Info.plist")], { encoding: "utf8" }).trim();
      assert(await exists(path.join(bundle, "Contents/Frameworks/Sparkle.framework")), "Missing Sparkle framework");
      assert.equal(plist("SUFeedURL"), appcastUrl(update.stream, macTarget));
      assert.equal(plist("CFBundleVersion"), update.bundleVersion);
      assert.equal(plist("CFBundleShortVersionString"), version);
      assert.equal(plist("SUVerifyUpdateBeforeExtraction"), "true");
      assert.equal(plist("SURequireSignedFeed"), "true");
    }
    await verifyMacSandbox(app, engines, utilities, probeWithArchives);
  } else {
  const listener = createServer();
  listener.listen(0, "127.0.0.1"); await once(listener, "listening");
  const port = listener.address().port;
  await new Promise(resolve => listener.close(resolve));
  const models = path.join(work, "metadata fixture"); await mkdir(models);
  // A tiny GGUF permits registry/HTTP startup only; this does not test inference.
  await writeFile(path.join(models, "smoke-\u00e4-\u6771\u4eac-\ud83c\udfb5.gguf"), pathTestGguf());
  const child = spawn(app, ["--engine-supervisor", path.join(engine, platform === "windows" ? "ace-server.exe" : "ace-server"), "--host", "127.0.0.1", "--port", String(port), "--models", models], {
    cwd: engine, stdio: ["pipe", "pipe", "pipe"],
    env: { ...process.env, GGML_BACKEND: "CPU" },
  });
  let log = "";
  child.stdout.on("data", chunk => { log += chunk; });
  child.stderr.on("data", chunk => { log += chunk; });
  const exited = once(child, "exit");
  try {
    let healthy = false;
    for (let attempt = 0; attempt < 120 && child.exitCode === null; attempt++) {
      try {
        const response = await fetch(`http://127.0.0.1:${port}/health`, { signal: AbortSignal.timeout(1000) });
        if (response.ok) { console.log("Bundled engine health:", await response.text()); healthy = true; break; }
      } catch { /* Wait for the bundled server to open its port. */ }
      await new Promise(resolve => setTimeout(resolve, 250));
    }
    assert(healthy, `Relocated bundle failed to start its engine:\n${log}`);
    child.stdin.end();
    const stopped = await Promise.race([exited, new Promise((_, reject) => setTimeout(() => reject(new Error("Bundled supervisor did not stop")), 10000).unref())]);
    assert.equal(stopped[0], 0, log);
    console.log("Bundle checksum, relocated resources, CPU engine startup and supervisor shutdown passed.");
  } finally {
    child.stdin.end();
    if (child.exitCode === null) child.kill();
  }
  const wav = Buffer.alloc(44 + 44100 * 2 * 2);
  wav.write("RIFF"); wav.writeUInt32LE(wav.length - 8, 4); wav.write("WAVEfmt ", 8); wav.writeUInt32LE(16, 16);
  wav.writeUInt16LE(1, 20); wav.writeUInt16LE(1, 22); wav.writeUInt32LE(44100, 24); wav.writeUInt32LE(88200, 28);
  wav.writeUInt16LE(2, 32); wav.writeUInt16LE(16, 34); wav.write("data", 36); wav.writeUInt32LE(wav.length - 44, 40);
  const original = path.join(work, "song-\u00e4-\u6771\u4eac-\ud83c\udfb5.wav"), encoded = path.join(work, "export-\u00f6-\u97f3\u697d-\ud83c\udfb5.mp3");
  await writeFile(original, wav);
  await run(path.join(utilities, platform === "windows" ? "mp3-codec.exe" : "mp3-codec"), ["-i", original, "-o", encoded, "-b", "192"], { cwd: utilities });
  const mp3 = await readFile(encoded);
  assert(mp3.length >= 1000 && (mp3.subarray(0, 3).toString() === "ID3" || (mp3[0] === 255 && (mp3[1] & 224) === 224)), "Invalid encoded MP3");
  assert.deepEqual(await readFile(original), wav, "MP3 export changed the original WAV");
  console.log("Bundled MP3 conversion at 192 kbit/s passed; original WAV preserved.");
  // Opens the app with the profile of the current user, so it stays off personal computers.
  if (installer && process.env.CI) {
    await run("powershell.exe", ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", path.join(root, "scripts/desktop/test-redirection-guard.ps1"), "-Executable", await realpath(app)], { timeout: 5 * 60 * 1000 });
  }
  }
} finally {
  try {
    if (installed) {
      await msiexec("/x", "uninstall.log");
      assert(!await exists(path.join(installDir, "music-generator.exe")), "MSI uninstall left the application behind");
      assert(!await exists(path.join(installDir, "engine/mp3-codec.exe")), "MSI uninstall left shared helpers behind");
      assert(!await exists(path.join(installDir, "WebView2/msedgewebview2.exe")), "MSI uninstall left WebView2 behind");
      assert(!await exists(path.join(installDir, "vst3-host/vst3-host.exe")), "MSI uninstall left the VST 3 host behind");
    }
    if (mounted) await run("hdiutil", ["detach", mount]);
  } finally {
    await rm(work, { recursive: true, force: true });
  }
}
