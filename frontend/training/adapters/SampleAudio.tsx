import { useQuery } from "@tanstack/react-query";
import { useState, type ComponentProps } from "react";
import { useI18n } from "../../react/i18n";
import { ErrorState } from "../../react/ui";
import { sampleAudioQuery } from "./api";

/** One piece, loaded in advance so that it can take over without a gap. */
export function SampleAudio({ id, label, hidden, bind }: { id: string; label: string; hidden: boolean; bind: ComponentProps<"audio"> }) {
  const { t } = useI18n(), audio = useQuery(sampleAudioQuery(id));
  const [failed, setFailed] = useState(false);
  return <div hidden={hidden}>
    {audio.data && <audio {...bind} controls preload="auto" src={audio.data} aria-label={label} onError={() => setFailed(true)} />}
    {audio.error && <ErrorState error={audio.error} retry={() => void audio.refetch()} />}
    {failed && <p className="setup-error" role="alert">{t("training_audio_missing")}</p>}
  </div>;
}
