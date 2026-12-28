import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { trashQuery } from "../../data";
import { useI18n } from "../../i18n";
import { SongIcon } from "../SongIcon";
import { TrashDialog } from "./TrashDialog";
import "./trash.css";

/** Opens the trash and shows how many songs are in it. */
export function TrashButton() {
  const { t } = useI18n(), [open, setOpen] = useState(false);
  const count = useQuery(trashQuery()).data?.length ?? 0;
  return <>
    <button type="button" className="sek mini trash-button" aria-haspopup="dialog" title={t("trash_count", count)} onClick={() => setOpen(true)}>
      <SongIcon name="trash" />{t("trash_title")}{count > 0 && <b>{count}</b>}
    </button>
    {open && <TrashDialog onClose={() => setOpen(false)} />}
  </>;
}
