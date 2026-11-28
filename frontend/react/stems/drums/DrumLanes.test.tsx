// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import type { DrumHit } from "../../../drums";
import { setLang, t } from "../../../i18n.js";
import { DrumLanes } from "./DrumLanes";

const view = { first: 0, span: 1000 };
const box = { left: 0, top: 0, width: 1000, height: 400, right: 1000, bottom: 400, x: 0, y: 0, toJSON: () => ({}) };
const snareRow = 250;

beforeEach(() => {
  setLang("en");
  vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue(box as DOMRect);
});
afterEach(() => { cleanup(); vi.restoreAllMocks(); });

function lanes(hits: DrumHit[]) {
  const onChange = vi.fn();
  render(<DrumLanes hits={hits} view={view} frames={5000} disabled={false} onChange={onChange} />);
  return { onChange, surface: screen.getByRole("group", { name: new RegExp(t("drum_lanes")) }) };
}

const press = (target: Element, clientX: number, clientY: number) =>
  fireEvent.pointerDown(target, { clientX, clientY, button: 0, isPrimary: true, pointerId: 1 });

it("adds a hit with medium-loud velocity where the lane is empty", () => {
  const { onChange, surface } = lanes([]);
  press(surface, 400, snareRow);
  expect(onChange).toHaveBeenCalledWith([{ pad: "snare", frame: 400, velocity: .8 }]);
});

it("removes a hit on a click without movement", () => {
  const { onChange, surface } = lanes([{ pad: "snare", frame: 402, velocity: 1 }]);
  press(surface, 400, snareRow);
  fireEvent.pointerUp(surface, { clientX: 400, clientY: snareRow, isPrimary: true, pointerId: 1 });
  expect(onChange).toHaveBeenCalledExactlyOnceWith([]);
});

it("drags a hit to another time and lane", () => {
  const { onChange, surface } = lanes([{ pad: "snare", frame: 400, velocity: 1 }]);
  press(surface, 400, snareRow);
  fireEvent.pointerMove(surface, { clientX: 450, clientY: 350, isPrimary: true, pointerId: 1 });
  fireEvent.pointerUp(surface, { clientX: 450, clientY: 350, isPrimary: true, pointerId: 1 });
  expect(onChange).toHaveBeenCalledExactlyOnceWith([{ pad: "kick", frame: 450, velocity: 1 }]);
});

it("changes velocity with the wheel over a hit", () => {
  const { onChange, surface } = lanes([{ pad: "snare", frame: 400, velocity: .5 }]);
  // happy-dom's WheelEvent ignores pointer coordinates in its init dictionary.
  const event = new WheelEvent("wheel", { deltaY: -100, cancelable: true });
  Object.defineProperties(event, { clientX: { value: 401 }, clientY: { value: snareRow } });
  fireEvent(surface, event);
  expect(event.defaultPrevented).toBe(true);
  expect(onChange).toHaveBeenCalledExactlyOnceWith([{ pad: "snare", frame: 400, velocity: .55 }]);
});
