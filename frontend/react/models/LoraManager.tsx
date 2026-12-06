import { useState } from "react";
import { useMutation, useQueryClient } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { backend } from "../../backend";
import type { LoraAdapter, ModelCatalog, ModelSelection } from "../../types";
import { useI18n } from "../i18n";
import { loraError, loraFamily, loraName, loraTarget } from "./lora-labels";
import { ModelDownloadProgress } from "./ModelDownloadProgress";
import { invalidateModels } from "./model-state";

const examples: Record<string, string> = {
  "ace-step": "TTS-AGI/acestep-vocals-lora",
  yue2: "monsterovich/yue2-keygen-music-lora",
  audiocraft: "ogbanugot/musicgen-small-lora-afrobeats",
  diffrhythm2: "m-a-a-p/DiffRhythm2-MixGRPO-LoRA",
  "stable-audio-3": "itslenoid/stable-audio-3-small-music-lofi-jazz-lora",
  heartmula: "HeartMuLa",
  "minimax-music3": "cowWhySo/MiniMax-Music3-Turbo-MLX-LoRA",
};

export function LoraManager({ catalog, selection, disabled }: { catalog: ModelCatalog; selection: ModelSelection; disabled: boolean }) {
  const { t, language } = useI18n();
  const de = language === "de";
  const client = useQueryClient();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<LoraAdapter[]>();
  const family = loraFamily(catalog, selection);
  const installed = (catalog.loras ?? []).filter(adapter => selection.provider === "ace-step"
    ? adapter.base?.startsWith("acestep-v15-") : family && adapter.base === family);
  const search = useMutation({ mutationFn: (query: string) => backend.searchLoras(query, selection), networkMode: "always", onSuccess: setResults });
  const install = useMutation({
    mutationKey: ["models", "lora-install"], networkMode: "always",
    mutationFn: (adapter: LoraAdapter) => backend.installLora(selection, adapter.source),
    onSettled: () => invalidateModels(client),
  });
  const remove = useMutation({
    mutationKey: ["models", "lora-remove"], networkMode: "always",
    mutationFn: async (adapter: LoraAdapter) => {
      if (await confirm(`${t("model_remove_confirm")}\n\n${loraName(adapter)}`, { kind: "warning", title: t("model_remove") })) {
        await backend.removeLora(adapter.id);
      }
    },
    onSettled: () => invalidateModels(client),
  });
  const cancel = useMutation({ mutationFn: (adapter: LoraAdapter) => backend.cancelTransfer("lora", adapter.id), networkMode: "always" });
  const failure = search.error || install.error || remove.error || cancel.error;
  const busy = disabled || search.isPending || install.isPending || remove.isPending;
  function find(value: string) {
    setQuery(value);
    setResults(undefined);
    install.reset(); remove.reset(); cancel.reset();
    search.mutate(value);
  }
  return <details className="model-picker-disclosure" onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>LoRA</summary>
    {(open || install.isPending) && <div className="model-download-card">
      <label className="field"><span className="lbl">{de ? "LoRAs auf Hugging Face suchen" : "Search Hugging Face for LoRAs"}</span>
        <input type="search" value={query} maxLength={150} placeholder={examples[selection.provider]}
          onChange={event => setQuery(event.currentTarget.value)} onKeyDown={event => {
            if (event.key === "Enter") { event.preventDefault(); if (!busy && query.trim()) find(query); }
          }} />
      </label>
      <button type="button" className="sek" disabled={busy || !query.trim()} onClick={() => find(query)}>{de ? "Suchen" : "Search"}</button>
      {search.isPending && <p className="small" role="status">{t("hf_loading")}</p>}
      {failure && <p className="setup-error" role="alert">{loraError(failure, language)}</p>}
      {results?.length === 0 && <p className="small">{de ? "Keine Adapter gefunden." : "No adapters found."}</p>}
      {results?.map(adapter => <article key={adapter.id} className="model-download-card">
        <LoraDetails adapter={adapter} />
        {adapter.base !== family && <p className="small">{adapter.base
          ? de ? "Passt zu einer anderen Basis." : "Matches a different base model."
          : de ? "Kompatibilität unbekannt." : "Compatibility unknown."}</p>}
        <button type="button" className="sek" disabled={busy || !adapter.base || adapter.base !== family || installed.some(item => item.id === adapter.id)}
          onClick={() => install.mutate(adapter)}>{installed.some(item => item.id === adapter.id)
            ? de ? "Installiert" : "Installed" : de ? "Herunterladen" : "Download"}</button>
      </article>)}
      <ModelDownloadProgress busy={install.isPending} source="lora-progress" />
      {install.isPending && <button type="button" className="sek" disabled={cancel.isPending} onClick={() => cancel.mutate(install.variables)}>{t("picker_cancel_download")}</button>}
      {installed.length > 0 && <h5>{de ? "Installierte LoRAs" : "Installed LoRAs"}</h5>}
      {installed.map(adapter => <article className="model-download-card" key={adapter.id}>
        <LoraDetails adapter={adapter} />
        {!adapter.verified && <p className="small">{de ? "Verifizierung fehlt." : "Verification required."}</p>}
        <div className="model-download-actions">
          <button type="button" className="sek" disabled={busy} onClick={() => find(adapter.source.repository)}>{de ? "Nach Updates suchen" : "Check for updates"}</button>
          <button type="button" className="sek" disabled={busy} onClick={() => remove.mutate(adapter)}>{t("model_remove")}</button>
        </div>
      </article>)}
    </div>}
  </details>;
}

function LoraDetails({ adapter }: { adapter: LoraAdapter }) {
  const { language } = useI18n();
  const de = language === "de";
  const { repository, revision } = adapter.source;
  const size = new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(adapter.bytes / 1024 ** 2);
  return <>
    <a href={`https://huggingface.co/${repository}/tree/${revision}`} target="_blank" rel="noreferrer">{loraName(adapter)}</a>
    <p className="small">{adapter.source.weights ? "Safetensors" : "PEFT"}{adapter.base && ` · ${loraTarget(adapter)}`} · {size} MiB · {adapter.license ?? (de ? "Lizenz unbekannt" : "License unknown")}</p>
    <p className="small">{de ? "Adapterrevision" : "Adapter revision"} <code>{revision.slice(0, 12)}</code></p>
    <p className="small">{de ? "Basis" : "Base model"} {adapter.base ?? "—"} · {adapter.base_revision ?? (de ? "Basisrevision nicht angegeben" : "Base revision unspecified")}</p>
  </>;
}
