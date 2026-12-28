import { useEffect, useState } from "react";
import { hasStemEngine, stemApi, stemError } from "../../stems";
import type { StemEngine } from "../../types";
import { useI18n } from "../i18n";
import { ModelPickerDialog } from "../models/ModelPickerDialog";
import { StemInstalledModels } from "../stems/StemInstalledModels";
import { StemModelCatalog } from "../stems/StemModels";
import { mib, stemInstallLabel, StemRemovalConfirmation, StemRuntimeRequirement, StemTransferProgress } from "../stems/StemModelTasks";
import { useStemModelManager } from "../stems/useStemModelManager";
import { StemEngineField } from "../stems/SeparationFields";

export function StemModelsSettings({ active, engine, onEngineChange, onOpenEngines }: {
  active: boolean; engine?: StemEngine; onEngineChange: (value: StemEngine) => void; onOpenEngines: () => void;
}) {
  const { t } = useI18n();
  const manager = useStemModelManager(active);
  const { catalog, error, transfer, working, install, run } = manager;
  const [adding, setAdding] = useState(false);
  useEffect(() => { if (!active) setAdding(false); }, [active]);
  if (!active) return null;
  return <>
    <div className="settings-section">
      {catalog.data?.platform_supported && <>
        {catalog.data.native_available && (catalog.data.pytorch_available === false
          ? <p className="small">{t("stem_native_standard_only")}</p>
          : catalog.data.accelerator === "mps" && <StemEngineField accelerator="mps" label={t("stem_default_engine")} engine={engine ?? "pytorch"} change={onEngineChange} />)}
        {catalog.data.accelerator === "cpu" && catalog.data.native_available && !catalog.data.pytorch_available &&
          <p className="small">{t("stem_native_cpu_hint")}</p>}
        {catalog.data.native_available === false && <button type="button" className="sek" onClick={onOpenEngines}>
          {t("stem_native_engine_package")}
        </button>}
      </>}
      <StemInstalledModels manager={manager} onAdd={() => setAdding(true)} />
      {catalog.isPending && <p role="status" className="small">{t("desktop_checking")}</p>}
      {catalog.error && <div>
        <p role="alert" className="setup-error">{stemError(catalog.error, t)}</p>
        <button type="button" className="sek" onClick={() => void catalog.refetch()}>{t("settings_retry")}</button>
      </div>}
      {!adding && error && <p role="alert" className="setup-error">{error}</p>}
      {!adding && <StemRemovalConfirmation manager={manager} />}
      {!adding && <StemTransferProgress manager={manager} />}
      {!adding && catalog.data?.models.map(profile => {
        const pending = profile.pending;
        if (!pending || transfer === profile.id) return null;
        const total = pending.artifact.bytes + profile.configuration.bytes;
        return <div className="installed-models-progress" key={profile.id}>
          <strong>{profile.name}</strong>
          <p className="small">{mib(profile.downloaded)} / {mib(total)} · {t(profile.error || "stem_paused")}</p>
          <div className="stem-row">
            <button type="button" className="sek" disabled={working || !hasStemEngine(catalog.data, profile)}
              onClick={() => install(pending)}>{t(stemInstallLabel(profile))}</button>
            <button type="button" className="sek" disabled={working}
              onClick={() => void run(() => stemApi.discard(profile.id))}>{t("stem_discard")}</button>
          </div>
        </div>;
      })}
    </div>
    {catalog.data && (!catalog.data.platform_supported || !catalog.data.engine_ready) &&
      <div className="settings-section"><StemRuntimeRequirement catalog={catalog.data} onOpenEngines={onOpenEngines} /></div>}
    {adding && <ModelPickerDialog title={t("models_add")} onClose={() => setAdding(false)}>
      <StemModelCatalog manager={manager} onOpenEngines={() => { setAdding(false); onOpenEngines(); }} />
    </ModelPickerDialog>}
  </>;
}
