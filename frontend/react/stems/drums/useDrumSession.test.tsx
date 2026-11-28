// @vitest-environment happy-dom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { afterEach, expect, it, vi } from "vitest";
import type { DrumHit, DrumKit, DrumSession, PadSettings } from "../../../drums";
import { useDrumSession } from "./useDrumSession";

const invoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke, convertFileSrc: vi.fn() }));
afterEach(() => { cleanup(); vi.useRealTimers(); });

const pad: PadSettings = { sample: { builtin: "tr808-fischer/ch" }, tune: 0, decay: 1, gain_db: 0, pan: 0, velocity: 1, choke: false };
const kit: DrumKit = { id: "builtin-808-punch", name: "808 Punch", pads: [pad, pad, pad, pad] };
const hit = (pad: DrumHit["pad"], frame: number): DrumHit => ({ pad, frame, velocity: 1 });

function backend(saved: DrumSession | null, detections: DrumHit[][]) {
  invoke.mockReset().mockImplementation(async (command: string) => {
    if (command === "stem_drum_kits") return [kit];
    if (command === "stem_drum_session") return saved;
    if (command === "stem_drum_detect") return detections.shift();
    throw new Error(command);
  });
}

function wrapper({ children }: { children: ReactNode }) {
  return <QueryClientProvider client={new QueryClient()}>{children}</QueryClientProvider>;
}

const detectCalls = () => invoke.mock.calls.filter(([command]) => command === "stem_drum_detect");

it("starts a fresh session from the first kit and detects every lane", async () => {
  backend(null, [[hit("kick", 10), hit("snare", 20)]]);
  const { result } = renderHook(() => useDrumSession("project", "drums"), { wrapper });
  await waitFor(() => expect(result.current.session?.hits).toHaveLength(2));
  expect(result.current.editing).toBe(false);
  expect(result.current.detecting).toBe(false);
  expect(result.current.session).toMatchObject({ source_role: "drums", kit, blend: "replace" });
  expect(detectCalls()).toEqual([["stem_drum_detect", { id: "project", role: "drums", detection: { sensitivity: [50, 50, 50, 50] } }]]);
});

it("reopens a saved session without detecting again", async () => {
  const saved: DrumSession = {
    version: 1, source_role: "drums", blend: "layer", detection: { sensitivity: [40, 50, 60, 50] },
    hits: [hit("kick", 5)], kit, offset_ms: 2, output_db: -3,
  };
  backend(saved, []);
  const { result } = renderHook(() => useDrumSession("project", "layer_abc"), { wrapper });
  await waitFor(() => expect(result.current.session).toEqual(saved));
  expect(result.current.editing).toBe(true);
  expect(detectCalls()).toEqual([]);
});

it("re-detects only the lanes a sensitivity change affects, after the slider settles", async () => {
  backend(null, [[hit("kick", 10), hit("snare", 20)], [hit("kick", 11), hit("snare", 30), hit("closed_hat", 40)]]);
  const { result } = renderHook(() => useDrumSession("project", "drums"), { wrapper });
  await waitFor(() => expect(result.current.session?.hits).toHaveLength(2));
  act(() => result.current.update(session => ({ ...session, hits: [...session.hits, hit("kick", 99)] })));

  vi.useFakeTimers({ shouldAdvanceTime: true });
  act(() => result.current.setSensitivity("snare", 70));
  act(() => result.current.setSensitivity("snare", 80));
  expect(result.current.detecting).toBe(true);
  await act(async () => { await vi.advanceTimersByTimeAsync(500); });
  await waitFor(() => expect(result.current.detecting).toBe(false));

  expect(detectCalls()).toHaveLength(2);
  expect(detectCalls()[1][1].detection.sensitivity).toEqual([50, 80, 50, 50]);
  expect(result.current.session?.hits).toEqual([hit("kick", 10), hit("kick", 99), hit("snare", 30), hit("closed_hat", 40)]);
});
