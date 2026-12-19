import { useState } from "react";
import { useI18n } from "../react/i18n";
import { ModelPickerDialog } from "../react/models/ModelPickerDialog";
import { ProfileLink } from "../react/models/ProfileLink";
import { flashTermsText } from "./terms-messages";
import type { FlashTerms } from "./types";
import "./flash.css";

const topics = ["commercial", "rights", "revenue", "training", "labels"] as const;

/** Show the binding license offline. Without `onAccept` the dialog is for reading only. */
export function FlashTermsDialog({ terms, installs = false, onAccept, onClose }: {
  terms: FlashTerms; installs?: boolean; onAccept?: (sha256: string) => void; onClose: () => void;
}) {
  const { language } = useI18n();
  const text = flashTermsText(language);
  const [agreed, setAgreed] = useState(false);
  return <ModelPickerDialog title={text.title} onClose={onClose}>
    <div className="flash-terms">
      <p>{text.intro}</p>
      <dl>{topics.map(topic => <div key={topic}><dt>{text[topic]}</dt><dd>{text[`${topic}_text`]}</dd></div>)}</dl>
      <details className="flash-terms-full" open={!onAccept}>
        <summary id="flash-terms-full">{text.full_text}</summary>
        <p className="small">{text.version(terms.policy_revision, terms.model_revision)}</p>
        <pre className="flash-terms-text" lang="en" tabIndex={0} role="region" aria-labelledby="flash-terms-full">{terms.text}</pre>
      </details>
      <p className="small">{text.binding} <ProfileLink url={terms.source_url}>{text.source}</ProfileLink></p>
      {onAccept && <>
        <label className="flash-terms-agree">
          <input type="checkbox" checked={agreed} onChange={event => setAgreed(event.currentTarget.checked)} />
          <span>{text.agree}</span>
        </label>
        <p className="small">{text.local_record}</p>
      </>}
      <div className="submit">
        {onAccept ? <>
          <button type="button" className="sek" onClick={onClose}>{text.cancel}</button>
          <button type="button" className="aktion" disabled={!agreed} onClick={() => onAccept(terms.sha256)}>{installs ? text.accept_install : text.accept_activate}</button>
        </> : <button type="button" className="sek" onClick={onClose}>{text.close}</button>}
      </div>
    </div>
  </ModelPickerDialog>;
}
