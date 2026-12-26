import { useState } from "react";
import { PROMPT_EXAMPLES, type PromptExample } from "../../prompt-examples";
import type { FormValues } from "./form-state";

type Draft = Pick<FormValues, "prompt" | "style" | "generated">;

/** Tell whether replacing a draft would lose something the user entered. */
function isOwnDraft({ prompt, style, generated }: Draft, list: readonly PromptExample[]): boolean {
  const isExample = list.some(example => example.prompt === prompt && example.style === style);
  return !isExample && ((!generated && prompt.trim() !== "") || style.trim() !== "");
}

/** Insert example prompts with their style tags and keep every replaced draft of the user restorable. */
export function usePromptExamples({ prompt, style, generated }: Draft, onChange: (draft: Draft) => void, list = PROMPT_EXAMPLES) {
  const [replaced, setReplaced] = useState<readonly Draft[]>([]);
  const current = { prompt, style, generated };
  const own = isOwnDraft(current, list) ? [current] : [];

  return {
    list,
    canRestore: replaced.length > 0,
    insert(example: PromptExample) {
      setReplaced([...replaced, ...own]);
      onChange({ prompt: example.prompt, style: example.style, generated: false });
    },
    /** Return to the latest replaced draft; an own current draft moves to the end of the queue. */
    restore() {
      setReplaced([...own, ...replaced.slice(0, -1)]);
      onChange(replaced[replaced.length - 1]);
    },
  };
}
