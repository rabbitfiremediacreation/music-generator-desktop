import { useMutation } from "@tanstack/react-query";
import { ErrorState } from "../react/ui";

/** A list that saves each choice at once. An empty value stands for a choice that is still open. */
export function ChoiceField({ label, value, options, open, onSave }: {
  label: string; value: string; options: [value: string, label: string][];
  open?: string; onSave: (value: string) => Promise<unknown>;
}) {
  const save = useMutation({ mutationFn: onSave });
  return <label className="field">
    <span className="lbl">{label}</span>
    <select value={save.isPending ? save.variables : value} onChange={event => save.mutate(event.currentTarget.value)}>
      {open && !value && <option value="" disabled>{open}</option>}
      {options.map(([option, text]) => <option key={option} value={option}>{text}</option>)}
    </select>
    {save.error && <ErrorState error={save.error} />}
  </label>;
}
