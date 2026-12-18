import { PopupMenu, PopupMenuItem } from "../../PopupMenu";
import { PROMPT_EXAMPLES, type PromptExample } from "../../prompt-examples";
import { useI18n } from "../i18n";

/** Offer complete example prompts in a menu that fits beside the dice. */
export function PromptExamplesMenu({ onChoose }: { onChoose: (example: PromptExample) => void }) {
  const { t } = useI18n();
  return <PopupMenu label={t("prompt_examples")} className="sek prompt-examples-trigger" triggerContent={t("prompt_examples")}>
    {close => PROMPT_EXAMPLES.map(example =>
      <PopupMenuItem key={example.name} close={close} title={example.prompt} onChoose={() => onChoose(example)}>{example.name}</PopupMenuItem>)}
  </PopupMenu>;
}

/** Announce that an example replaced the user's own draft and offer the way back. */
export function ReplacedDraftNotice({ promptId, visible, onRestore }: { promptId: string; visible: boolean; onRestore: () => void }) {
  const { t } = useI18n();
  return <div className="replaced-draft">
    <p className="small" role="status">{visible && t("prompt_replaced")}</p>
    {visible && <button type="button" className="sek" onClick={() => { onRestore(); document.getElementById(promptId)?.focus(); }}>{t("prompt_restore")}</button>}
  </div>;
}
