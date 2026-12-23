import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { Generation } from "../../types";
import { useSettled } from "../useSettled";

export interface TextBudget { used: number; limit: number; unit: "characters" | "bytes" | "tokens" }
export interface TokenLimit { limit: number; cut: boolean }
/** Counted by the same code that admits a song, see `src-tauri/src/text_budget.rs`. */
export interface SongTextBudget {
  text: TextBudget | null;
  /** Whether `text` counts the plan description, which then replaces description and style. */
  text_from_plan: boolean;
  plan_caption: TextBudget | null;
  /** Description and style alone, where the app counts their tokens. */
  description: TextBudget | null;
  negative_prompt: TextBudget | null;
  /** The limit for `description` where the app cannot count it. */
  description_tokens: TokenLimit | null;
}

const TYPING_PAUSE = 150;

export const exceeds = (budget?: TextBudget | null) => Boolean(budget && budget.used > budget.limit);

/** The value of `aria-describedby` for those descriptions that are on the page. */
export const describedBy = (...ids: (string | null | undefined | false)[]) => ids.filter(Boolean).join(" ") || undefined;

const withoutShare = (budget: SongTextBudget): SongTextBudget => exceeds(budget.text) ? budget : { ...budget, text: null };

/** The tokens of a description run out on their own, so there the share of all texts would promise too much room. */
export const nearDescription = (budget: SongTextBudget) => budget.description || budget.description_tokens ? withoutShare(budget) : budget;

/** Lyrics have no token limit. Their share shows up as soon as the tokens of the description are counted next to it. */
export const nearLyrics = (budget: SongTextBudget) => budget.description_tokens ? withoutShare(budget) : budget;

/** Message keys for everything that does not fit. */
export function textProblems({ text, text_from_plan, description, negative_prompt, plan_caption }: SongTextBudget): string[] {
  const problems: [TextBudget | null, string][] = [
    [text, text_from_plan ? "text_budget_plan_too_long" : "text_budget_too_long"],
    [description, "text_budget_description_too_long"],
    [negative_prompt, "text_budget_negative_too_long"],
    [plan_caption, "flash_invalid_plan_caption"],
  ];
  return problems.filter(([budget]) => exceeds(budget)).map(([, key]) => key);
}

/** Room left for the texts of a song, asked after a short pause in typing. Another model never shows the numbers of the one before. */
export function useTextBudget({ model_selection, ...texts }: Generation): SongTextBudget | undefined {
  const model = JSON.stringify(model_selection ?? null), text = JSON.stringify(texts);
  const settled = useSettled(text, TYPING_PAUSE);
  const { data } = useQuery({
    queryKey: ["song-text-budget", model, text],
    queryFn: () => backend.songTextBudget({ model_selection, ...texts }),
    enabled: settled,
    placeholderData: (previous, query) => query?.queryKey[1] === model ? previous : undefined,
    gcTime: 0, staleTime: Infinity, retry: false, networkMode: "always",
  });
  return data;
}
