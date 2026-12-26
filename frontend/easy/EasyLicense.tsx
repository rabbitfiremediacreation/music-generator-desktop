import { useI18n } from "../react/i18n";
import { modelLicenses, ModelLicenseSummary } from "../react/models/ModelLicenseSummary";
import type { CatalogProfile } from "../types";

/** The full terms before a download. Afterwards the license names stay visible and the terms open on demand. */
export function EasyLicense({ id, profile, ready }: { id: string; profile?: CatalogProfile; ready: boolean }) {
  const { t } = useI18n();
  const terms = <ModelLicenseSummary id={id} profile={profile} />;
  if (!ready) return terms;
  return <details className="easy-license">
    <summary>{t("model_weight_license")}: <b>{modelLicenses(profile).map(source => source.license).join(" · ")}</b></summary>
    {terms}
  </details>;
}
