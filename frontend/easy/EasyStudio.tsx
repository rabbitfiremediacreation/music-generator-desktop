import { useI18n } from "../react/i18n";
import { EasyForm } from "./EasyForm";
import { EasyModelPicker } from "./EasyModelPicker";
import { EasySongs } from "./EasySongs";
import type { useEasyModel } from "./useEasyModel";
import "./easy.css";

/** The reduced studio: one form, one list of songs. */
export function EasyStudio({ state, blocked }: { state: ReturnType<typeof useEasyModel>; blocked: boolean }) {
  const { t } = useI18n();
  const { model } = state;
  return <>
    <section className="card easy-create" aria-labelledby="easy-create-heading">
      <h2 id="easy-create-heading" className="col-title">{t("easy_new_song")}</h2>
      <EasyModelPicker state={state} disabled={blocked} />
      {model && <EasyForm selection={model.selection} ready={model.ready} blocked={blocked} />}
    </section>
    <EasySongs />
  </>;
}

export function focusEasyArea(area: "creator" | "library"): void {
  document.getElementById(area === "library" ? "easy-songs-heading" : "easy-prompt")?.focus();
}
