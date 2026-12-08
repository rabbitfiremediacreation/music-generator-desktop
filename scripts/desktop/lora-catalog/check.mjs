import { appendFile, mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { auditEntries } from "./audit.mjs";
import { discoverCandidates } from "./discover.mjs";
import { createHub } from "./hub.mjs";
import { renderReview, renderSummary } from "./report.mjs";

const [, , reportArgument] = process.argv;
if (!reportArgument) throw new Error("Usage: node scripts/desktop/lora-catalog/check.mjs <report.md>");
const reportPath = resolve(reportArgument);
const catalog = JSON.parse(await readFile(new URL("../../../models/lora-catalog.json", import.meta.url), "utf8"));
if (catalog.schema_version !== "1.0.0" || !Array.isArray(catalog.entries) || !catalog.entries.length ||
    !Array.isArray(catalog.model_families) || !catalog.model_families.length) {
  throw new Error("Unsupported or empty LoRA catalog");
}

const hub = createHub();
const [{ reviews, errors, completeEntries }, { candidates, warnings }] = await Promise.all([
  auditEntries(catalog, hub),
  discoverCandidates(catalog, hub),
]);
await mkdir(dirname(reportPath), { recursive: true });
await writeFile(reportPath, renderReview(reviews, candidates));

const summary = renderSummary(reviews, candidates, errors, warnings);
console.log(summary);
if (process.env.GITHUB_STEP_SUMMARY) await appendFile(process.env.GITHUB_STEP_SUMMARY, summary);
if (process.env.GITHUB_OUTPUT) {
  const reviewNeeded = !errors.length && (reviews.length > 0 || candidates.length > 0);
  await appendFile(process.env.GITHUB_OUTPUT, `review-needed=${reviewNeeded}\nreport-ready=true\n`);
}
if (completeEntries === 0) process.exitCode = 1;
