import { useCallback, useMemo, useRef } from "react";
import { confirm } from "@tauri-apps/plugin-dialog";
import { useI18n } from "./i18n";

/** Keys of the texts that ask before unsaved changes are lost. */
export interface DraftTexts { title: string; question: string; discard: string }

export type DraftGuard = ReturnType<typeof useDraftGuard>;

/** Ask before an action would drop unsaved changes. `texts` has to be a constant. */
export function useDraftGuard(texts: DraftTexts) {
  const { t } = useI18n();
  const dirty = useRef(false);
  const pending = useRef(false);
  const setDirty = useCallback((value: boolean) => { dirty.current = value; }, []);

  const confirmDiscard = useCallback(async () => {
    if (pending.current) return false;
    if (!dirty.current) return true;
    pending.current = true;
    try {
      return await confirm(t(texts.question), {
        title: t(texts.title), kind: "warning", okLabel: t(texts.discard), cancelLabel: t("cancel"),
      });
    } catch (error) {
      console.error(error);
      return false;
    } finally {
      pending.current = false;
    }
  }, [t, texts]);

  const leave = useCallback((action: (discarded: boolean) => void) => {
    if (pending.current) return;
    if (!dirty.current) action(false);
    else void confirmDiscard().then(accepted => { if (accepted) action(true); });
  }, [confirmDiscard]);

  return useMemo(() => ({ setDirty, confirmDiscard, leave }), [setDirty, confirmDiscard, leave]);
}
