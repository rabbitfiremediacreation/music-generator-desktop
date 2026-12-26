import { profileKey } from "../creator-models";
import { useI18n } from "../react/i18n";
import type { ModelCatalog, ModelSelection } from "../types";

/** One step from a song to a sound effect: choose the installed model, or open its page while it is missing. */
export function SoundEffectsEntry({ catalog, ready, chosen, disabled, onChoose, onInstall }: {
  catalog: ModelCatalog; ready: readonly { value: string }[]; chosen?: ModelSelection; disabled: boolean;
  onChoose: (value: string) => void; onInstall: (selection: ModelSelection) => void;
}) {
  const { t } = useI18n();
  const selections = (catalog.profiles ?? []).filter(profile => profile.capabilities.sound_effects).map(profile => profile.selection);
  const keys = selections.map(profileKey);
  if (!keys.length || (chosen && keys.includes(profileKey(chosen)))) return null;
  const installed = ready.find(option => keys.includes(option.value));
  return <div className="field">
    <button type="button" className="sek" disabled={disabled} aria-describedby={installed ? undefined : "soundEffectMissing"}
      onClick={() => installed ? onChoose(installed.value) : onInstall(selections[0])}>{t("sound_effect_create")}</button>
    {!installed && <span id="soundEffectMissing" className="small">{t("sound_effect_missing")}</span>}
  </div>;
}
