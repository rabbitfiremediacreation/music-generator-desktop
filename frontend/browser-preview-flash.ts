import license from "../licenses/ACE-Music-V1-Flash-LICENSE.txt?raw";
import type { FlashStatus, FlashTerms } from "./flash/types";

const revision = "24af681c6be59f85cca8213a898de2e0b854ea04";

/** The browser preview shows the license but can neither accept it nor install anything. */
export const previewFlashTerms: FlashTerms = {
  license: "ACE Music v1 Flash Community License Agreement", text: license, sha256: "", policy_revision: "2026-12-08",
  model_revision: revision, source_url: `https://huggingface.co/ACE-Music/ACE-Music-V1-Flash/blob/${revision}/LICENSE`,
  accepted: false, record: null,
};
export const previewFlashStatus: FlashStatus = {
  installed: false, update_available: false, installing: false, running: false, unsupported_reason: null, components: [],
  runtime_bytes: 0, sessions_bytes: 0, free_bytes: null, folder: "flash",
};
