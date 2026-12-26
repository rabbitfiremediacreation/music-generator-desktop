import { useI18n } from "../i18n";

export const settingsGroups = [
  { title: "settings_app", pages: ["general", "generation", "library", "appearance", "labs"] },
  { title: "settings_models_group", pages: ["engines", "models", "llm", "cover_art", "stems"] },
  { title: "settings_connections", pages: ["phone", "mcp"] },
  { title: "settings_information", pages: ["report", "about"] },
] as const;

export type SettingsPage = typeof settingsGroups[number]["pages"][number];

const icons: Record<SettingsPage, string> = {
  general: "M4 5h16v14H4Zm4 4h8m-8 4h5",
  generation: "M4 7h16M4 17h16M8 4v6m8 4v6",
  models: "M7 7h10v10H7ZM9 3v4m6-4v4M9 17v4m6-4v4M3 9h4m-4 6h4m10-6h4m-4 6h4",
  engines: "M12 3v12m-4-4 4 4 4-4M4 16v4h16v-4",
  llm: "M4 4h16v12H9l-5 4V4Zm4 4h8m-8 4h5",
  cover_art: "M4 4h16v16H4ZM4 17l5-5 3 3 3-4 5 6M15 8h.01",
  stems: "M4 10v4m4-7v10m4-13v16m4-12v8m4-5v2",
  library: "M3 7V5a1 1 0 0 1 1-1h6l2 3h8a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V7Z",
  appearance: "M4 4h16v16H4ZM10 4v16m0-10h10",
  labs: "M9 3h6m-5 0v6l-5 9a2 2 0 0 0 2 3h10a2 2 0 0 0 2-3l-5-9V3M7.5 15h9",
  phone: "M8 2h8a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1Zm3 17h2",
  mcp: "m8 3 1 5m7-5-1 5M6 8h12v3a6 6 0 0 1-12 0V8Zm6 9v5",
  report: "M5 21V4h13l-2.5 4.5L18 13H5",
  about: "M12 11v6m0-10v.1M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0Z",
};

export function SettingsNavigation({ page, onChange, disabled }: {
  page: SettingsPage; onChange: (page: SettingsPage) => void; disabled: boolean;
}) {
  const { t } = useI18n();
  return <aside className="settings-sidebar">
    <h2 id="settingsHeading">{t("settings_title")}</h2>
    <nav aria-label={t("settings_title")}>
      {settingsGroups.map(group => <div className="settings-nav-group" key={group.title} role="group" aria-labelledby={group.title}>
        <p className="settings-nav-label" id={group.title}>{t(group.title)}</p>
        {group.pages.map(value => <button key={value} type="button" className="settings-nav-item"
          aria-current={page === value ? "page" : undefined} aria-controls={`settings-${value}`}
          disabled={disabled} onClick={() => onChange(value)}>
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true"><path d={icons[value]} /></svg>
          <span>{t(`settings_page_${value}`)}</span>
        </button>)}
      </div>)}
    </nav>
    <div className="settings-sidebar-brand">Music Generator</div>
  </aside>;
}
