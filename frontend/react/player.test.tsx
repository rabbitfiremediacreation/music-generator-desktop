// @vitest-environment happy-dom
import { readFileSync } from "node:fs";
import { URL as NodeURL } from "node:url";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { InlineSongPlayer, PlayerProvider, Player, usePlayer } from "./player";
import { I18nProvider } from "./i18n";
import { setTheme } from "../desktop-theme";
import { setLang } from "../i18n.js";
import { Deck } from "../mastering/deck";
import { FakeAudioContext, FakeOfflineAudioContext } from "../mastering/fake-audio";
import type { Song } from "../types";
const ipc = vi.hoisted(() => ({ songAudio: vi.fn() }));
vi.mock("../backend", () => ({ backend: ipc }));
const engine = { loadBlob: vi.fn(), play: vi.fn(), pause: vi.fn(), playPause: vi.fn(), destroy: vi.fn(), on: vi.fn(), setVolume: vi.fn(), getDuration: vi.fn(), getCurrentTime: vi.fn(), setOptions: vi.fn(), setTime: vi.fn(), isPlaying: vi.fn(), getDecodedData: vi.fn() };
const handlers = new Map<string,(error?: Error)=>void>();
const song = (id: string) => ({id,title:id,url:`asset:${id}`,caption:id,seed:1} as Song);
function Choices() { const player = usePlayer(); return <><button onClick={() => player.play(song("first"))}>first</button><button onClick={() => player.play(song("second"))}>second</button><button onClick={() => player.clear("first")}>delete first</button></>; }
beforeEach(() => {
  setLang("de");
  vi.resetAllMocks(); handlers.clear(); ipc.songAudio.mockImplementation(async () => new Uint8Array([82,73,70,70]).buffer);engine.getDuration.mockReturnValue(10);engine.getCurrentTime.mockReturnValue(0);
  engine.loadBlob.mockResolvedValue(undefined); engine.playPause.mockResolvedValue(undefined); engine.on.mockImplementation((name,callback)=>{handlers.set(name,callback);return()=>{};});
  Object.assign(window, { WaveSurfer: {create: () => engine} });
  vi.stubGlobal("ResizeObserver", class { observe() {} disconnect() {} });
  vi.stubGlobal("OfflineAudioContext", FakeOfflineAudioContext);
});

it.each([["X11; Linux x86_64", "WebAudio"], ["Macintosh", "MediaElement"], ["Windows NT", "MediaElement"]])(
  "selects the playback backend for %s", async (platform, backend) => {
    vi.spyOn(navigator, "userAgent", "get").mockReturnValue(`Mozilla/5.0 (${platform})`);
    const create = vi.spyOn(window.WaveSurfer, "create");
    try {
      render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
      fireEvent.click(screen.getByText("first"));
      await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
      expect(create).toHaveBeenCalledWith(expect.objectContaining({ backend }));
    } finally {
      vi.restoreAllMocks();
    }
  },
);

it.each([[5.6,"0:05"],[29.8,"0:29"]])("uses the whole-second audio clock for %s seconds through playback completion",async(seconds,clock)=>{
  engine.getDuration.mockReturnValue(seconds);
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(()=>expect(engine.play).toHaveBeenCalledOnce());
  act(()=>handlers.get("ready")?.());
  expect(screen.getByText(`0:00 / ${clock}`)).toBeTruthy();
  engine.getCurrentTime.mockReturnValue(seconds);
  act(()=>{handlers.get("timeupdate")?.();handlers.get("finish")?.();});
  expect(screen.getByText(`${clock} / ${clock}`)).toBeTruthy();
});
afterEach(() => { cleanup(); localStorage.clear(); delete document.documentElement.dataset.theme; vi.unstubAllGlobals(); });

it("cues the dialog song without autoplay and returns the same playing transport to the studio", async () => {
  const first = song("first");
  const view = (open: boolean) => <I18nProvider><PlayerProvider>
    {open && <InlineSongPlayer song={first} />}<Player />
  </PlayerProvider></I18nProvider>;
  const rendered = render(view(true));
  const footer = document.querySelector(".inline-song-player #player");
  expect(footer?.querySelector("#pTitle")?.textContent).toBe("first");
  await waitFor(() => expect(engine.setTime).toHaveBeenCalledWith(0));
  expect(engine.play).not.toHaveBeenCalled();
  fireEvent.click(document.querySelector("#playBtn")!);
  expect(engine.playPause).toHaveBeenCalledOnce();
  rendered.rerender(view(false));
  expect(document.querySelector(".player-home #player")).toBe(footer);
  expect(engine.loadBlob).toHaveBeenCalledOnce();
  expect(engine.destroy).not.toHaveBeenCalled();
});

