// @vitest-environment happy-dom
import { StrictMode } from "react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider, useQuery } from "@tanstack/react-query";
import { curvesQuery } from "../mastering/curves";
import { createAppQueryClient } from "./data";
import { EventBridge } from "./events";

const mocks = vi.hoisted(() => ({ listen: vi.fn(), invoke: vi.fn() }));
vi.mock("@tauri-apps/api/event", () => ({ listen: mocks.listen }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: mocks.invoke, convertFileSrc: (path: string) => path }));
const callbacks = new Map<string, (event: {payload: unknown}) => void>();
const stops: ReturnType<typeof vi.fn>[] = [];
beforeEach(() => {
  callbacks.clear(); stops.length = 0;
  mocks.listen.mockReset().mockImplementation(async (name, callback) => {
    callbacks.set(name, callback); const off = vi.fn(); stops.push(off); return off;
  });
});
afterEach(cleanup);

function Snapshot() {
  const songs = useQuery({ queryKey: ["songs", {}], queryFn: async () => (await mocks.invoke("list_songs")) as string[] });
  const progress = useQuery<Record<string, {sequence:number}>>({ queryKey: ["generation-progress"], queryFn: async () => ({}), enabled: false });
  return <><div>{songs.data?.join(",")}</div><output>{progress.data?.one?.sequence}</output></>;
}

it("registers before the snapshot and refreshes an event received during the initial read", async () => {
  let finish!: (value: string[]) => void;
  mocks.invoke.mockReset().mockImplementationOnce(() => new Promise(resolve => { finish = resolve; })).mockResolvedValue(["new song"]);
  const client = createAppQueryClient();
  client.setQueryData(["stem-mixes", "project"], []);
  render(<QueryClientProvider client={client}><EventBridge><Snapshot /></EventBridge></QueryClientProvider>);
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledOnce());
  expect(callbacks.has("library-changed")).toBe(true);
  act(() => { callbacks.get("library-changed")!({payload:null}); });
  await new Promise(resolve => setTimeout(resolve, 120));
  await act(async () => { finish(["old song"]); });
  await screen.findByText("new song");
  expect(client.getQueryState(["stem-mixes", "project"])?.isInvalidated).toBe(true);
});

it("refreshes the local model runs when a song finishes", async () => {
  mocks.invoke.mockResolvedValue([]);
  const client = createAppQueryClient();
  client.setQueryData(["model-runs"], []);
  render(<QueryClientProvider client={client}><EventBridge><Snapshot /></EventBridge></QueryClientProvider>);
  await waitFor(() => expect(callbacks.has("library-changed")).toBe(true));
  act(() => { callbacks.get("library-changed")!({payload:null}); });
  expect(client.getQueryState(["model-runs"])?.isInvalidated).toBe(true);
});

it("ignores stale progress and cleans every subscription under StrictMode", async () => {
  mocks.invoke.mockResolvedValue([]);
  const client = createAppQueryClient();
  const view = render(<StrictMode><QueryClientProvider client={client}><EventBridge><Snapshot /></EventBridge></QueryClientProvider></StrictMode>);
  await waitFor(() => expect(callbacks.has("generation-progress")).toBe(true));
  await act(async () => {
    callbacks.get("generation-progress")!({payload:{job_id:"one",sequence:9}});
    callbacks.get("generation-progress")!({payload:{job_id:"one",sequence:2}});
  });
  await screen.findByText("9");
  view.unmount();
  await waitFor(() => expect(stops.every(off => off.mock.calls.length === 1)).toBe(true));
});

it("asks for proposals again when master tracks change, without refreshing the library", async () => {
  mocks.invoke.mockReset().mockResolvedValue([]);
  const client = createAppQueryClient();
  client.setQueryData(["master-proposal", "song"], {});
  client.setQueryData(["master-tracks", "song"], true);
  render(<QueryClientProvider client={client}><EventBridge><Snapshot /></EventBridge></QueryClientProvider>);
  await waitFor(() => expect(callbacks.has("master-tracks-changed")).toBe(true));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledOnce());
  act(() => { callbacks.get("master-tracks-changed")!({payload:null}); });
  expect(client.getQueryState(["master-proposal", "song"])?.isInvalidated).toBe(true);
  expect(client.getQueryState(["master-tracks", "song"])?.isInvalidated).toBe(true);
  expect(client.getQueryState(["songs", {}])?.isInvalidated).toBe(false);
});

