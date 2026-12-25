import { useI18n } from "../react/i18n";
import type { Issue } from "./types";

/** What the user still has to do at this place. */
export function Issues({ issues }: { issues: Issue[] }) {
  const { t } = useI18n();
  if (!issues.length) return null;
  return <ul className="training-issues">{issues.map(issue => <li key={issue}>{t(`training_issue_${issue}`)}</li>)}</ul>;
}
