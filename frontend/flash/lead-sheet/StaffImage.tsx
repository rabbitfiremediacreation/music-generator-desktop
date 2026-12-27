import type { Staff } from "../../types";

/** A line of sheet music from the same shapes as in the PDF. */
export function StaffImage({ width, height, shapes, texts }: Staff) {
  return <svg className="staff" viewBox={`0 0 ${width} ${height}`} aria-hidden="true">
    {shapes.map(({ path, matrix }, index) => <path key={index} d={path} transform={`matrix(${matrix.join(" ")})`} />)}
    {texts.map(({ line, x, y, size, centred }, index) =>
      <text key={index} x={x} y={y} fontSize={size} textAnchor={centred ? "middle" : "start"}>{line.map(run => run.text).join("")}</text>)}
  </svg>;
}
