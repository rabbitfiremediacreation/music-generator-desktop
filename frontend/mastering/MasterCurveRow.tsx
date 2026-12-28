import { useMutation, useQueryClient } from "@tanstack/react-query";
import { confirm } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { backend } from "../backend";
import { useI18n } from "../react/i18n";
import { ErrorState } from "../react/ui";
import { curvesQuery } from "./curves";
import type { MasterCurve } from "./types";

/** One own curve with its name, which can be changed in place. */
export function MasterCurveRow({ curve, disabled }: { curve: MasterCurve; disabled: boolean }) {
  const { t } = useI18n(), client = useQueryClient();
  const [draft, setDraft] = useState<string | null>(null);
  const change = useMutation({
    mutationFn: (task: () => Promise<void>) => task(),
    onSettled: () => client.invalidateQueries({ queryKey: curvesQuery().queryKey }),
  });
  const rename = (name: string) => change.mutate(() => backend.renameMasterCurve(curve.id, name), { onSuccess: () => setDraft(null) });
  const remove = () => change.mutate(async () => {
    const agreed = await confirm(t("master_curve_delete_sure", curve.name), {
      kind: "warning", title: t("master_curve_delete"), okLabel: t("master_curve_delete"), cancelLabel: t("cancel"),
    });
    if (agreed) await backend.deleteMasterCurve(curve.id);
  });
  const busy = disabled || change.isPending;
  return <li>
    {draft === null ? <>
      <span>{curve.name}{curve.width && <small> {t("master_curve_width")}</small>}</span>
      <button type="button" className="sek" disabled={busy} aria-label={`${t("master_curve_rename")}: ${curve.name}`} onClick={() => setDraft(curve.name)}>{t("master_curve_rename")}</button>
      <button type="button" className="sek" disabled={busy} aria-label={`${t("master_curve_delete")}: ${curve.name}`} onClick={remove}>{t("master_curve_delete")}</button>
    </> : <form onSubmit={event => { event.preventDefault(); rename(draft); }}>
      <input autoFocus aria-label={t("master_curve_label")} value={draft} maxLength={60} onChange={event => setDraft(event.currentTarget.value)} />
      <button type="submit" className="sek" disabled={busy || !draft.trim()}>{t("master_curve_save")}</button>
      <button type="button" className="sek" onClick={() => { change.reset(); setDraft(null); }}>{t("cancel")}</button>
    </form>}
    {change.error && <ErrorState error={change.error} />}
  </li>;
}
