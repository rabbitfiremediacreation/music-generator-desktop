import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

const read = (file) => readFile(new URL(`../../${file}`, import.meta.url), "utf8");

test("the documented source version agrees with the desktop manifests and lockfiles", async () => {
  const [readme, npmManifest, npmLock, tauri, cargo, cargoLock] = await Promise.all([
    "README.md",
    "package.json",
    "package-lock.json",
    "src-tauri/tauri.conf.json",
    "src-tauri/Cargo.toml",
    "src-tauri/Cargo.lock",
  ].map(read));

  const sourceVersion = readme.match(/^\*\*Quellstand (\d+\.\d+\.\d+)\*\*/m)?.[1];
  assert.ok(sourceVersion, "README must identify the source version separately from the stable release");

  const lock = JSON.parse(npmLock);
  const versions = {
    "package.json": JSON.parse(npmManifest).version,
    "package-lock.json": lock.version,
    "package-lock.json root package": lock.packages[""].version,
    "tauri.conf.json": JSON.parse(tauri).version,
    "Cargo.toml": cargo.match(/^\[package\]\r?\nname = "music-generator"\r?\nversion = "([^"]+)"/m)?.[1],
    "Cargo.lock": cargoLock.match(/^\[\[package\]\]\r?\nname = "music-generator"\r?\nversion = "([^"]+)"/m)?.[1],
  };
  for (const [file, version] of Object.entries(versions)) {
    assert.equal(version, sourceVersion, file);
  }
});
