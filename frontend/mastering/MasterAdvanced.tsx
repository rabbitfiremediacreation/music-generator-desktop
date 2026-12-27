import { useState, type ReactNode } from "react";
import { useI18n } from "../react/i18n";

/** Settings few songs need. The area opens by itself only when the dialog starts with one of them `active`. */
export function MasterAdvanced({ active, children }: { active: boolean; children: ReactNode }) {
  const { t } = useI18n(), [open] = useState(active);
  return <details className="master-advanced" open={open}>
    <summary className="lbl">{t("advanced")}</summary>
    {children}
  </details>;
}
