import { useEffect, useRef, type RefObject } from "react";
import { profileKey } from "../../creator-models";
import type { ModelSelection, ReuseFocus, Song } from "../../types";

export interface ReuseRequest { song: Song; revision: number; focus?: ReuseFocus }

/**
 * Move the focus to the field a reused song was taken over for, once per request.
 * The form is locked while it loads the song's model, and a field in a closed section
 * cannot take the focus, so this runs after every render until it worked.
 */
export function useReuseFocus(form: RefObject<HTMLFormElement | null>, reuse: ReuseRequest | undefined, ready: boolean, selection: ModelSelection | null) {
  const focused = useRef<number | null>(null);
  useEffect(() => {
    if (!ready || !reuse?.focus || focused.current === reuse.revision) return;
    const saved = reuse.song.params.model_selection;
    if (saved && (!selection || profileKey(saved) !== profileKey(selection))) return;
    const field = form.current?.elements.namedItem(reuse.focus);
    if (!(field instanceof HTMLElement)) return;
    field.focus({ preventScroll: true });
    if (document.activeElement !== field) return;
    focused.current = reuse.revision;
    field.scrollIntoView?.({ behavior: "smooth", block: "center" });
  });
}
