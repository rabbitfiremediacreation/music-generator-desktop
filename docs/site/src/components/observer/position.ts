/** Keep the current chapter across small reversals at the reading line. */
export function chapterIndex(tops: number[], previous: number, line: number, margin: number) {
  let index = previous;
  while (index + 1 < tops.length && tops[index + 1] < line - margin) index++;
  while (index >= 0 && tops[index] > line + margin) index--;
  return index;
}

/** Commit only the last destination when several chapters pass in quick succession. */
export function settle(enter: (index: number) => void) {
  let timer: ReturnType<typeof setTimeout>;
  let active = -1, pending = -1;
  function show(index: number) {
    clearTimeout(timer);
    active = pending = index;
    enter(active);
  }
  function scroll(index: number) {
    if (pending === index) return;
    clearTimeout(timer);
    pending = index;
    if (index !== active) timer = setTimeout(() => show(index), 240);
  }
  return { show, scroll, stop: () => clearTimeout(timer) };
}
