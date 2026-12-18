import { useState } from "react";
import { PROMPT_EXAMPLES } from "../../prompt-examples";
import { useI18n } from "../i18n";

/** Insert a complete example prompt and keep the user's own text restorable after it was replaced. */
export function PromptExamples({ promptId, value, generated, onChange }: {
  promptId: string; value: string; generated: boolean; onChange: (prompt: string) => void;
}) {
  const { t } = useI18n();
  const [replaced, setReplaced] = useState("");
  const isOwnText = !generated && value.trim() !== "" && PROMPT_EXAMPLES.every(example => example.prompt !== value);
  const restorable = replaced !== "" && replaced !== value;

  function insertExample(prompt: string) {
    if (isOwnText) setReplaced(value);
    onChange(prompt);
  }
  function restore() {
    setReplaced(isOwnText ? value : "");
    onChange(replaced);
    document.getElementById(promptId)?.focus();
  }

  return <div className="prompt-examples">
    <div className="chips" role="group" aria-label={t("prompt_examples")}>
      <span className="small" aria-hidden="true">{t("prompt_examples")}</span>
      {PROMPT_EXAMPLES.map(({ name, prompt }) =>
        <button type="button" key={name} className="chip" title={prompt} aria-controls={promptId} onClick={() => insertExample(prompt)}>{name}</button>)}
    </div>
    <p className="small" role="status">{restorable && t("prompt_replaced")}</p>
    {restorable && <button type="button" className="sek" onClick={restore}>{t("prompt_restore")}</button>}
  </div>;
}
