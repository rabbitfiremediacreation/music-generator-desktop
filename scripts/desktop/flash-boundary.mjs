import assert from "node:assert/strict";
import { open, stat } from "node:fs/promises";
import path from "node:path";
import converted from "../../models/acemusic-cpp-models.json" with { type: "json" };
import catalog from "../../models/catalog.json" with { type: "json" };

/** Every file of ACE Music v1 Flash the app can download: the official ones and those converted for acemusic.cpp. */
export const flashModels = [...catalog.models, ...converted.models].filter(({ provider }) => provider === "ace-music-flash");

const program = /^acemusic(\.exe)?$/i;
const mail = /\.(eml|mbox|emlx)$/i;
const outlookHeader = Buffer.from("d0cf11e0a1b11ae1", "hex");

/** Outlook shares the ending `.msg` with text catalogs such as those of Tcl, so its header decides. */
async function isMail(file) {
  if (!/\.msg$/i.test(file)) return mail.test(file);
  const handle = await open(file);
  try {
    const { buffer } = await handle.read(Buffer.alloc(outlookHeader.length), 0, outlookHeader.length, 0);
    return buffer.equals(outlookHeader);
  } finally {
    await handle.close();
  }
}

/** SHA-256 digests of Flash weights, grouped by file size. */
export function flashWeights(models) {
  const weights = new Map();
  for (const { file, estimated_bytes, sha256 } of models) {
    if (!/\.(safetensors|gguf)$/.test(file)) continue;
    weights.set(estimated_bytes, [...(weights.get(estimated_bytes) ?? []), sha256]);
  }
  return weights;
}

/**
 * Users obtain ACE Music v1 Flash from its publisher after accepting the license.
 * Nothing we distribute may contain its weights, its ready-made program or correspondence about it.
 * The macOS engine package brings the publisher's Apache-2.0 code as our own signed build.
 */
export async function verifyFlashBoundary(files, models, hash) {
  const weights = flashWeights(models);
  assert(weights.size, "There are no Flash weights to compare with");
  for (const file of files) {
    const name = path.basename(file);
    assert(!program.test(name), `The Flash program must not be distributed: ${file}`);
    assert(!await isMail(file), `Correspondence must not be distributed: ${file}`);
    const info = await stat(file).catch(() => null);
    const digests = info?.isFile() && weights.get(info.size);
    assert(!digests || !digests.includes(await hash(file)), `Flash weights must not be distributed: ${file}`);
  }
}