it("asks for the own curves again when an agent changed them, without refreshing the library", async () => {
  mocks.invoke.mockReset().mockResolvedValue([]);
  const client = createAppQueryClient();
  client.setQueryData(curvesQuery().queryKey, []);
  render(<QueryClientProvider client={client}><EventBridge><Snapshot /></EventBridge></QueryClientProvider>);
  await waitFor(() => expect(callbacks.has("master-curves-changed")).toBe(true));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledOnce());
  act(() => { callbacks.get("master-curves-changed")!({payload:null}); });
  expect(client.getQueryState(curvesQuery().queryKey)?.isInvalidated).toBe(true);
  expect(client.getQueryState(["songs", {}])?.isInvalidated).toBe(false);
});

/** The names of the own curves as an open master dialog asks for them. */
function Curves() {
  return <p>{useQuery(curvesQuery()).data?.map(curve => curve.name).join(",")}</p>;
}

it("drops a first list of own curves that an agent changed under", async () => {
  const finish: ((curves: { id: string; name: string }[]) => void)[] = [];
  mocks.invoke.mockReset().mockImplementation(() => new Promise(resolve => { finish.push(resolve); }));
  render(<QueryClientProvider client={createAppQueryClient()}><EventBridge><Curves /></EventBridge></QueryClientProvider>);
  await waitFor(() => expect(finish).toHaveLength(1));
  await waitFor(() => expect(callbacks.has("master-curves-changed")).toBe(true));
  await act(async () => callbacks.get("master-curves-changed")!({ payload: null }));
  await act(async () => { finish[0]([{ id: "curve", name: "Old" }]); await shown(); });
  expect(screen.queryByText("Old")).toBeNull();
  await waitFor(() => expect(finish).toHaveLength(2));
  await act(async () => { finish[1]([{ id: "curve", name: "New" }]); await shown(); });
  await screen.findByText("New");
});

/** The proposal as the open or closed section of the master dialog asks for it. */
function Proposal({ open }: { open: boolean }) {
  const proposal = useQuery({ queryKey: ["master-proposal", "song"], queryFn: () => mocks.invoke("propose_master") as Promise<string>, enabled: open, staleTime: 0 });
  return <p>{open && !proposal.isFetching ? proposal.data : "measuring"}</p>;
}

/** React Query tells the page about a result in a later task. */
const shown = () => new Promise(resolve => setTimeout(resolve, 10));

/** Show the open section. Every measurement runs until the test finishes it, in the order they were asked for. */
async function measuring() {
  const finish: ((proposal: string) => void)[] = [];
  mocks.invoke.mockReset().mockImplementation(() => new Promise(resolve => { finish.push(resolve); }));
  const client = createAppQueryClient();
  const section = (open: boolean) => <QueryClientProvider client={client}><EventBridge><Proposal open={open} /></EventBridge></QueryClientProvider>;
  const view = render(section(true));
  await waitFor(() => expect(finish).toHaveLength(1));
  await waitFor(() => expect(callbacks.has("master-tracks-changed")).toBe(true));
  return {
    finish: (index: number, proposal: string) => act(async () => { finish[index](proposal); await shown(); }),
    change: () => act(async () => callbacks.get("master-tracks-changed")!({ payload: null })),
    show: (open: boolean) => act(async () => view.rerender(section(open))),
  };
}

it("drops a first measurement that master tracks changed under", async () => {
  const { finish, change } = await measuring();
  await change();
  await finish(0, "old tracks");
  expect(screen.queryByText("old tracks")).toBeNull();
  await finish(1, "new tracks");
  await screen.findByText("new tracks");
});

it("drops a measurement that master tracks changed under while the section was closed", async () => {
  const { finish, change, show } = await measuring();
  await finish(0, "first tracks");
  await change();
  await show(false);
  await change();
  await show(true);
  await finish(1, "old tracks");
  expect(screen.queryByText(/tracks/)).toBeNull();
  await finish(2, "new tracks");
  await screen.findByText("new tracks");
});
