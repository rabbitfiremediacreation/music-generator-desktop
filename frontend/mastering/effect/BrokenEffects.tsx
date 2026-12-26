import { useI18n } from "../../react/i18n";
import type { BrokenBundle } from "./types";

const fileName = (bundle: string) => bundle.split("/").at(-1);

/** Plug-ins the search had to give up, with the reason and another chance for each. */
export function BrokenEffects({ bundles, disabled, onCheck }: { bundles: BrokenBundle[]; disabled: boolean; onCheck: (bundle: string) => void }) {
  const { t } = useI18n();
  if (!bundles.length) return null;
  return <details>
    <summary>{t("master_effect_broken")} ({bundles.length})</summary>
    <ul className="master-effect-broken">
      {bundles.map(({ bundle, problem }) => <li key={bundle}>
        <span title={bundle}>{fileName(bundle)}<br /><small>{t(`effect_${problem}`)}</small></span>
        <button type="button" className="sek" disabled={disabled} aria-label={`${t("master_effect_check")}: ${fileName(bundle)}`} onClick={() => onCheck(bundle)}>{t("master_effect_check")}</button>
      </li>)}
    </ul>
  </details>;
}
