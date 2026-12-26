import { columns, isChordLine, isHeading, isWords } from "./lines";

/** What fits between the margins of A4 and US Letter below the page header. */
export const PAGE_COLUMNS = 72;
export const PAGE_LINES = 44;

/** Break lines that belong together at the same column, never within a word or a chord name. */
function wrap(lines: string[]): string[][] {
  let rows = lines.map(columns);
  const parts: string[][] = [];
  const take = (end?: number) => parts.push(rows.map(row => row.slice(0, end).join("").trimEnd()));
  while (rows.some(row => row.length > PAGE_COLUMNS)) {
    const isGap = (column: number) => rows.every(row => row[column] !== "" && !row[column - 1]?.trim());
    let end = PAGE_COLUMNS;
    while (end > 0 && !isGap(end)) end--;
    end ||= PAGE_COLUMNS;
    take(end);
    rows = rows.map(row => row.slice(end));
  }
  take();
  return parts;
}

/** Lines that stay on one page: a chord line with its words, and a heading with what follows it. */
function chunks(lines: string[]): string[][] {
  const found: string[][] = [];
  let headings: string[] = [];
  for (let index = 0; index < lines.length; index++) {
    const line = lines[index];
    if (isHeading(line)) { headings.push(line); continue; }
    const paired = isChordLine(line) && isWords(lines[index + 1] ?? "");
    const [first, ...rest] = wrap(paired ? [line, lines[++index]] : [line]);
    found.push([...headings, ...first], ...rest.map(part => part.filter(Boolean)));
    headings = [];
  }
  return headings.length ? [...found, headings] : found;
}

/** The sheet as printed pages. The app breaks them itself, because the web views differ in how they do it. */
export function sheetPages(text: string): string[] {
  const pages: string[][] = [[]];
  for (const chunk of chunks(text.replace(/\t/g, "    ").trimEnd().split("\n"))) {
    if (pages[pages.length - 1].length + chunk.length > PAGE_LINES) pages.push([]);
    const page = pages[pages.length - 1];
    if (page.length || chunk.some(line => line.trim())) page.push(...chunk);
  }
  return pages.filter(page => page.length).map(page => page.join("\n"));
}
