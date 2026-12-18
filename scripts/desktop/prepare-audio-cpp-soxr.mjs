import assert from "node:assert/strict";
import { cp, stat } from "node:fs/promises";
import path from "node:path";
import { download, files, run, target } from "./common.mjs";

export const soxrVersion = "0.1.3";
const sourceFolder = `soxr-${soxrVersion}-Source`;
const sourceArchive = `${sourceFolder}.tar.xz`;
const sourceUrl = `https://downloads.sourceforge.net/project/soxr/${sourceArchive}`;
const sourceSha256 = "b111c15fdc8c029989330ff559184198c161100a59312f5dc19ddeb9b5a15889";

// The name under which the audio.cpp runtime looks for the library on each platform.
const builds = {
  macos: {
    library: "libsoxr.dylib",
    options: ["-DCMAKE_OSX_ARCHITECTURES=arm64", `-DCMAKE_OSX_DEPLOYMENT_TARGET=${target.minimumSystemVersion}`],
  },
  windows: { library: "soxr.dll", options: ["-G", "Visual Studio 17 2022", "-A", "x64"] },
  linux: { library: "libsoxr.so.0", options: [] },
};

/**
 * Build the pinned SOXR library and keep its license and source next to it.
 * CMake unpacks the archive because the tar.exe of Windows Server 2022 hangs on .tar.xz files.
 */
export async function prepareAudioCppSoxr(folder, cache, work) {
  const archive = path.join(cache, sourceArchive);
  await download(sourceUrl, archive, sourceSha256);
  if ((await stat(archive)).size !== 94384) throw new Error("Wrong size for pinned SOXR source archive");

  const { library, options } = builds[target.platform];
  const source = path.join(work, sourceFolder);
  const build = path.join(work, "soxr-build");
  await run("cmake", ["-E", "tar", "xf", archive], { cwd: work });
  await run("cmake", [
    "-S", source, "-B", build, "-DCMAKE_BUILD_TYPE=Release", "-DCMAKE_POLICY_VERSION_MINIMUM=3.5",
    ...options,
    "-DBUILD_SHARED_LIBS=ON", "-DBUILD_TESTS=OFF", "-DBUILD_EXAMPLES=OFF", "-DWITH_OPENMP=OFF",
    "-DWITH_CR32S=OFF", "-DWITH_CR64S=OFF", "-DWITH_LSR_BINDINGS=OFF",
  ]);
  await run("cmake", ["--build", build, "--config", "Release", "--target", "soxr", "--parallel", "4"]);
  const built = (await files(build)).find(file => path.basename(file) === library);
  assert(built, `The SOXR build did not produce ${library}`);
  const destination = path.join(folder, library);
  await cp(built, destination, { dereference: true });
  if (target.platform === "macos") {
    await run("install_name_tool", ["-id", library, destination]);
    await run("codesign", ["--force", "--sign", "-", destination]);
  }
  await cp(path.join(source, "COPYING.LGPL"), path.join(folder, "LICENSE.soxr"));
  await cp(archive, path.join(folder, sourceArchive));
}
