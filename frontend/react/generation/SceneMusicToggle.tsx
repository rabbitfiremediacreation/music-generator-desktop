import { useI18n } from "../i18n";

/** Open or close the image picker from the prompt row. */
export function SceneMusicToggle({ panelId, open, onToggle }: { panelId: string; open: boolean; onToggle: () => void }) {
  const { t } = useI18n();
  return <button type="button" className="sek prompt-action scene-toggle" aria-expanded={open} aria-controls={open ? panelId : undefined} onClick={onToggle}>
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" aria-hidden="true">
      <path d="M12 19H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v3M2 16l5-5 4 4 3-3" />
      <circle cx="11" cy="8" r="1.3" /><circle cx="17" cy="18" r="3" /><path d="M20 18V8l3 2" />
    </svg>
    {t("vision_model")}
  </button>;
}
