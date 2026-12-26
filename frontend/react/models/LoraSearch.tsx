import { useMutation } from "@tanstack/react-query";
import { useState } from "react";
import { backend } from "../../backend";
import type { LoraAdapter, LoraSearchResult, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { LoraDetails, LoraDownloadButton } from "./LoraDetails";
import { loraError, loraName } from "./lora-labels";

const examples: Record<string, string> = {
  "ace-step": "TTS-AGI/acestep-vocals-lora",
  yue2: "monsterovich/yue2-keygen-music-lora",
  audiocraft: "ogbanugot/musicgen-small-lora-afrobeats",
  diffrhythm2: "m-a-a-p/DiffRhythm2-MixGRPO-LoRA",
  "stable-audio-3": "itslenoid/stable-audio-3-small-music-lofi-jazz-lora",
  heartmula: "HeartMuLa",
  "minimax-music3": "cowWhySo/MiniMax-Music3-Turbo-MLX-LoRA",
};

const compatibilityText = {
  different_base: "lora_different_base",
  unknown: "lora_unknown_compatibility",
  unavailable: "lora_unavailable",
} as const;

export function LoraSearch({ selection, installed, disabled, installDisabled, onInstall, onRemove }: {
  selection: ModelSelection;
  installed: LoraAdapter[];
  disabled: boolean;
  installDisabled: boolean;
  onInstall: (adapter: LoraAdapter) => void;
  onRemove: (adapter: LoraAdapter) => void;
}) {
  const { t, language } = useI18n();
  const [query, setQuery] = useState("");
  // The current mutation observer owns the latest response. The parent keys this search by the full model selection.
  const search = useMutation({ mutationFn: (query: string) => backend.searchLoras(query, selection), networkMode: "always" });

  const matching = search.data?.filter(hit => hit.compatibility === "compatible") ?? [];
  const other = search.data?.filter(hit => hit.compatibility !== "compatible") ?? [];
  const offline = search.error?.message === "lora_search_offline";
  function card({ adapter, compatibility }: LoraSearchResult) {
    return <article key={adapter.id} className="model-download-card">
      <LoraDetails adapter={adapter} />
      {compatibility !== "compatible" && <p className="small">{t(compatibilityText[compatibility])}</p>}
      <LoraDownloadButton name={loraName(adapter)} installed={installed.some(item => item.id === adapter.id)} disabled={installDisabled || compatibility !== "compatible"} onDownload={() => onInstall(adapter)} />
    </article>;
  }
  function submit() {
    if (!disabled && query.trim()) search.mutate(query.trim());
  }

  return <><section className="lora-section" aria-label={t("lora_search")}>
    <label className="field"><span className="lbl">{t("lora_search")}</span>
      <input type="search" value={query} maxLength={150} placeholder={examples[selection.provider]}
        onChange={event => { setQuery(event.currentTarget.value); search.reset(); }} onKeyDown={event => {
          if (event.key === "Enter") { event.preventDefault(); submit(); }
        }} />
    </label>
    <div><button type="button" className="sek" disabled={disabled || !query.trim()} onClick={submit}>{t("search")}</button></div>
    {search.isPending && <p className="small" role="status">{t("hf_loading")}</p>}
    {search.error && <p className="setup-error" role="alert">{!offline && `${t("lora_search_failed")} `}{loraError(search.error, language)}</p>}
    {search.data && !matching.length && <p className="small" role="status">{t(other.length ? "lora_no_compatible_matches" : "lora_no_matches")}</p>}
    {matching.map(card)}
    {other.length > 0 && <details className="model-picker-disclosure">
      <summary>{t("lora_other_matches")}</summary>
      <div className="lora-section">{other.map(card)}</div>
    </details>}
  </section>
  {installed.length > 0 && <section className="lora-section" aria-label={t("lora_installed")}>
    <h5>{t("lora_installed")}</h5>
    {installed.map(adapter => <article className="model-download-card" key={adapter.id}>
      <LoraDetails adapter={adapter} />
      <p className="small">{t(adapter.verified ? "lora_local_verified" : "lora_local_damaged")}</p>
      <div className="model-download-actions">
        {!adapter.source.local && <button type="button" className="sek" disabled={disabled} onClick={() => {
          setQuery(adapter.source.repository);
          search.mutate(adapter.source.repository);
        }}>{t("lora_search_updates")}</button>}
        <button type="button" className="sek" disabled={installDisabled} onClick={() => onRemove(adapter)}>{t("model_remove")}</button>
      </div>
    </article>)}
  </section>}</>;
}
