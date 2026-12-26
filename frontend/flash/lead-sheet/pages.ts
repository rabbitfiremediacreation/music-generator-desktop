import type { Staff } from "../../types";

/** Space for staves on A4 and US Letter above the footer, and for a line of text, as parts of the width of a staff. */
const PAGE = 230 / 180, LINE = 5 / 180;

/** Share the staves out to pages. The first page starts with some lines of text. */
export function staffPages(staves: Staff[], lines: number): Staff[][] {
  const pages: Staff[][] = [[]];
  let used = lines * LINE;
  for (const staff of staves) {
    const height = staff.height / staff.width;
    if (used + height > PAGE && pages[pages.length - 1].length) { pages.push([]); used = 0; }
    pages[pages.length - 1].push(staff);
    used += height;
  }
  return pages;
}
