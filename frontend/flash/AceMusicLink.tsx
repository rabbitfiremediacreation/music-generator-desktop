import { openUrl } from "@tauri-apps/plugin-opener";
import { useI18n } from "../react/i18n";
import { ACE_MUSIC_URL, flashText } from "./messages";
import "./flash.css";

/** Attribution required by Section 3 of the license. Text and address are fixed. */
export function AceMusicLink() {
  return <a className="ace-music-link" href={ACE_MUSIC_URL} rel="noopener noreferrer" target="_blank"
    onClick={event => { event.preventDefault(); void openUrl(ACE_MUSIC_URL).catch(() => {}); }}>ACE Music</a>;
}

/** Model name of a Flash song with the publisher linked, shown in the song row on the create and play screen. */
export function FlashModelName({ name }: { name: string }) {
  const [before, ...after] = name.split("ACE Music");
  return after.length ? <>{before}<AceMusicLink />{after.join("ACE Music")}</> : <><AceMusicLink /> · {name}</>;
}

export function AceMusicCredits() {
  const { language } = useI18n();
  const text = flashText(language);
  return <div className="settings-section">
    <h4>{text.credits}</h4>
    <p><AceMusicLink /></p>
    <p className="small">{text.credits_text}</p>
  </div>;
}
