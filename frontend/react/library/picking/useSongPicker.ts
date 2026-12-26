import { useEffect, useRef, useState } from "react";
import type { Song } from "../../../types";
import { isDeletable } from "./delete-songs";

const TEXT_ENTRY = "textarea, select, input:not([type=checkbox])";

/** Escape belongs to an open dialog or a text field first. */
function leavesPicking(event: KeyboardEvent) {
  return event.key === "Escape" && !event.defaultPrevented && !document.querySelector("dialog[open]")
    && !(event.target instanceof Element && event.target.closest(TEXT_ENTRY));
}

/**
 * Selection mode of the library. Only songs in the shown list can be selected:
 * another page, folder, search or filter (`view`) always starts with an empty selection.
 */
export function useSongPicker(shown: Song[], view: string) {
  const [active, setActive] = useState(false);
  const [choice, setChoice] = useState<{ view: string; ids: string[] }>({ view, ids: [] });
  const toggle = useRef<HTMLButtonElement>(null);
  if (choice.view !== view) setChoice({ view, ids: [] });
  const available = shown.filter(isDeletable);
  const pick = (ids: string[]) => setChoice({ view, ids });
  const stop = () => {
    setActive(false);
    pick([]);
    toggle.current?.focus();
  };
  const leave = useRef(stop);
  useEffect(() => { leave.current = stop; });
  useEffect(() => {
    if (!active) return;
    const onKeyDown = (event: KeyboardEvent) => { if (leavesPicking(event)) leave.current(); };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [active]);
  return {
    active, toggle, start: () => setActive(true), stop, pick,
    songs: available.filter(song => choice.ids.includes(song.id)),
    pickAll: () => pick(available.map(song => song.id)),
    allPicked: available.every(song => choice.ids.includes(song.id)),
    /** Checkbox state for one row, or nothing outside the selection mode. */
    row: (song: Song): SongPick | undefined => active ? {
      picked: isDeletable(song) && choice.ids.includes(song.id),
      onPick: isDeletable(song)
        ? () => pick(choice.ids.includes(song.id) ? choice.ids.filter(id => id !== song.id) : [...choice.ids, song.id])
        : undefined,
    } : undefined,
  };
}

export interface SongPick { picked: boolean; onPick?: () => void }
export type SongPicker = ReturnType<typeof useSongPicker>;
