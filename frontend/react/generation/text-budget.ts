import { useQuery } from "@tanstack/react-query";
import { backend } from "../../backend";
import type { Generation } from "../../types";
import { useSettled } from "../useSettled";

export interface TextBudget { used: number; limit: number; unit: "characters" | "bytes" }
export interface TokenLimit { limit: number; cut: boolean }
/** Counted by the same code that admits a song, see `src-tauri/src/text_budget.rs`. */
export interface SongTextBudget {
  text: TextBudget | null;
  /** Whether `text` counts the plan description, which then replaces description and style. */
  text_from_plan: boolean;
  plan_caption: TextBudget | null;
  description_tokens: TokenLimit | null;
}

const TYPING_PAUSE = 150;

export const exceeds = (budget?: TextBudget | null) => Boolean(budget && budget.used > budget.limit);

/** The value of `aria-describedby` for those descriptions that are on the page. */
export const describedBy = (...ids: (string | null | undefined | false)[]) => ids.filter(Boolean).join(" ") || undefined;

/** Where the model reads fewer tokens than fit, the used share would promise room that is not there. */
function withoutMisleadingShare(budget: SongTextBudget): SongTextBudget {
  return budget.description_tokens && !exceeds(budget.text) ? { ...budget, text: null } : budget;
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
  return data && withoutMisleadingShare(data);
}
