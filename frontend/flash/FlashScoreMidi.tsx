import { useMutation } from "@tanstack/react-query";
import { exportScoreMidi } from "../exports";
import { useI18n } from "../react/i18n";
import type { Song } from "../types";
import { scoreProblem, scoreText } from "./score-messages";

/** Export the planned score and say that it is not a transcription. */
export function FlashScoreMidi({ song }: { song: Song }) {
  const { language } = useI18n(), text = scoreText(language);
  const save = useMutation({ mutationFn: () => exportScoreMidi(song) });
  return <div className="flash-score-midi">
    <button type="button" className="sek mini" disabled={save.isPending} onClick={() => save.mutate()}>{text.midi_export}</button>
    <p className="small">{text.midi_hint}</p>
    {save.error && <p className="setup-error" role="alert">{scoreProblem(save.error, language)}</p>}
  </div>;
}
