import type { ReactNode } from "react";

export function InferenceGroup({ title, children, open }: { title: string; children: ReactNode; open?: boolean }) {
  return <details className="inference-settings-group" open={open} onInvalid={event => { event.currentTarget.open = true; }}>
    <summary>{title}</summary>
    <div className="inference-settings-fields">{children}</div>
  </details>;
}
