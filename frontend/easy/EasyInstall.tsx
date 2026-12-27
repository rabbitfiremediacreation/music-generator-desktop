import { useQuery } from "@tanstack/react-query";
import { backend } from "../backend";
import { modelErrorText } from "../expert-mode";
import { FlashSetup } from "../flash/FlashSetup";
import { needsFlashRuntime, needsFlashSetup } from "../flash/profile";
import { formatBytes } from "../flash/format";
import { useFlashSetup } from "../flash/useFlashSetup";
import { profileUnavailableText } from "../model-unavailable";
import { useI18n } from "../react/i18n";
import type { ModelCatalog, ModelSelection } from "../types";
import { cudaSpace, useMissingCuda } from "./cuda-install";
import { EasyInstallProgress } from "./EasyInstallProgress";
import { spaceLow, type EasyModel } from "./models";
import { useEasyInstall } from "./useEasyInstall";

/** Everything a model still needs behind one button. Flash asks for its license first, CUDA is left out where space is short. */
export function EasyInstall({ model, catalog, disabled, licenseId, onReady }: {
  model: EasyModel; catalog: ModelCatalog; disabled: boolean; licenseId?: string; onReady?: (selection: ModelSelection) => void;
}) {
  const { t, language } = useI18n();
  const { install, cancel, step, progress } = useEasyInstall(onReady);
  const packages = useQuery({ queryKey: ["engines"], queryFn: backend.enginePackages });
  const { metadata } = model;
  const flashPending = needsFlashSetup(metadata);
  const withRuntime = flashPending && needsFlashRuntime(metadata);
  const flash = useFlashSetup({ enabled: flashPending, withRuntime, onReady: () => install.mutate(model) });
  const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** 3)} GiB`;
  const engineBytes = packages.data?.find(item => item.id === model.engine?.id)?.bytes ?? 0;
  const engineOnly = !!model.engine && metadata?.acquisition === "manual";
  const required = (engineOnly ? 0 : model.modelBytes) + engineBytes, low = spaceLow(required, catalog.free_bytes);
  const missingCuda = useMissingCuda(model, catalog.hardware);
  const cuda = missingCuda && !spaceLow(required + cudaSpace(missingCuda), catalog.free_bytes) ? missingCuda : undefined;
  const total = required + (cuda?.download_bytes ?? 0);
  const cancelled = install.error?.message === "Operation cancelled";
  if (metadata && !metadata.available && !model.engine && !flashPending) return <p className="setup-error" role="status">{profileUnavailableText(metadata, t, bytes)}</p>;
  if (install.isPending) return <EasyInstallProgress step={step} progress={progress} cancelling={cancel.isPending}
    cancelLabel={step === "cuda" ? t("easy_cuda_skip") : undefined} onCancel={() => cancel.mutate()} />;
  return <section className="easy-install" aria-label={t("picker_download")}>
    <p>{t(engineOnly ? "engine_before_import" : total > 0 ? "easy_download_hint" : "easy_verify_hint")}{flashPending && total > 0 && <> <b>{t("picker_download")}: {bytes(total)}</b></>}</p>
    {cuda && <p className="small">{t("easy_cuda_included")} {formatBytes(cuda.download_bytes, language)}</p>}
    {flashPending
      ? <FlashSetup flash={flash} modelBytes={model.modelBytes} modelSpaceLow={low} withRuntime={withRuntime} disabled={disabled} />
      : <button type="button" className="aktion big" aria-describedby={licenseId} disabled={disabled || low || packages.isPending} onClick={() => install.mutate({ ...model, cuda: !!cuda })}>
        {t(engineOnly ? "engine_install" : total > 0 ? "picker_download_use" : "picker_verify_use")}{total > 0 && ` · ${bytes(total)}`}
      </button>}
    {low && !flashPending && <p className="setup-error" role="status">{t("browser_space_low")}</p>}
    {install.error && <p className={cancelled ? "small" : "setup-error"} role={cancelled ? "status" : "alert"}>
      {cancelled ? t("engine_cancelled") : modelErrorText(install.error, t)}
    </p>}
  </section>;
}
