import assert from "node:assert/strict";
import { stat } from "node:fs/promises";
import path from "node:path";

const program = /^acemusic(\.exe)?$/i;
const mail = /\.(eml|msg|mbox|emlx)$/i;

/** SHA-256 digests of the official Flash weights, grouped by file size. */
export function flashWeights(catalog) {
  const weights = new Map();
  for (const { provider, file, estimated_bytes, sha256 } of catalog.models) {
    if (provider !== "ace-music-flash" || !file.endsWith(".safetensors")) continue;
    weights.set(estimated_bytes, [...(weights.get(estimated_bytes) ?? []), sha256]);
  }
  return weights;
}

/**
 * Users obtain ACE Music v1 Flash from its publisher after accepting the license.
 * Nothing we distribute may contain its weights, its program or correspondence about it.
 */
export async function verifyFlashBoundary(files, catalog, hash) {
  const weights = flashWeights(catalog);
  assert(weights.size, "The catalog lists no Flash weights to compare with");
  for (const file of files) {
    const name = path.basename(file);
    assert(!program.test(name), `The Flash program must not be distributed: ${file}`);
    assert(!mail.test(name), `Correspondence must not be distributed: ${file}`);
    const info = await stat(file).catch(() => null);
    const digests = info?.isFile() && weights.get(info.size);
    assert(!digests || !digests.includes(await hash(file)), `Flash weights must not be distributed: ${file}`);
  }
}
