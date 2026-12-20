import assert from "node:assert/strict";
import { test } from "node:test";
import { assertStringTableAligned } from "./prepare-flash-mlx.mjs";

/** The part of `otool -l` around the symbol table, with the given lines in its load command. */
const loadCommands = (...symtab) => [
  "flash-mlx:",
  "Load command 5", "     cmd LC_SYMTAB", " cmdsize 24", ...symtab,
  "Load command 6", "     cmd LC_DYSYMTAB", " cmdsize 80", "  nlocalsym 0", "",
].join("\n");
const symbols = ["  symoff 20167144", "   nsyms 484"];

test("a string table at a multiple of 8 is accepted", () => {
  assertStringTableAligned("flash-mlx", loadCommands(...symbols, "  stroff 20178232", " strsize 12712"));
});

test("a misaligned string table is rejected with file, offset and consequence", () => {
  assert.throws(() => assertStringTableAligned("macos26/flash-mlx", loadCommands(...symbols, "  stroff 20178236", " strsize 12712")),
    /macos26\/flash-mlx: .*offset 20178236, .*multiple of 8; macOS would refuse to load/);
});

test("a missing symbol table or offset is rejected", () => {
  const withoutSymtab = "flash-mlx:\nLoad command 6\n     cmd LC_DYSYMTAB\n cmdsize 80\n";
  for (const output of ["", withoutSymtab, loadCommands(...symbols, " strsize 12712")]) {
    assert.throws(() => assertStringTableAligned("flash-mlx", output), /flash-mlx: otool reports no string table offset/);
  }
});
