import license from "../licenses/ACE-Music-V1-Flash-LICENSE.txt?raw";
import { FLASH_PROVIDER } from "./flash/profile";
import type { FlashStatus, FlashTerms } from "./flash/types";
import { getLanguage } from "./i18n.js";
import type { LoraAdapter } from "./types";

const revision = "24af681c6be59f85cca8213a898de2e0b854ea04";

/** The browser preview shows the license but can neither accept it nor install anything. */
export const previewFlashTerms: FlashTerms = {
  license: "ACE Music v1 Flash Community License Agreement", text: license, sha256: "", policy_revision: "2026-12-08",
  model_revision: revision, source_url: `https://huggingface.co/ACE-Music/ACE-Music-V1-Flash/blob/${revision}/LICENSE`,
  accepted: false, record: null,
};
export const previewFlashStatus: FlashStatus = {
  installed: false, update_available: false, installing: false, running: false, unsupported_reason: null, components: [],
  runtime_bytes: 0, sessions_bytes: 0, free_bytes: null, folders: ["flash"],
};

/** These local adapters exist only in the browser's in-memory catalog. */
function demoLora(name: string, fingerprint: string, mib: number): LoraAdapter {
  const id = fingerprint.repeat(4);
  return {
    id, source: { repository: `Demo · ${name}`, revision: id, directory: "", local: true },
    base: FLASH_PROVIDER, base_revision: null, license: null, bytes: mib * 1024 ** 2, verified: true,
  };
}

export const previewVocalLora = demoLora("Velvet Pop", "8ca2fc21fb740bda", 24);
export const previewFlashLoras = [previewVocalLora, demoLora("Midnight Jazz", "ff314a1852be3f41", 48)];

/** Simulate the native file chooser without reading the user's files. */
export function previewFlashImport(folder: boolean) {
  const adapter = folder ? demoLora("Brass Section", "65e5b3e472da4812", 16) : demoLora("Electric Soul", "b709527f634cc410", 32);
  const name = adapter.source.repository;
  const prompt = getLanguage() === "de"
    ? `„${name}“ in der Browser-Vorschau hinzufügen? Es werden keine Dateien gelesen oder kopiert.`
    : `Add “${name}” to the browser preview? No files will be read or copied.`;
  return window.confirm(prompt) ? adapter : null;
}
