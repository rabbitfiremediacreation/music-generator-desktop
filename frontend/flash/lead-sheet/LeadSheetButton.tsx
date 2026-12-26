import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { settingsQuery } from "../../react/data";
import { useI18n } from "../../react/i18n";
import { SongIcon } from "../../react/library/SongIcon";
import type { Song } from "../../types";
import { flashApi } from "../api";
import { LeadSheetDialog } from "./LeadSheetDialog";

/** Opens the notes of the vocal line. Shown with the Labs switch if the score of the song has one that the app can write down. */
export function LeadSheetButton({ song }: { song: Song }) {
  const { t } = useI18n(), [open, setOpen] = useState(false);
  const labs = useQuery(settingsQuery()).data?.labs_lead_sheet === true;
  const sheet = useQuery({
    queryKey: ["flash", "lead-sheet", song.id, song.file], queryFn: () => flashApi.leadSheet(song.id),
    enabled: labs, retry: false, staleTime: Infinity,
  }).data;
  if (!labs || !sheet) return null;
  return <>
    <button type="button" className="sek song-detail-toggle" aria-haspopup="dialog" onClick={() => setOpen(true)}>
      <SongIcon name="notes" />{t("lead_sheet")}
    </button>
    {open && <LeadSheetDialog song={song} sheet={sheet} onClose={() => setOpen(false)} />}
  </>;
}
