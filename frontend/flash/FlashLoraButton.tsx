import { useState } from "react";
import { createPortal } from "react-dom";
import type { UseQueryResult } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import { Dialog, ErrorState, LoadingState } from "../react/ui";
import type { ModelCatalog } from "../types";
import { FlashLoras } from "./FlashLoras";
import { loraText } from "./lora-messages";

/** Manage local adapters without leaving the song form or changing its selection. */
export function FlashLoraButton({ catalog }: { catalog: UseQueryResult<ModelCatalog> }) {
  const { t, language } = useI18n(), text = loraText(language);
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);
  return <>
    <button type="button" className="sek" aria-haspopup="dialog" title={text.title} onClick={() => setOpen(true)}>{text.manage}</button>
    {createPortal(<Dialog open={open} title={text.title} onClose={close} className="flash-lora-dialog">
      {open && <>
        <div className="model-picker-head">
          <h2>{text.title}</h2>
          <button type="button" className="sek" onClick={close}>{t("desktop_close")}</button>
        </div>
        {catalog.isPending && <LoadingState />}
        {catalog.isError && <ErrorState error={catalog.error} retry={() => void catalog.refetch()} />}
        {catalog.isSuccess && <FlashLoras adapters={catalog.data.loras ?? []} />}
      </>}
    </Dialog>, document.body)}
  </>;
}