it("hands an unmastered song to the live deck at the same place and keeps playing on exit", async () => {
  vi.stubGlobal("AudioContext", FakeAudioContext);
  const first = song("first"), onDeck = vi.fn();
  const view = (open: boolean) => <I18nProvider><PlayerProvider>
    <Choices />{open && <InlineSongPlayer song={first} onDeck={onDeck} />}<Player />
  </PlayerProvider></I18nProvider>;
  const rendered = render(view(false));
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  engine.getCurrentTime.mockReturnValue(7.5);
  engine.isPlaying.mockReturnValue(true);
  rendered.rerender(view(true));
  await waitFor(() => expect(onDeck).toHaveBeenCalledWith(expect.any(Deck)));
  expect(engine.setTime).toHaveBeenLastCalledWith(7.5);
  expect(engine.play).toHaveBeenCalledTimes(2);
  rendered.rerender(view(false));
  expect(onDeck).toHaveBeenLastCalledWith(null);
  expect(engine.play).toHaveBeenCalledTimes(2);
  expect(FakeAudioContext.latest.close).not.toHaveBeenCalled();
  expect(ipc.songAudio).toHaveBeenCalledTimes(2);
});

it("can monitor a song before its first master without playing it on open", async () => {
  vi.stubGlobal("AudioContext", FakeAudioContext);
  const first = song("first"), onDeck = vi.fn();
  const view = (title: string) => <I18nProvider><PlayerProvider>
    <InlineSongPlayer song={{ ...first, title }} onDeck={onDeck} /><Player />
  </PlayerProvider></I18nProvider>;
  const rendered = render(view("Demo"));
  await waitFor(() => expect(onDeck).toHaveBeenCalledWith(expect.any(Deck)));
  expect(engine.setTime).toHaveBeenLastCalledWith(0);
  rendered.rerender(view("Title changed"));
  expect(onDeck).toHaveBeenCalledOnce();
  expect(ipc.songAudio).toHaveBeenCalledOnce();
  expect(engine.play).not.toHaveBeenCalled();
});

it("recolors an active waveform without reloading or interrupting audio", async () => {
  const style = document.createElement("style");
  style.textContent = readFileSync(new NodeURL("./themes.css", import.meta.url), "utf8");
  document.head.append(style);
  try {
    render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
    fireEvent.click(screen.getByText("first"));
    await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
    act(() => setTheme("green"));
    expect(engine.setOptions).toHaveBeenCalledWith({ waveColor: "#a5c1ac", progressColor: "#c4d98a" });
    expect(engine.loadBlob).toHaveBeenCalledOnce();
    expect(engine.pause).not.toHaveBeenCalled();
    expect(engine.destroy).not.toHaveBeenCalled();
    cleanup();
    act(() => setTheme("classic"));
    expect(engine.setOptions).toHaveBeenCalledOnce();
  } finally {
    style.remove();
  }
});

it.each(["play", "pause"])("leaves Space on a focused summary to the browser after %s", async event => {
  render(<I18nProvider><PlayerProvider><Choices/><details><summary>Erweitert</summary></details><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  act(() => handlers.get(event)?.());

  const summary = screen.getByText("Erweitert");
  summary.focus();
  expect(document.activeElement).toBe(summary);
  expect(fireEvent.keyDown(summary, { key: " ", code: "Space" })).toBe(true);
  expect(engine.playPause).not.toHaveBeenCalled();
});

it("toggles playback on Space with neutral focus and names the next action", async () => {
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());

  const playerButton = screen.getByRole("button", { name: "Abspielen" });
  act(() => handlers.get("play")?.());
  expect(screen.getByRole("button", { name: "Pausieren" })).toBe(playerButton);

  engine.playPause.mockImplementationOnce(async () => handlers.get("pause")?.());
  expect(document.activeElement).toBe(document.body);
  expect(fireEvent.keyDown(document.body, { key: " ", code: "Space" })).toBe(false);
  expect(engine.playPause).toHaveBeenCalledOnce();
  expect(screen.getByRole("button", { name: "Abspielen" })).toBe(playerButton);

  engine.playPause.mockImplementationOnce(async () => handlers.get("play")?.());
  fireEvent.keyDown(document.body, { key: " ", code: "Space" });
  expect(engine.playPause).toHaveBeenCalledTimes(2);
  expect(screen.getByRole("button", { name: "Pausieren" })).toBe(playerButton);

  act(() => handlers.get("finish")?.());
  expect(screen.getByRole("button", { name: "Abspielen" })).toBe(playerButton);
});

