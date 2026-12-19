export const MAX_PLAN_CAPTION = 2048;
const placeholders = ["n/a", "none", "null"];

/** Whether the model could not use this description. Mirrors `src-tauri/src/flash/plan_caption.rs`. */
export function planCaptionProblem(caption = ""): boolean {
  const text = caption.trim().replace(/\s+/g, " ");
  return [...text].length > MAX_PLAN_CAPTION || placeholders.includes(text.toLowerCase()) || /<\/?think>|<\|[^|]*\|>/.test(text);
}
