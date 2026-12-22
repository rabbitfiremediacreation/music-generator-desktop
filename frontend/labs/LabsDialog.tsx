import { useState, type ReactNode } from "react";
import { useQuery } from "@tanstack/react-query";
import { modelErrorText } from "../expert-mode";
import { useI18n } from "../react/i18n";
import { ModelPickerDialog } from "../react/models/ModelPickerDialog";
import type { Generation } from "../types";
import { labsStatusQuery, type LabsEngine, type LabsVariant } from "./api";
import { LabsReport } from "./LabsReport";
import { LabsSetup } from "./LabsSetup";
import { LabsSongForm } from "./LabsSongForm";
import { labsText } from "./messages";
import { newDraft } from "./song-draft";
import "./labs.css";

/** Window of a Labs engine. The typed song stays when the user switches to weights that still have to be downloaded. */
export function LabsDialog({ engine, variant = {}, options, children, onClose }: {
  engine: LabsEngine; variant?: LabsVariant; options?: Partial<Generation>; children?: ReactNode; onClose: () => void;
}) {
  const { t, language } = useI18n();
  const text = labsText(engine, language);
  const [draft, setDraft] = useState(() => newDraft(engine, language));
  const { data: status, error } = useQuery(labsStatusQuery(engine, variant));
  const ready = status && !status.unavailable_reason && status.models_ready;
  return <ModelPickerDialog title={text.title} onClose={onClose}>
    <div className="labs-dialog">
      <div className="labs-notice" role="note"><strong>{text.badge}</strong><p>{text.notice}</p></div>
      <p className="small">{text.origin}</p>
      {children}
      {error && <p className="setup-error" role="alert">{modelErrorText(error, t)}</p>}
      {status && (ready
        ? <LabsSongForm engine={engine} status={status} draft={draft} update={patch => setDraft(value => ({ ...value, ...patch }))} options={options} />
        : <LabsSetup engine={engine} variant={variant} status={status} />)}
      <LabsReport engine={engine} />
    </div>
  </ModelPickerDialog>;
}
