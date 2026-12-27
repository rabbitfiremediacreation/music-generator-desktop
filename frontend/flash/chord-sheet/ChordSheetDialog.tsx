import { useMutation } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { exportSheet } from "../../exports";
import { useI18n } from "../../react/i18n";
import { Dialog, ErrorState } from "../../react/ui";
import type { DraftGuard } from "../../react/useDraftGuard";
import { songLabel } from "../../song-result";
import type { Song } from "../../types";
import { PrintedPages } from "../PrintedPages";
import { sectionName, sectionText } from "../section-messages";
import { sheetHeader } from "../sheet-header";
import { scoreModel } from "../sheet-score";
import type { FlashChordSheet } from "../types";
import { chordSheet, type SheetLabels } from "./layout";
import { textRuns } from "./lines";
import { sheetPages } from "./pages";
import "./chord-sheet.css";

export interface OpenChordSheet { song: Song; sheet: FlashChordSheet }

/** Correct, print and save the sheet of a song. The app keeps no corrections, so it asks before they are lost. */
export function ChordSheetDialog({ song, sheet, draft, onClose }: OpenChordSheet & { draft: DraftGuard; onClose: () => void }) {
  const { t, language } = useI18n();
  const labels: SheetLabels = { header: sheetHeader(song, sheet, language, t), section: name => sectionName(name, sectionText(language)) };
  const [text, setText] = useState(() => chordSheet(sheet, song.lyrics === "[Instrumental]" ? "" : song.lyrics ?? "", labels));
  const [saved, setSaved] = useState(text);
  const pages = sheetPages(text), notice = t("chord_sheet_notice", scoreModel(song));
  const save = useMutation({ mutationFn: async () => {
    const lines = pages.map(page => ({ lines: page.split("\n").map(textRuns) }));
    if (await exportSheet("chord_sheet", song, { title: songLabel(song), notice: textRuns(notice), pages: lines })) setSaved(text);
  } });
  const print = useMutation({ mutationFn: async () => { await window.print(); } });
  const error = save.error ?? print.error;
  useEffect(() => {
    draft.setDirty(text !== saved);
    return () => draft.setDirty(false);
  }, [draft, text, saved]);
  const close = () => draft.leave(onClose);
  return <Dialog open title={t("chord_sheet")} onClose={close} className="chord-sheet-dialog">
    <h2>{t("chord_sheet")}</h2>
    <p className="small" id="chordSheetHint">{t("chord_sheet_hint")}</p>
    <textarea aria-label={t("chord_sheet")} aria-describedby="chordSheetHint" className="chord-sheet-text" wrap="off" spellCheck={false}
      value={text} onChange={event => setText(event.target.value)} />
    {error && <ErrorState error={error} />}
    <div className="submit">
      <button type="button" className="sek" onClick={close}>{t("desktop_close")}</button>
      <button type="button" className="sek" disabled={save.isPending} onClick={() => save.mutate()}>{t("chord_sheet_save")}</button>
      <button type="button" className="aktion" disabled={print.isPending} onClick={() => print.mutate()}>{t("chord_sheet_print")}</button>
    </div>
    {createPortal(<PrintedPages notice={notice} pages={pages.map(page => <pre>{page}</pre>)} />, document.body)}
  </Dialog>;
}
