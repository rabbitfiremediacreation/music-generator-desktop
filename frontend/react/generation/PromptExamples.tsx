import { PopupMenu, PopupMenuItem } from "../../PopupMenu";
import { PROMPT_EXAMPLES } from "../../prompt-examples";
import { useI18n } from "../i18n";
import type { usePromptExamples } from "./usePromptExamples";

/** Offer complete example prompts beside the dice and, once one replaced the user's own draft, the way back. */
export function PromptExamples({ promptId, examples }: { promptId: string; examples: ReturnType<typeof usePromptExamples> }) {
  const { t } = useI18n();
  function restore() {
    examples.restore();
    document.getElementById(promptId)?.focus();
  }
  return <>
    {examples.canRestore && <button type="button" className="dice" title={t("prompt_restore")} aria-label={t("prompt_restore")} onClick={restore}>
      <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <path d="M9 14 4 9l5-5M4 9h10.5a5.5 5.5 0 0 1 0 11H11" />
      </svg>
    </button>}
    <PopupMenu label={t("prompt_examples")} className="sek prompt-action prompt-examples-trigger" triggerContent={t("prompt_examples")}>
      {close => PROMPT_EXAMPLES.map(example =>
        <PopupMenuItem key={example.name} close={close} title={example.prompt} onChoose={() => examples.insert(example)}>{example.name}</PopupMenuItem>)}
    </PopupMenu>
  </>;
}
