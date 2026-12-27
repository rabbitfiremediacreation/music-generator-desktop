import { useIsMutating } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { EasyCudaOffer } from "./EasyCudaOffer";
import { EasyInstall } from "./EasyInstall";
import { EasyLicense } from "./EasyLicense";
import type { useEasyModel } from "./useEasyModel";

const licenseId = "easy-license";

/** Model choice with its license, plus the one download that makes the model usable. */
export function EasyModelPicker({ state, disabled }: { state: ReturnType<typeof useEasyModel>; disabled: boolean }) {
  const { t } = useI18n();
  const changing = useIsMutating({ mutationKey: ["models"] }) > 0;
  const { catalog, models, best, model, choose } = state;
  if (catalog.error) return <ErrorState error={catalog.error} retry={() => void catalog.refetch()} />;
  if (!catalog.data) return <p className="small" role="status">{t("desktop_checking")}</p>;
  if (!model) return <p className="setup-error" role="status">{t("expert_no_recommendation")}</p>;
  return <div className="easy-model">
    <div className="field">
      <label className="lbl" htmlFor="easy-model">{t("easy_model")}</label>
      <select id="easy-model" value={model.value} disabled={disabled || changing} aria-describedby={licenseId} onChange={event => choose(event.target.value)}>
        {models.map(item => <option key={item.value} value={item.value}>
          {item.label}{item === best && ` · ${t("desktop_recommended")}`}
        </option>)}
      </select>
    </div>
    {!model.ready && <EasyInstall key={model.value} model={model} catalog={catalog.data} disabled={disabled} licenseId={licenseId} />}
    <EasyCudaOffer model={model} hardware={catalog.data.hardware} disabled={disabled} />
    <EasyLicense id={licenseId} profile={model.metadata} ready={model.ready} />
  </div>;
}
