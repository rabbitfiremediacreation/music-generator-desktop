import { execFileSync } from "node:child_process";
import { cp, readdir } from "node:fs/promises";
import path from "node:path";
import { files } from "./native-build.mjs";

/** Copy the redistributable Visual C++ runtime next to the programs that need it. */
export async function copyWindowsCrt(folder) {
  const vswhere = path.join(process.env["ProgramFiles(x86)"] || "C:/Program Files (x86)", "Microsoft Visual Studio/Installer/vswhere.exe");
  const installation = execFileSync(vswhere, ["-latest", "-property", "installationPath"], { encoding: "utf8" }).trim();
  const redistributables = path.join(installation, "VC/Redist/MSVC");
  const versions = (await readdir(redistributables)).filter(name => /^\d/.test(name)).sort((a, b) => b.localeCompare(a, undefined, { numeric: true }));
  for (const file of await files(path.join(redistributables, versions[0], "x64"))) {
    const name = path.basename(file);
    if (/^(vcruntime140(?:_1)?|msvcp140(?:_[12])?|concrt140)\.dll$/i.test(name)) await cp(file, path.join(folder, name));
  }
}
