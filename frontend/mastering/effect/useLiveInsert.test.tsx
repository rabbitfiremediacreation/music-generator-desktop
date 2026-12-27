// @vitest-environment happy-dom
import { QueryClientProvider } from "@tanstack/react-query";
import { act, cleanup, renderHook, waitFor } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { backend } from "../../backend";
import { createAppQueryClient } from "../../react/data";
import { setupFixture } from "../../react/setup/fixtures";
import type { Deck } from "../deck";
import { insertApi } from "./api";
import type { MasterEffect } from "./types";
import { useLiveInsert } from "./useLiveInsert";

const tape: MasterEffect = { bundle: "/demo/Tape.vst3", class_id: "AB", name: "Tape", vendor: "Demo", state: "stored" };
const deck = { context: { sampleRate: 48000 } } as Deck;

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

async function fixture() {
  const client = createAppQueryClient();
  vi.spyOn(backend, "settings").mockResolvedValue({ ...setupFixture.settings, labs_vst3: true });
  const start = vi.spyOn(insertApi, "start").mockImplementation(() => new Promise(() => {}));
  const stop = vi.spyOn(insertApi, "stop").mockResolvedValue(undefined);
  const editor = vi.spyOn(insertApi, "window").mockResolvedValue(undefined);
  const settings = vi.spyOn(insertApi, "settings").mockResolvedValue("latest");
  const { result, unmount } = renderHook(() => {
    const [effect, pick] = useState<MasterEffect | null | undefined>(tape);
    const insert = useLiveInsert("song", deck, { effect: effect ?? null, pick, ready: true, error: null }, false);
    return { insert, effect, pick };
  }, { wrapper: ({ children }) => <QueryClientProvider client={client}>{children}</QueryClientProvider> });
  await waitFor(() => expect(result.current.insert.available).toBe(true));
  return { result, start, stop, editor, settings, unmount };
}

it("waits for a click on a stored effect and keeps one running instance for edits and snapshots", async () => {
  const { result, start, stop, editor, settings, unmount } = await fixture();
  expect(start).not.toHaveBeenCalled();
  act(() => result.current.insert.windowAction());
  expect(result.current.insert.loading).toBe(true);
  const [song, plugin, rate, request, report] = start.mock.calls[0];
  expect([song, plugin, rate]).toEqual(["song", tape, 48000]);
  act(() => report({ ready: 1234 }));
  expect(editor).toHaveBeenCalledWith(request, true);
  act(() => report("opened"));
  const route = result.current.insert.route;
  act(() => report({ settings: "changed" }));
  expect(result.current.effect?.state).toBe("changed");
  expect(result.current.insert.route).toBe(route);
  expect(start).toHaveBeenCalledOnce();
  await act(async () => {
    expect(await result.current.insert.snapshot()).toEqual({ ...tape, state: "latest" });
  });
  expect(settings).toHaveBeenCalledWith(request);
  act(() => result.current.insert.windowAction());
  expect(editor).toHaveBeenCalledWith(request, false);
  act(() => report("closed"));
  expect(result.current.insert.route).toBe(route);
  act(() => report({ ready: 4096 }));
  expect(result.current.insert.route?.latency).toBe(4096);
  expect(stop).not.toHaveBeenCalled();
  unmount();
  expect(stop).toHaveBeenCalledExactlyOnceWith(request);
});

it("takes the current state into the rendered comparison and ignores a retired host", async () => {
  const { result, start, stop } = await fixture();
  act(() => result.current.insert.activate(tape));
  const [, , , request, report] = start.mock.calls[0];
  act(() => report({ ready: 0 }));
  await act(async () => result.current.insert.toggle());
  expect(result.current.insert.live).toBe(false);
  expect(stop).toHaveBeenCalledWith(request);
  act(() => report({ settings: "obsolete" }));
  expect(result.current.effect?.state).toBe("latest");
  await act(async () => result.current.insert.toggle());
  expect(start.mock.calls[1][1].state).toBe("latest");
  expect(start.mock.calls[1][3]).toBeGreaterThan(request);
});

it("drops a failed route and keeps the last reported settings available for a retry", async () => {
  const { result, start, stop } = await fixture();
  act(() => result.current.insert.activate(tape));
  const [, , , request, report] = start.mock.calls[0];
  act(() => { report({ ready: 0 }); report({ settings: "safe" }); });
  const failure = new Error("effect_crashed");
  act(() => result.current.insert.route!.fail(failure));
  expect(result.current.insert.error).toBe(failure);
  expect(result.current.insert.route).toBeUndefined();
  expect(result.current.effect?.state).toBe("safe");
  expect(stop).toHaveBeenCalledWith(request);
  act(() => result.current.insert.activate(tape));
  expect(start.mock.calls[1][1].state).toBe("safe");
});