it("pauses the library for the mixer and ignores Space and pending media loads there", async () => {
  let loaded!: () => void;
  engine.loadBlob.mockImplementationOnce(() => new Promise<void>(resolve => { loaded = resolve; }));
  const player = (mixerOpen: boolean) => <I18nProvider><PlayerProvider><Choices/><Player mixerOpen={mixerOpen}/></PlayerProvider></I18nProvider>;
  const view = render(player(false));
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.loadBlob).toHaveBeenCalledOnce());
  view.rerender(player(true));
  expect(engine.pause).toHaveBeenCalledOnce();
  await act(async () => loaded());
  expect(engine.play).not.toHaveBeenCalled();
  fireEvent.keyDown(document.body, { key: " ", code: "Space" });
  expect(engine.playPause).not.toHaveBeenCalled();
});

it.each(["{}","42",'"bad"'])("tolerates corrupted saved player preferences %s",async(value)=>{
  localStorage.setItem("played",value);localStorage.setItem("volume",value);
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(()=>expect(engine.loadBlob).toHaveBeenCalled());
  expect((document.getElementById("volRange") as HTMLInputElement).value).toBe("100");
});
it("only plays the latest requested song and releases audio resources", async () => {
  let finish!: () => void;
  engine.loadBlob.mockImplementationOnce(() => new Promise<void>(resolve => {finish = resolve;}));
  const view = render(<I18nProvider><PlayerProvider><Choices /><Player /></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledWith("first", false));
  await waitFor(() => expect(engine.loadBlob).toHaveBeenCalledOnce());
  fireEvent.click(screen.getByText("second"));
  await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledWith("second", false));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  await act(async () => {finish();});
  expect(engine.play).toHaveBeenCalledOnce();
  expect(engine.pause).toHaveBeenCalled();
  view.unmount(); expect(engine.destroy).toHaveBeenCalledTimes(2);
});

it("clears a deleted song, cancels its pending load and releases the waveform",async()=>{
  let finish!:()=>void;
  engine.loadBlob.mockImplementationOnce(()=>new Promise<void>(resolve=>{finish=resolve;}));
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(()=>expect(ipc.songAudio).toHaveBeenCalledWith("first", false));
  fireEvent.click(screen.getByText("delete first"));
  expect(document.querySelector<HTMLElement>("#player")!.hidden).toBe(true);
  expect(document.querySelector("#pTitle")!.textContent).toBe("");
  expect(engine.pause).toHaveBeenCalled();expect(engine.destroy).toHaveBeenCalledOnce();
  await act(async()=>finish());expect(engine.play).not.toHaveBeenCalled();
});
it("keeps the current song when a different song is deleted",async()=>{
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("second"));
  await waitFor(()=>expect(engine.play).toHaveBeenCalledOnce());
  fireEvent.click(screen.getByText("delete first"));
  expect(document.querySelector<HTMLElement>("#player")!.hidden).toBe(false);
  expect(document.querySelector("#pTitle")!.textContent).toBe("second");
  expect(engine.destroy).not.toHaveBeenCalled();
});

it("loads binary audio without depending on an asset URL", async () => {
  const bytes = new Uint8Array([0, 128, 255, 1]);
  ipc.songAudio.mockResolvedValue(bytes.slice().buffer);
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  const blob = engine.loadBlob.mock.calls[0][0] as Blob;
  expect(new Uint8Array(await blob.arrayBuffer())).toEqual(bytes);
  expect(ipc.songAudio).toHaveBeenCalledWith("first", false);
});

