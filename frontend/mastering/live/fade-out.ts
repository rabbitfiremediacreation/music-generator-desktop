/** The gain of a fade-out that ends at `end` and lasts `length`, as in src-tauri/src/mastering/ending.rs. */
export function fadeGain(position: number, end: number, length: number) {
  const left = Math.min(1, Math.max(0, (end - position) / length));
  return Math.sin(left * Math.PI / 2) ** 2;
}
