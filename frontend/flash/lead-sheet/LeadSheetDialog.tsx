import { useMutation, useQuery } from "@tanstack/react-query";
import { createPortal } from "react-dom";
import { exportSheet } from "../../exports";
import { useI18n } from "../../react/i18n";
import { Dialog, ErrorState } from "../../react/ui";
import { songLabel } from "../../song-result";
import type { Song } from "../../types";
import { textRuns } from "../chord-sheet/lines";
import { PrintedPages } from "../PrintedPages";
import { sectionName, sectionText } from "../section-messages";
import { sheetHeader } from "../sheet-header";
import { scoreModel } from "../sheet-score";
import type { FlashLeadSheet } from "../types";
import { staffPages } from "./pages";
import { StaffImage } from "./StaffImage";
import { engrave, leadSheetAbc } from "./staves";
import "./lead-sheet.css";

/** Look at the notes of the vocal line, print them and save them as PDF. */
export function LeadSheetDialog({ song, sheet, onClose }: { song: Song; sheet: FlashLeadSheet; onClose: () => void }) {
  const { t, language } = useI18n();
  const abc = leadSheetAbc(sheet, name => sectionName(name, sectionText(language)));
  const engraved = useQuery({ queryKey: ["flash", "engraved", abc], queryFn: () => engrave(abc), retry: false, staleTime: Infinity });
  const header = [...sheetHeader(song, sheet, language, t), ""], notice = t("lead_sheet_notice", scoreModel(song));
  const pages = staffPages(engraved.data ?? [], header.length).map((staves, index) => ({ lines: index ? [] : header, staves }));
  const save = useMutation({ mutationFn: () => exportSheet("lead_sheet", song, {
    title: songLabel(song), notice: textRuns(notice), pages: pages.map(({ lines, staves }) => ({ lines: lines.map(textRuns), staves })),
  }) });
  const print = useMutation({ mutationFn: async () => { await window.print(); } });
  const error = engraved.error ?? save.error ?? print.error;
  return <Dialog open title={t("lead_sheet")} onClose={onClose} className="lead-sheet-dialog">
    <h2>{t("lead_sheet")}</h2>
    <p className="small">{t("lead_sheet_hint")}</p>
    <div className="lead-sheet-paper" role="img" aria-label={t("lead_sheet")} tabIndex={0}>
      <pre>{header.join("\n").trimEnd()}</pre>
      {engraved.data?.map((staff, index) => <StaffImage key={index} {...staff} />)}
    </div>
    {error && <ErrorState error={error} />}
    <div className="submit">
      <button type="button" className="sek" onClick={onClose}>{t("desktop_close")}</button>
      <button type="button" className="sek" disabled={!engraved.data || save.isPending} onClick={() => save.mutate()}>{t("chord_sheet_save")}</button>
      <button type="button" className="aktion" disabled={!engraved.data || print.isPending} onClick={() => print.mutate()}>{t("chord_sheet_print")}</button>
    </div>
    {engraved.data && createPortal(<PrintedPages notice={notice} pages={pages.map(({ lines, staves }) => <>
      {lines.length > 0 && <pre>{lines.join("\n") + "\n"}</pre>}
      {staves.map((staff, index) => <StaffImage key={index} {...staff} />)}
    </>)} />, document.body)}
  </Dialog>;
}
