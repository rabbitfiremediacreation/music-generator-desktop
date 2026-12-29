import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { compatibilityIssueUrl } from "./compatibility-report";

it("carries exactly the visible report into the issue form", () => {
  const report = "GPU: Radeon 780M (integrated)\n- completed, 60 s song & more #1";
  const url = new URL(compatibilityIssueUrl(report)!);
  expect(url.origin + url.pathname).toBe("https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/new");
  expect([...url.searchParams]).toEqual([["template", "compatibility.yml"], ["report", report]]);
});

it("refuses a report that is too long for a link", () => {
  expect(compatibilityIssueUrl("音".repeat(250))).toBeNull();
});

it("matches a field of the published issue form", () => {
  const form = readFileSync(".github/ISSUE_TEMPLATE/compatibility.yml", "utf8");
  expect(form).toContain("id: report");
});
