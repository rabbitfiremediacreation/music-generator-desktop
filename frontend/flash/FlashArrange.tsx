import { useLayoutEffect, useRef, useState } from "react";
import { useMutation } from "@tanstack/react-query";
import { useI18n } from "../react/i18n";
import { audioTime } from "../song-result";
import type { Song } from "../types";
import { flashApi } from "./api";
import { arrangeText } from "./arrange-messages";
import { arrangedSong, MAX_FLASH_SECONDS, planArrangement } from "./arrangement";
import { scoreProblem } from "./score-messages";
import { sectionName, sectionText } from "./section-messages";
import type { FlashScorePart } from "./types";
import "./arrange.css";

interface Props { song: Song; onReuse: (song: Song) => void }
type Action = "up" | "down" | "repeat" | "remove";
/** One place in the new order. The key stays with the section while it moves. */
interface Place { key: number; part: number }

/** Keep a separate order of the sections until the user applies it to the form. */
export function FlashArrange({ song, parts, onReuse }: Props & { parts: FlashScorePart[] }) {
  const { language } = useI18n(), text = arrangeText(language), names = sectionText(language);
  const original = parts.map((_, part) => ({ key: part, part }));
  const [places, setPlaces] = useState<Place[]>(original), [change, setChange] = useState("");
  const list = useRef<HTMLOListElement>(null), focus = useRef<{ index: number; action: Action } | null>(null);
  const order = places.map(place => place.part), plan = planArrangement(song, parts, order);
  const name = (place: Place) => sectionName(parts[place.part].name, names);
  const changed = order.length !== parts.length || order.some((part, index) => part !== index);
  const tooLong = plan.seconds > MAX_FLASH_SECONDS;
  const apply = useMutation({ mutationFn: () => flashApi.arrangeScore(song.id, order) });

  /** A moved or removed row takes the focus with it, so it goes to the row the action led to. */
  useLayoutEffect(() => {
    if (!focus.current) return;
    const { index, action } = focus.current;
    focus.current = null;
    const row = list.current?.children[index];
    (row?.querySelector<HTMLButtonElement>(`[data-action=${action}]:not([disabled])`) ?? row?.querySelector<HTMLButtonElement>("button:not([disabled])"))?.focus();
  }, [places]);

  const update = (next: Place[], index: number, action: Action, message: string) => {
    focus.current = { index, action };
    setPlaces(next);
    setChange(message);
    apply.reset();
  };
  const act = (action: Action, index: number) => {
    const place = places[index], others = places.filter(other => other !== place);
    if (action === "remove") return update(others, Math.min(index, others.length - 1), action, text.removed(name(place), others.length));
    const copy = action === "repeat", target = action === "up" ? index - 1 : index + 1;
    const moved = copy ? { key: Math.max(...places.map(other => other.key), parts.length) + 1, part: place.part } : place;
    const next = [...(copy ? places : others)];
    next.splice(target, 0, moved);
    update(next, target, action, text.moved(name(place), target + 1, next.length));
  };
  /** An answer that comes after the details were closed must not replace what the form shows by then. */
  const fill = () => apply.mutate(undefined, { onSuccess: score => onReuse(arrangedSong(song, score, plan, language)) });
  const reset = () => { setPlaces(original); setChange(""); apply.reset(); };
  const actions: [Action, string, (index: number) => boolean][] = [
    ["up", "↑", index => index > 0], ["down", "↓", index => index < places.length - 1], ["repeat", "+", () => true], ["remove", "×", () => places.length > 1],
  ];
  return <>
    <p className="small">{text.new_recording}</p>
    <ol ref={list} className="flash-arrange-parts" aria-label={text.order}>
      {places.map((place, index) => <li key={place.key}>
        <span className="flash-arrange-name">{name(place)}</span>
        <span className="small">{audioTime(parts[place.part].seconds)}</span>
        {actions.map(([action, symbol, possible]) => <button key={action} type="button" className="sek mini" data-action={action} title={text[action]}
          aria-label={`${text[action]}: ${text.place(name(place), index + 1)}`} disabled={!possible(index) || apply.isPending} onClick={() => act(action, index)}>{symbol}</button>)}
      </li>)}
    </ol>
    <p className="sr-only" role="status">{change}</p>
    {changed && plan.lyrics !== null && <p className="small">{plan.lyrics === undefined ? text.lyrics_unclear : text.lyrics_follow}</p>}
    {tooLong && <p className="setup-error" role="alert">{text.too_long}</p>}
    <div className="flash-live-actions">
      <span className="flash-time-change">{text.length(audioTime(plan.seconds))}</span>
      <button type="button" className="sek flash-version-start" disabled={!changed || tooLong || apply.isPending} onClick={fill}>{text.apply}</button>
      {changed && <button type="button" className="sek mini" disabled={apply.isPending} onClick={reset}>{text.reset}</button>}
    </div>
    {apply.error && <p className="setup-error" role="alert">{scoreProblem(apply.error, language)}</p>}
  </>;
}
