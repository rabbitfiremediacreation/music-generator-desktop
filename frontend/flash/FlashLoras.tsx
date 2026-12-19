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
import "./loras.css";

/** Both the model manager and the song form use this local-only list. */
export function FlashLoras({ adapters, disabled = false }: { adapters: LoraAdapter[]; disabled?: boolean }) {
  const { t, language } = useI18n(), text = loraText(language), client = useQueryClient();
  const change = useMutation({
    mutationFn: (work: () => Promise<unknown>) => work(), networkMode: "always", onSettled: () => invalidateModels(client),
  });
  const add = (folder: boolean) => change.mutate(() => flashApi.importLora(folder ? text.choose_folder : text.choose_file, folder));
  const remove = (adapter: LoraAdapter) => change.mutate(async () => {
    const agreed = await confirm(`${text.remove(loraName(adapter))}\n\n${text.checksum} ${adapter.id.slice(0, 12)}`, {
      kind: "warning", title: t("model_remove"), okLabel: t("model_remove"), cancelLabel: t("cancel"),
    });
    if (agreed) await backend.removeLora(adapter.id);
  });
  const busy = disabled || change.isPending;
  const own = adapters.filter(adapter => adapter.base === FLASH_PROVIDER);
  return <div className="flash-loras" aria-busy={change.isPending}>
    <p className="small">{text.hint}</p>
    <div className="flash-lora-import">
      <button type="button" className="sek" disabled={busy} onClick={() => add(false)}>{text.choose_file}</button>
      <button type="button" className="sek" disabled={busy} onClick={() => add(true)}>{text.choose_folder}</button>
    </div>
    <p className="small flash-lora-rights">{text.rights}</p>
    {change.error && <p className="setup-error" role="alert">{modelErrorText(change.error, t)}</p>}
    <section aria-label={text.installed}>
      <h5>{text.installed}</h5>
      {!own.length && <p className="small">{text.empty}</p>}
      {own.map(adapter => <article key={adapter.id} aria-label={loraName(adapter)}>
        <div>
          <strong>{loraName(adapter)}</strong>
          <p className="small">{loraSize(adapter.bytes, language)} · {text.checksum} <code title={adapter.id}>{adapter.id.slice(0, 12)}</code></p>
          {!adapter.verified && <p className="setup-error" role="status">{text.damaged}</p>}
        </div>
        <button type="button" className="sek danger" disabled={busy} onClick={() => remove(adapter)}>{t("model_remove")}</button>
      </article>)}
    </section>
  </div>;
}
