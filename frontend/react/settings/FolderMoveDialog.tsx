import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { backend } from "../../backend";
import { pathErrorText } from "../../path-dialogs";
import type { ImportProgress } from "../../types";
import { queryKeys } from "../data";
import { useI18n } from "../i18n";
import { Dialog } from "../ui";
import type { FolderMove } from "./folder-moves";

/** Confirm and follow moving the managed files into `target`, shown as `label`. */
export function FolderMoveDialog({ move, target, label = target, onClose, onChanged }: {
  move: FolderMove; target: string; label?: string; onClose: () => void; onChanged: (folder: string) => void;
}) {
  const { t, language } = useI18n();
  const client = useQueryClient();
  const preview = useQuery({
    queryKey: [move.name, "preview", target], queryFn: () => move.preview(target),
    retry: false, networkMode: "always", gcTime: 0,
  });
  const progress = useQuery<ImportProgress | null>({ queryKey: [move.name, "progress"], queryFn: async () => null, enabled: false }).data;
  const change = useMutation({
    mutationKey: ["models", "folder"], retry: false, networkMode: "always",
    mutationFn: () => move.move(target),
    onSuccess: async settings => {
      onChanged(move.current(settings));
      await Promise.all([queryKeys.settings, queryKeys.models].map(queryKey => client.invalidateQueries({ queryKey })));
      onClose();
    },
  });
  const bytes = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** 3)} GiB`;
  const data = preview.data;
  const busy = change.isPending;
  const percent = progress?.total_bytes ? progress.copied_bytes / progress.total_bytes : undefined;
  return <Dialog open title={t(`${move.name}_title`)} onClose={onClose} busy={busy}>
    <h2>{t(`${move.name}_title`)}</h2>
    <p><code>{label}</code></p>
    {preview.isPending && <p role="status">{t("desktop_checking")}</p>}
    {preview.error && <p role="alert" className="err">{failureText(preview.error, t)}</p>}
    {data && <>
      <p>{data.files ? t(`${move.name}_files`, data.files, bytes(data.bytes)) : t(`${move.name}_none`)}</p>
      {data.existing > 0 && <p className="small">{t("folder_move_existing", data.existing)}</p>}
      {data.copy_required && data.free_bytes != null && <p className="small">{t("folder_move_copy", bytes(data.free_bytes))}</p>}
      {!data.can_move && <p className="small err">{t(`${move.name}_space`)}</p>}
    </>}
    {busy && <div><progress max={1} value={percent} aria-label={t(`${move.name}_moving`)} /><p role="status">{t(`${move.name}_moving`)}</p></div>}
    {change.error && <p role="alert" className="err">{failureText(change.error, t)}</p>}
    <div className="settings-actions">
      <button type="button" className="aktion" disabled={busy || !data?.can_move || !(data.files || move.allowsEmpty)} onClick={() => change.mutate()}>{t("folder_move_start")}</button>
      <button type="button" className="sek" onClick={() => busy ? void backend.cancelSetup() : onClose()}>{t("cancel")}</button>
    </div>
  </Dialog>;
}

function failureText(error: unknown, t: (key: string) => string): string {
  const message = error instanceof Error ? error.message : String(error);
  return /^(path_|audio_|dialog_)/.test(message) ? pathErrorText(error) : t(message);
}
