import { useMutation, useQueryClient } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { backend } from "../backend";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import { loraName } from "../react/models/lora-labels";
import { loraSize } from "../react/models/LoraDetails";
import { invalidateModels } from "../react/models/model-state";
import type { LoraAdapter } from "../types";
import { flashApi } from "./api";
import { loraText } from "./lora-messages";
import { FLASH_PROVIDER } from "./profile";

/** Add and remove own LoRAs. Nothing is searched for or downloaded. */
export function FlashLoras({ adapters, disabled }: { adapters: LoraAdapter[]; disabled: boolean }) {
  const { t, language } = useI18n(), text = loraText(language), client = useQueryClient();
  const change = useMutation({
    mutationFn: (work: () => Promise<unknown>) => work(), networkMode: "always", onSettled: () => invalidateModels(client),
  });
  const add = (folder: boolean) => change.mutate(() => flashApi.importLora(folder ? text.choose_folder : text.choose_file, folder));
  const remove = (adapter: LoraAdapter) => change.mutate(async () => {
    const agreed = await confirm(`${t("model_remove_confirm")}\n\n${loraName(adapter)}`, { kind: "warning", title: t("model_remove") });
    if (agreed) await backend.removeLora(adapter.id);
  });
  const busy = disabled || change.isPending;
  const own = adapters.filter(adapter => adapter.base === FLASH_PROVIDER);
  return <details className="model-picker-disclosure">
    <summary>LoRA</summary>
    <div className="lora-panel">
      <p className="small">{text.hint}</p>
      <p className="small">{text.rights}</p>
      <div className="model-download-actions">
        <button type="button" className="sek" disabled={busy} onClick={() => add(false)}>{text.choose_file}</button>
        <button type="button" className="sek" disabled={busy} onClick={() => add(true)}>{text.choose_folder}</button>
      </div>
      {change.error && <p className="setup-error" role="alert">{modelErrorText(change.error, t)}</p>}
      {own.length > 0 && <section className="lora-section" aria-label={text.installed}>
        <h5>{text.installed}</h5>
        {own.map(adapter => <article className="model-download-card" key={adapter.id} aria-label={loraName(adapter)}>
          <strong>{loraName(adapter)}</strong>
          <p className="small">{loraSize(adapter.bytes, language)} · {text.checksum} <code title={adapter.id}>{adapter.id.slice(0, 12)}</code></p>
          {!adapter.verified && <p className="setup-error" role="status">{text.damaged}</p>}
          <div className="model-download-actions">
            <button type="button" className="sek" disabled={busy} onClick={() => remove(adapter)}>{t("model_remove")}</button>
          </div>
        </article>)}
      </section>}
    </div>
  </details>;
}
