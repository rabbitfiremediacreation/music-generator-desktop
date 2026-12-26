import { useMemo, useState, type FormEvent } from "react";
import { useMutation, useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import { stemApi, stemError, type StemGenerationRequest, type StemMix } from "../../stems";
import { useI18n } from "../i18n";
import { ModelPickerBar } from "../models/ModelPickerBar";
import { ModelDownloadProgress } from "../models/ModelDownloadProgress";
import { Dialog } from "../ui";
import { settingsQuery } from "../data";
import { instrumentFamilies, layerModels, lyricsFamilies } from "./layer-models";
import { initialNewLyrics, NewLyricsFields } from "./NewLyricsFields";
import { StemGenerationStatus } from "./StemGenerationStatus";
import type { useStemGeneration } from "./useStemGeneration";

const instruments = ["drums", "bass", "guitar", "keyboard", "percussion", "strings", "synth", "brass", "woodwinds", "fx"];
const newLyricsTrack = "vocals";

export function GenerateStemTrack({ mix, generation, onClose, onManage, onOpenEngines }: {
  mix: StemMix; generation: ReturnType<typeof useStemGeneration>; onClose: () => void; onManage?: () => void; onOpenEngines?: () => void;
}) {
  const { t, language } = useI18n();
  const catalog = useQuery({
    queryKey: ["models", "catalog"], queryFn: backend.modelCatalog, networkMode: "always", retry: false,
  });
  const labs = useQuery(settingsQuery()).data?.labs_new_lyrics === true;
  const [choice, setChoice] = useState("");
  const [track, setTrack] = useState(instruments[0]);
  const [prompt, setPrompt] = useState("");
  const [lyrics, setLyrics] = useState(() => initialNewLyrics(mix.tracks, language));
  const [cancelling, setCancelling] = useState(false);
  const [error, setError] = useState<unknown>();
  const singing = labs && track === newLyricsTrack;
  const choices = useMemo(() => catalog.data ? layerModels(catalog.data, singing ? lyricsFamilies : instrumentFamilies) : undefined,
    [catalog.data, singing]);
  const options = choices?.options ?? [];
  const model = options.find(option => option.value === choice) ?? options[0];
  const offer = choices?.prepare;
  const prepare = useMutation({
    mutationKey: ["models", "stem-prepare"], mutationFn: stemApi.prepareTrackModel, networkMode: "always",
    onSettled: () => catalog.refetch(),
  });
  const active = generation.running;
  const running = !!active || prepare.isPending;
  const ready = !!model && (!singing || Boolean(lyrics.source && lyrics.text.trim()));
  const title = t("stem_layer_generate");
  const failure = error || generation.error || active?.cancelError;
  const download = offer && offer.download > 0
    ? ` (${new Intl.NumberFormat(language, { maximumFractionDigits: 2 }).format(offer.download / 1024 ** 3)} GiB)` : "";

  function generate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (running || generation.occupied || !model || !ready) return;
    setError(undefined);
    const request: StemGenerationRequest = {
      selection: model.selection, track, name: t(singing ? "stem_new_lyrics_track" : `stem_role_${track}`), prompt: prompt.trim(), mix,
      ...(singing ? { new_lyrics: lyrics } : {}),
    };
    void generation.start({
      replaces: request.new_lyrics?.source,
      run: (project, onProgress) => stemApi.generateTrack(project, request, onProgress),
    });
  }

  async function prepareModel() {
    if (running || !offer) return;
    setError(undefined);
    try { await prepare.mutateAsync(offer.selection); }
    catch (cause) { if (stemError(cause, t) !== "Operation cancelled") setError(cause); }
    finally { setCancelling(false); }
  }

  async function cancel() {
    if (active) { await generation.cancel(); return; }
    if (!running) { onClose(); return; }
    setCancelling(true);
    try {
      if (prepare.variables) await backend.cancelProfileTransfer("stem-model", prepare.variables);
    }
    catch (cause) { setError(cause); setCancelling(false); }
  }

  /** Settings replace this dialog, so they stay out of reach while a download runs. */
  function leaveFor(open?: () => void) {
    return running || !open ? undefined : () => { onClose(); open(); };
  }

  return <Dialog open title={title} onClose={onClose} className="stem-generate-dialog">
    <div className="col-title">{title}</div>
    <form className="stem-generate-form" onSubmit={generate}>
      {!active && <>
        <ModelPickerBar scope="stem" selection={model?.selection} options={options} loading={catalog.isPending} disabled={running}
          allowed={!!model} hintId={choices?.hint || model?.verified === false ? "stem-generation-model-hint" : undefined}
          onChange={setChoice} onManage={leaveFor(onManage)} onOpenEngines={leaveFor(onOpenEngines)} />
        {choices?.hint && <p id="stem-generation-model-hint" className="small">{t(choices.hint)}</p>}
        {model?.verified === false && <p id="stem-generation-model-hint" className="small">{t("stem_layer_model_verify_hint")}</p>}
        {offer && <div className="stem-row">
          <button type="button" className="sek" disabled={running} onClick={() => void prepareModel()}>
            {t("stem_layer_model_download")} · {offer.label}{download}
          </button>
        </div>}
        <ModelDownloadProgress busy={prepare.isPending} />
        {catalog.error && <p role="alert" className="err">{stemError(catalog.error, t)}
          {" "}<button type="button" className="sek mini" onClick={() => void catalog.refetch()}>{t("retry")}</button></p>}
        <label className="field">{t("stem_layer_instrument")}<select value={track} disabled={running} onChange={event => setTrack(event.target.value)}>
          {instruments.map(name => <option key={name} value={name}>{t(`stem_role_${name}`)}</option>)}
          {labs && <option value={newLyricsTrack}>{t("stem_new_lyrics")}</option>}
        </select></label>
        {singing && <NewLyricsFields value={lyrics} tracks={mix.tracks} disabled={running} onChange={setLyrics} />}
        <label className="field">{t(singing ? "stem_new_lyrics_voice" : "stem_layer_prompt")}<textarea value={prompt} maxLength={1000} rows={3} disabled={running}
          onChange={event => setPrompt(event.target.value)} placeholder={singing ? undefined : t("stem_layer_prompt_example")} /></label>
        {!singing && <p className="small">{t("stem_layer_context_hint")}</p>}
      </>}
      {active && <StemGenerationStatus job={active} />}
      {Boolean(failure) && <p className="err" role="alert">{stemError(failure, t)}</p>}
      <div className="stem-row">
        {!active && <button type="submit" className="aktion" disabled={running || generation.occupied || !ready}>{title}</button>}
        <button type="button" className="sek" disabled={cancelling || active?.cancelling || (!!active && !active.progress)} onClick={() => void cancel()}>{t("cancel")}</button>
        {running && <button type="button" className={active ? "aktion" : "sek"} onClick={onClose}>{t(active ? "stem_layer_background" : "queue_background")}</button>}
      </div>
    </form>
  </Dialog>;
}
