// @vitest-environment happy-dom
import { act, renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { useDebounced } from "./useDebounced";

afterEach(() => { vi.useRealTimers(); });

it("follows a value only after it stayed unchanged for the delay", () => {
  vi.useFakeTimers();
  const view = renderHook(({ value }) => useDebounced(value, 300), { initialProps: { value: 1 } });
  view.rerender({ value: 2 });
  act(() => { vi.advanceTimersByTime(200); });
  view.rerender({ value: 3 });
  act(() => { vi.advanceTimersByTime(200); });
  expect(view.result.current).toBe(1);
  act(() => { vi.advanceTimersByTime(100); });
  expect(view.result.current).toBe(3);
});
