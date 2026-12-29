const ISSUE_FORM = "https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/new";
/** Windows opens links of at most about 2,080 characters. */
const MAX_URL_LENGTH = 2000;

/** Address of the prefilled issue form, or null when the text is too long for a link. Opening it transmits the text. */
export function compatibilityIssueUrl(report: string): string | null {
  const url = `${ISSUE_FORM}?${new URLSearchParams({ template: "compatibility.yml", report })}`;
  return url.length <= MAX_URL_LENGTH ? url : null;
}
