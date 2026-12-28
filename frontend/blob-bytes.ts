/** WebKit on macOS 27 refuses to read more than 100 MiB of a blob at once. */
const PART_BYTES = 64 * 1024 ** 2;

/** Read a file or blob of any size in parts. */
export async function readBlob(blob: Blob): Promise<ArrayBuffer> {
  const bytes = new Uint8Array(blob.size);
  for (let start = 0; start < blob.size; start += PART_BYTES) {
    bytes.set(new Uint8Array(await blob.slice(start, start + PART_BYTES).arrayBuffer()), start);
  }
  return bytes.buffer;
}
