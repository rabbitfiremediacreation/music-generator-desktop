import { useI18n } from "../react/i18n";
import type { DownloadProgress } from "../types";
import type { InstallStep } from "./useEasyInstall";

/** The current step of an installation. The bar stays open while the size is unknown. */
export function EasyInstallProgress({ step, progress, cancelling, cancelLabel, onCancel }: {
  step: InstallStep; progress?: Pick<DownloadProgress, "phase" | "downloaded" | "total"> | null; cancelling: boolean; cancelLabel?: string; onCancel: () => void;
}) {
  const { t, language } = useI18n();
  const number = new Intl.NumberFormat(language, { maximumFractionDigits: 1 });
  const installing = progress?.phase === "installing";
  const measured = progress && !installing && progress.total > 0;
  const [size, unit] = (progress?.total ?? 0) < 1024 ** 3 ? [1024 ** 2, "MiB"] : [1024 ** 3, "GiB"];
  return <section className="easy-install" aria-label={t("picker_download")}>
    <p>{t(`easy_step_${step}`)}</p>
    <progress className="model-progress" aria-label={t("picker_download")} max={measured ? progress.total : undefined} value={measured ? progress.downloaded : undefined} />
    <p className="small" role="status">
      {t(installing ? step === "cuda" ? "cuda_installing" : "engine_installing" : progress?.phase === "downloading" ? "desktop_downloading" : "desktop_verifying")}
      {measured && ` ${number.format(progress.downloaded / size)} / ${number.format(progress.total / size)} ${unit}`}
    </p>
    <button type="button" className="sek" disabled={cancelling || installing} onClick={onCancel}>{cancelLabel ?? t("picker_cancel_download")}</button>
  </section>;
}