it("plays a song whose blob is too large to be read at once", async () => {
  const read = vi.spyOn(Blob.prototype, "arrayBuffer").mockRejectedValue(new DOMException("The I/O read operation failed.", "NotReadableError"));
  // WaveSurfer reads the blob itself unless it receives the decoded channels.
  engine.loadBlob.mockImplementation(async (blob: Blob, channels?: Float32Array[]) => { if (!channels?.length) await blob.arrayBuffer(); });
  try {
    render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
    fireEvent.click(screen.getByText("first"));
    await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
    expect(screen.queryByRole("alert")).toBeNull();
  } finally { read.mockRestore(); }
});

it("ignores audio reads that finish after another song is selected", async () => {
  let finish!: (bytes: ArrayBuffer) => void;
  ipc.songAudio.mockImplementationOnce(() => new Promise<ArrayBuffer>(resolve => {finish = resolve;}));
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  fireEvent.click(screen.getByText("second"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  await act(async () => finish(new ArrayBuffer(4)));
  expect(engine.loadBlob).toHaveBeenCalledOnce();
  expect(engine.play).toHaveBeenCalledOnce();
});

it.each(["read", "decode", "play", "media"])("shows %s failures and retries the same song", async source => {
  if (source === "read") ipc.songAudio.mockRejectedValueOnce(new Error("Audio unavailable"));
  if (source === "decode") engine.loadBlob.mockRejectedValueOnce(new Error("Audio unavailable"));
  if (source === "play") engine.play.mockRejectedValueOnce(new Error("Audio unavailable"));
  let finish!: () => void;
  if (source === "media") engine.loadBlob.mockImplementationOnce(() => new Promise<void>(resolve => {finish = resolve;}));
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  if (source === "media") {
    await waitFor(() => expect(engine.loadBlob).toHaveBeenCalledOnce());
    act(() => {handlers.get("play")?.(); handlers.get("error")?.(new Error("Audio unavailable"));});
  }
  expect((await screen.findByRole("alert")).textContent).toContain("Audio unavailable");
  expect(document.querySelector("#playBtn")!.textContent).toBe("▶");
  expect(engine.pause).toHaveBeenCalled();
  fireEvent.click(document.querySelector("#playBtn")!);
  await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledTimes(2));
  await waitFor(() => expect(engine.play).toHaveBeenCalledTimes(source === "play" ? 2 : 1));
  expect(screen.queryByRole("alert")).toBeNull();
  if (source === "media") {
    await act(async () => finish());
    expect(engine.play).toHaveBeenCalledOnce();
  }
});

it("does not play an empty player while the selected song is still loading", async () => {
  ipc.songAudio.mockReturnValue(new Promise(() => {}));
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  fireEvent.click(document.querySelector("#playBtn")!);
  fireEvent.keyDown(document.body, {code: "Space"});
  expect(ipc.songAudio).toHaveBeenCalledOnce();
  expect(engine.playPause).not.toHaveBeenCalled();
  expect(engine.play).not.toHaveBeenCalled();
});

it("ignores an earlier song's error after a new song is selected", async () => {
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  const oldError = handlers.get("error")!;
  fireEvent.click(screen.getByText("second"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledTimes(2));
  act(() => oldError(new Error("Stale failure")));
  expect(screen.queryByRole("alert")).toBeNull();
  expect(document.querySelector("#pTitle")!.textContent).toBe("second");
});

it("retains volume when switching songs and retries after a toggle fails", async () => {
  engine.playPause.mockRejectedValueOnce(new Error("Playback unavailable"));
  render(<I18nProvider><PlayerProvider><Choices/><Player/></PlayerProvider></I18nProvider>);
  fireEvent.click(screen.getByText("first"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledOnce());
  fireEvent.change(document.querySelector("#volRange")!, {target:{value:"25"}});
  fireEvent.click(screen.getByText("second"));
  await waitFor(() => expect(engine.play).toHaveBeenCalledTimes(2));
  expect(engine.setVolume).toHaveBeenLastCalledWith(.25);
  fireEvent.click(document.querySelector("#playBtn")!);
  expect((await screen.findByRole("alert")).textContent).toContain("Playback unavailable");
  fireEvent.click(document.querySelector("#playBtn")!);
  await waitFor(() => expect(ipc.songAudio).toHaveBeenCalledTimes(3));
  await waitFor(() => expect(engine.play).toHaveBeenCalledTimes(3));
  expect(screen.queryByRole("alert")).toBeNull();
});
