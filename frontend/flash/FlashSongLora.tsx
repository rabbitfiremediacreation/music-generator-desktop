import { useI18n } from "../react/i18n";
import { loraName } from "../react/models/lora-labels";
import type { Song } from "../types";
import { loraText } from "./lora-messages";

/** Name the LoRA a song was written with, also after it was removed from this computer. */
export function FlashSongLora({ params: { lora, lora_adapter } }: { params: Song["params"] }) {
  const { language } = useI18n(), text = loraText(language);
  if (!lora || !lora_adapter) return null;
  const scale = lora.scale.toLocaleString(language, { maximumFractionDigits: 2 });
  return <p className="small">LoRA: {loraName(lora_adapter)} · {text.strength(scale)} · {text.checksum} <code title={lora.id}>{lora.id.slice(0, 12)}</code></p>;
}
