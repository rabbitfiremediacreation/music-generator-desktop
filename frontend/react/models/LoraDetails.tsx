import type { LoraAdapter, LoraSource } from "../../types";
import { useI18n } from "../i18n";
import { loraBase, loraName, loraTarget } from "./lora-labels";
import { ProfileLink } from "./ProfileLink";

export function loraSourceUrl({ repository, revision, directory, weights }: LoraSource) {
  const path = [directory, weights].filter(Boolean).join("/").split("/").map(encodeURIComponent).join("/");
  return `https://huggingface.co/${repository}/${weights ? "blob" : "tree"}/${revision}${path ? `/${path}` : ""}`;
}

export function loraSize(bytes: number, language: string) {
  return `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(bytes / 1024 ** 2)} MiB`;
}

/** An adapter from the user's own files. It has no page to link to. */
function LocalLoraDetails({ adapter }: { adapter: LoraAdapter }) {
  const { t, language } = useI18n(), { trained, license } = adapter;
  return <>
    <strong>{loraName(adapter)}</strong>
    <p className="small">{[loraBase(adapter), loraTarget(adapter), loraSize(adapter.bytes, language), license].filter(Boolean).join(" · ")}</p>
    {trained && <p className="small">{t("training_origin_note", String(trained.step), trained.rank, trained.alpha)}</p>}
    {trained?.trigger && <p className="small">{t("training_trigger_note", trained.trigger)}</p>}
  </>;
}

export function LoraDetails({ adapter }: { adapter: LoraAdapter }) {
  const { t, language } = useI18n();
  if (adapter.source.local) return <LocalLoraDetails adapter={adapter} />;
  return <>
    <ProfileLink url={loraSourceUrl(adapter.source)}>{loraName(adapter)}</ProfileLink>
    <p className="small">{adapter.source.weights ? "Safetensors" : "PEFT"}{adapter.base && ` · ${loraTarget(adapter)}`} · {loraSize(adapter.bytes, language)} · {adapter.license ?? t("lora_license_unknown")}</p>
    <p className="small">{t("lora_adapter_revision")} <code title={adapter.source.revision}>{adapter.source.revision.slice(0, 12)}</code></p>
    <p className="small">{t("lora_base")} {adapter.base ?? "—"} · {adapter.base_revision ?? t("lora_training_revision_unknown")}</p>
  </>;
}

export function LoraDownloadButton({ name, installed, disabled, onDownload }: { name: string; installed: boolean; disabled: boolean; onDownload: () => void }) {
  const { t } = useI18n();
  const label = t(installed ? "browser_installed" : "lora_download");
  return <button type="button" className="sek" disabled={disabled || installed} aria-label={`${label} · ${name}`} onClick={onDownload}>{label}</button>;
}
