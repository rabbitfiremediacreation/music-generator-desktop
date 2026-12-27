import { useI18n } from "../i18n";
import { SongIcon } from "../library/SongIcon";

export function NewSongButton({ form, disabled }: { form: string; disabled?: boolean }) {
  const { t } = useI18n();
  const label = `${t("easy_new_song")}…`;
  return <button type="reset" form={form} disabled={disabled} className="rec new-song-button" aria-label={label} title={label}>
    <SongIcon name="newSong" />
  </button>;
}
