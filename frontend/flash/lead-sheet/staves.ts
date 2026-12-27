import type { Staff } from "../../types";
import { textRuns } from "../chord-sheet/lines";
import type { FlashLeadSheet } from "../types";

/** Width of a staff in units of the drawing. */
const WIDTH = 680;
const font = "monospace 11";

/** The tune in ABC, with the section names of the interface. */
export function leadSheetAbc({ key, metre, clef, sections }: FlashLeadSheet, label: (name: string) => string): string {
  const body = sections.flatMap(({ name, lines }) => [...(name ? [`P:[${label(name)}]`] : []), ...lines]);
  return ["X:1", `M:${metre}`, "L:1/8", `K:${key} clef=${clef}`, ...body].join("\n");
}

/** The shapes and texts of an engraved line. Its place among the other lines is in its view box. */
function staff(svg: SVGSVGElement): Staff {
  const [, top, width, height] = svg.getAttribute("viewBox")!.split(" ").map(Number);
  const number = (element: Element, name: string) => Number(element.getAttribute(name));
  return {
    width, height,
    shapes: [...svg.querySelectorAll("path")].map(path => {
      const { a, b, c, d, e, f } = path.transform.baseVal.consolidate()?.matrix ?? { a: 1, b: 0, c: 0, d: 1, e: 0, f: 0 };
      return { path: path.getAttribute("d")!, matrix: [a, b, c, d, e, f - top] };
    }),
    texts: [...svg.querySelectorAll("text")].map(text => ({
      line: textRuns(text.textContent ?? ""), x: number(text, "x"), y: number(text, "y") - top,
      size: number(text, "font-size"), centred: text.getAttribute("text-anchor") === "middle",
    })),
  };
}

/** Engrave a sheet, one staff for each of its lines. The engraver measures text, so it needs a place in the document. */
export async function engrave(abc: string): Promise<Staff[]> {
  const { renderAbc } = await import("abcjs");
  const place = document.createElement("div");
  place.style.cssText = `position:absolute;left:-9999px;top:0;width:${WIDTH}px;visibility:hidden`;
  document.body.append(place);
  try {
    renderAbc(place, abc, {
      oneSvgPerLine: true, staffwidth: WIDTH, paddingtop: 0, paddingbottom: 0, paddingleft: 0, paddingright: 0,
      format: { gchordfont: font, partsfont: font, stretchlast: 1 },
    });
    return [...place.querySelectorAll("svg")].map(staff);
  } finally { place.remove(); }
}
