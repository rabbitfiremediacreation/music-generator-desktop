import { useId, useState, type ReactNode } from "react";
import { useI18n } from "../i18n";
import { SongIcon } from "../library/SongIcon";

export function InferenceGroup({ title, children, open, help }: { title: string; children: ReactNode; open?: boolean; help?: ReactNode }) {
  return <details className="inference-settings-group" open={open} onInvalid={event => { event.currentTarget.open = true; }}>
    <summary>{title}</summary>
    {help && <GroupHelp title={title}>{help}</GroupHelp>}
    <div className="inference-settings-fields">{children}</div>
  </details>;
}

/** Keep the help button separate from the disclosure so either can be toggled by keyboard. */
function GroupHelp({ title, children }: { title: string; children: ReactNode }) {
  const [shown, setShown] = useState(false);
  const id = useId();
  const label = useI18n().language === "de" ? `Hilfe zu ${title}` : `Help for ${title}`;
  return <>
    <button className="inference-help-button" type="button" aria-label={label} title={label}
      aria-controls={id} aria-expanded={shown} onClick={() => setShown(!shown)}><SongIcon name="info" /></button>
    <div className="small inference-help" hidden={!shown} id={id}>{children}</div>
  </>;
}
