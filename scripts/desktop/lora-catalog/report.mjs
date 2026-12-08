const changeLabels = {
  pinned_source_unavailable: "Pinned source unavailable",
  head_source_unavailable: "Current source unavailable",
  pinned_revision_mismatch: "Pinned revision mismatch",
  pinned_file_missing: "Pinned file missing",
  pinned_file_mismatch: "Pinned file metadata mismatch",
  head_file_missing: "File missing from current revision",
  head_file_changed: "File changed in current revision",
  configuration_added: "New configuration file",
  license_changed: "Declared license changed",
  base_family_changed: "Base family changed",
  base_revision_changed: "Declared base revision changed",
  access_changed: "Repository access changed",
};

function inline(value) {
  const literal = typeof value === "string" ? value : JSON.stringify(value);
  const escaped = literal.replace(/[\u0000-\u001f\u007f\u2028\u2029`]/g, char => `\\u${char.charCodeAt(0).toString(16).padStart(4, "0")}`);
  return `\`${escaped}\``;
}

function describe(value) {
  if (value == null) return "unavailable or unspecified";
  if (typeof value === "object" && "sizeBytes" in value) {
    const { sizeBytes, sha256 } = value;
    return `${inline(sizeBytes)} bytes, SHA-256 ${sha256 ? inline(sha256) : "unavailable"}`;
  }
  return inline(value);
}

export function renderReview(reviews, candidates) {
  const lines = [
    "# LoRA catalog review",
    "",
    "Findings from the Hugging Face metadata check. Review the exact files, base family and license before updating the bundled catalog. Weight hashes come from published Hub metadata.",
    "",
  ];
  if (!reviews.length && !candidates.length) {
    lines.push("The completed checks surfaced no confirmed findings.");
  }
  if (reviews.length) {
    lines.push("## Changes to cataloged sources", "");
    for (const review of reviews) {
      const { entryId, repository, pinnedRevision, observedRevision, status, family, changes } = review;
      lines.push(
        `### ${inline(entryId)}`,
        "",
        `Repository ${inline(repository)} · Catalog status ${inline(status)} · Catalog family ${describe(family)}`,
        `Catalog revision ${inline(pinnedRevision)} · Current revision ${describe(observedRevision)}`,
        "",
      );
      for (const { kind, path, revision, expected, observed } of changes) {
        const file = path ? ` · ${inline(path)}` : "";
        const pin = revision ? ` · at ${inline(revision)}` : "";
        const comparison = expected !== undefined || observed !== undefined
          ? ` — catalog ${describe(expected)} → Hub ${describe(observed)}`
          : "";
        lines.push(`- ${changeLabels[kind] ?? inline(kind)}${file}${pin}${comparison}`);
      }
      lines.push("");
    }
  }
  if (candidates.length) {
    lines.push("## New adapters for review", "");
    for (const { repository, revision, directory, family, license, base_revision, files } of candidates) {
      const source = directory ? `${repository}/${directory}` : repository;
      lines.push(
        `### ${inline(source)}`,
        "",
        `Revision ${inline(revision)} · Configured family ${inline(family)} · Declared license ${describe(license)}`,
        `Declared base revision ${describe(base_revision)}`,
        "",
        ...files.map(file => `- ${inline(file.path)} · ${describe({ sizeBytes: file.size_bytes, sha256: file.sha256 })}`),
        "",
      );
    }
  }
  return `${lines.join("\n").trimEnd()}\n`;
}

export function renderSummary(reviews, candidates, errors, warnings) {
  const lines = [
    "## LoRA catalog review",
    "",
    `- Cataloged adapters with findings · ${reviews.length}`,
    `- New candidates for review · ${candidates.length}`,
  ];
  if (errors.length) {
    lines.push("", "The cataloged-source check was incomplete. The draft PR was left untouched.");
  }
  for (const { repository, entryId, revision, path, check, message } of [...errors, ...warnings]) {
    const context = [repository, entryId, revision, path ?? check].filter(Boolean).map(inline).join(" · ");
    lines.push(`- ${context ? `${context} · ` : ""}${inline(message)}`);
  }
  return `${lines.join("\n")}\n`;
}
