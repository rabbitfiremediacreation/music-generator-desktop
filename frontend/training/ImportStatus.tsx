import { modelErrorText } from "../expert-mode";
import { pathErrorText } from "../path-dialogs";
import { useI18n } from "../react/i18n";
import type { ImportProgress } from "./useImports";

/** What is copied right now, and what could not be added. */
export function ImportStatus({ progress: { done, total, current, failures }, onCancel }: { progress: ImportProgress; onCancel: () => void }) {
  const { t } = useI18n();
  return <section className="training-import">
    {current && <div role="status">
      <span>{t("training_importing", done + 1, total, current)}</span>
      <progress max={total} value={done} aria-label={t("training_import")} />
      <button type="button" className="sek" onClick={onCancel}>{t("cancel")}</button>
    </div>}
    {failures.length > 0 && <div className="setup-error" role="alert">
      <p>{t("training_import_failed")}</p>
      <ul>{failures.map(({ name, error }, index) => <li key={index}>{name}: {pathErrorText(modelErrorText(error, t))}</li>)}</ul>
    </div>}
  </section>;
}
