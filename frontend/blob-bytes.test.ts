import { expect, it, vi } from "vitest";
import { readBlob } from "./blob-bytes";

const LIMIT = 100 * 1024 ** 2;

it("reads a blob above the limit of WebKit completely and in order", async () => {
  const bytes = new Uint8Array(LIMIT + 1);
  bytes[0] = 1; bytes[64 * 1024 ** 2] = 2; bytes[LIMIT] = 3;
  const { arrayBuffer } = Blob.prototype;
  const read = vi.spyOn(Blob.prototype, "arrayBuffer").mockImplementation(function (this: Blob) {
    return this.size > LIMIT ? Promise.reject(new DOMException("The I/O read operation failed.", "NotReadableError")) : arrayBuffer.call(this);
  });
  try {
    const result = new Uint8Array(await readBlob(new Blob([bytes])));
    expect(result.length).toBe(bytes.length);
    expect([result[0], result[64 * 1024 ** 2], result[LIMIT]]).toEqual([1, 2, 3]);
  } finally { read.mockRestore(); }
});

it("reads an empty blob", async () => {
  expect((await readBlob(new Blob())).byteLength).toBe(0);
});
