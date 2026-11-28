import { useCallback, useRef } from "react";
import { confirm } from "@tauri-apps/plugin-dialog";
import { useI18n } from "../i18n";

export function useMixerDraftGuard() {
  const { t } = useI18n();
  const dirty = useRef(false);
  const pending = useRef(false);
  const setDirty = useCallback((value: boolean) => { dirty.current = value; }, []);

  const confirmDiscard = useCallback(async () => {
    if (pending.current) return false;
    if (!dirty.current) return true;
    pending.current = true;
    try {
      return await confirm(t("stem_discard_mix_confirm"), {
        title: t("stem_unsaved"), kind: "warning", okLabel: t("stem_discard_mix"), cancelLabel: t("cancel"),
      });
    } catch (error) {
      console.error(error);
      return false;
    } finally {
      pending.current = false;
    }
  }, [t]);

  const leave = useCallback((action: (discarded: boolean) => void) => {
    if (pending.current) return;
    if (!dirty.current) action(false);
    else void confirmDiscard().then(accepted => { if (accepted) action(true); });
  }, [confirmDiscard]);

  return { setDirty, confirmDiscard, leave };
}
