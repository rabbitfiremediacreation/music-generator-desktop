const placeholders = ["n/a", "none", "null"];

/** Whether the model could not use this wording. Mirrors `src-tauri/src/flash/plan_caption.rs`, which also checks the length. */
export function planCaptionProblem(caption = ""): boolean {
  const text = caption.trim().replace(/\s+/g, " ");
  return placeholders.includes(text.toLowerCase()) || /<\/?think>|<\|[^|]*\|>/.test(text);
}
