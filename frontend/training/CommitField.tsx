import { useMutation } from "@tanstack/react-query";
import { useState, type KeyboardEvent } from "react";
import { ErrorState } from "../react/ui";

interface Props {
  label: string; value: string; onSave: (value: string) => Promise<unknown>;
  type?: "text" | "number" | "lines"; min?: number; max?: number; step?: number; maxLength?: number; placeholder?: string; hint?: string;
}

/** A field that saves when the user leaves it. Text that could not be saved stays in it. */
export function CommitField({ label, value, onSave, type = "text", hint, ...input }: Props) {
  const [draft, setDraft] = useState<string>();
  const save = useMutation({
    mutationFn: onSave,
    onSuccess: (_, saved) => setDraft(current => current === saved ? undefined : current),
  });
  const commit = () => {
    if (draft === undefined) return;
    if (draft === value) setDraft(undefined);
    else save.mutate(draft);
  };
  const shared = {
    ...input, value: draft ?? value, onBlur: commit, "aria-invalid": save.isError || undefined,
    onChange: (event: { currentTarget: { value: string } }) => setDraft(event.currentTarget.value),
  };
  const commitOnEnter = (event: KeyboardEvent) => { if (event.key === "Enter" && !event.nativeEvent.isComposing) commit(); };
  return <label className="field">
    <span className="lbl">{label}</span>
    {type === "lines" ? <textarea rows={2} {...shared} /> : <input type={type} onKeyDown={commitOnEnter} {...shared} />}
    {hint && <span className="small">{hint}</span>}
    {save.error && <ErrorState error={save.error} />}
  </label>;
}
