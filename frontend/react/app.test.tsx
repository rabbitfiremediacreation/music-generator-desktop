// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { act, cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { createMemoryHistory } from "@tanstack/react-router";
import { DesktopApp, createAppRouter } from "./app";
import { createAppQueryClient, settingsQuery } from "./data";
import { catalogWithFlash, turbo } from "./models/model-fixtures";
import { flashSong } from "../flash/test-support";
import { FakeOfflineAudioContext } from "../mastering/fake-audio";
import { measuredBackend, setupFixture, standard } from "./setup/fixtures";
import { setLang, t } from "../i18n.js";
import source from "../../models/catalog.json";
import type { JobProgress, PhoneAccess, QueuedDownload, Song, WorkJob } from "../types";
import { restoreTitlebarDesign } from "../titlebar-design";
import type { StemJob } from "../stems";
const mocks = vi.hoisted(()=>({invoke:vi.fn(),listen:vi.fn(),close:vi.fn(),confirm:vi.fn(),minimize:vi.fn(),maximize:vi.fn()}));
vi.mock("@tauri-apps/api/core",()=>({invoke:mocks.invoke,convertFileSrc:(path:string)=>path}));
vi.mock("@tauri-apps/api/event",()=>({listen:mocks.listen}));
vi.mock("@tauri-apps/api/window",()=>({getCurrentWindow:()=>({onCloseRequested:mocks.close,minimize:mocks.minimize,toggleMaximize:mocks.maximize})}));
vi.mock("@tauri-apps/plugin-dialog",()=>({confirm:mocks.confirm,open:vi.fn(),save:vi.fn()}));
vi.mock("@tauri-apps/plugin-opener",()=>({openUrl:vi.fn()}));
let firstRun=true;
let phoneAccess:PhoneAccess;
beforeEach(()=>{
  vi.resetAllMocks();setLang("en");firstRun=true;
  phoneAccess={enabled:false,port:8767,token:"",addresses:["http://studio.local:8767"],web_addresses:["https://studio.local:8768/mobile/"]};
  mocks.listen.mockResolvedValue(()=>{});mocks.close.mockResolvedValue(()=>{});
  mocks.invoke.mockImplementation(async(name,args)=>{
    if(name==="read_song_audio")return new ArrayBuffer(8);
    if(name==="bootstrap")return {...setupFixture,needs_setup:firstRun};
    if(name==="get_settings")return {...setupFixture.settings,recommended_profiles:[standard]};
    if(name==="generation_policy")return {backend:"cpu",cpu_iteration_behavior:"ask",recommended_steps:30,defaults:{duration:90,bpm:0,inference_steps:30,lm_temperature:1.2,variants:2}};
    if(name==="get_generation_form_preferences")return {duration:90,bpm:0,inference_steps:30,lm_temperature:1.2,variants:2};
    if(name==="setup_estimate")return {missing_bytes:0,free_bytes:1000000};
    if(name==="setup_models")return {ok:true,mode:"single",backend_status:measuredBackend};
    if(name==="discover_hugging_face_models")return {candidates:[],unavailable_repositories:[]};
    if(name==="hugging_face_token_status")return false;
    if(name==="model_catalog")return {...source,selection:standard,expert_mode:false,recommended_profiles:[standard],hardware:setupFixture.hardware,free_bytes:null,models_dir:"/models",busy:false,title_model:{...setupFixture.title_model,verified:true,present:true,partial_bytes:0},models:source.models.map(model=>({...model,verified:true,present:true,partial_bytes:0}))};
    if(name==="list_song_page")return {songs:[],total:0};
    if(name==="list_folders")return {folders:[],all:0,none:0};
    if(name==="queue")return {running:[],queued:0,active:false,progress:null,library:{count:0,bytes:0}};
    if(name==="work_queue")return {jobs:[],progress:null,downloads:[],download_limit:4};
    if(name==="completed_work")return {jobs:[],next_offset:null};
    if(name==="health")return {ok:true};
    if(name==="phone_access_status")return {...phoneAccess};
    if(name==="set_phone_access"){
      phoneAccess={...phoneAccess,enabled:args.enabled??phoneAccess.enabled,token:"phone-key"};
      return {...phoneAccess};
    }
  });
});
afterEach(()=>{cleanup();vi.unstubAllGlobals();vi.restoreAllMocks();localStorage.removeItem("desktop_titlebar_design");restoreTitlebarDesign();});
async function mount(path="/"){
  const client=createAppQueryClient(),router=createAppRouter(client,createMemoryHistory({initialEntries:[path]}));
  await act(async()=>{
    render(<DesktopApp client={client} router={router}/>);
    await router.load();
  });
  return router;
}

it("recovers a failed Mix render while keeping the window controls and Creator draft available", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  let broken = true;
  mocks.invoke.mockImplementation((name, args) => name === "stem_jobs"
    ? Promise.resolve(broken ? [{ id: "broken", request: null }] : [])
    : invoke(name, args));
  vi.spyOn(console, "error").mockImplementation(() => {});
  await mount();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("startup_complete", { attempt: 1 }));
  fireEvent.change(screen.getByRole("textbox", { name: t("title") }), { target: { value: "Keep this draft" } });
  const navigation = within(screen.getByRole("navigation", { name: "Workspace" }));
  fireEvent.click(navigation.getByRole("button", { name: t("workspace_mix") }));

  const failure = await screen.findByRole("alert");
  const titlebar = screen.getByRole("navigation", { name: "Music Generator" });
  fireEvent.click(within(titlebar).getByRole("button", { name: t("desktop_minimize") }));
  fireEvent.click(within(titlebar).getByRole("button", { name: t("desktop_maximize") }));
  expect(mocks.minimize).toHaveBeenCalledOnce();
  expect(mocks.maximize).toHaveBeenCalledOnce();
  expect(document.querySelector(".titlebar [data-tauri-drag-region]")).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("runtime_error", { area: "mixer", error: expect.any(String) });
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());
  fireEvent.click(within(titlebar).getByRole("button", { name: t("desktop_close") }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("exit_app", undefined));

  broken = false;
  fireEvent.click(within(failure).getByRole("button", { name: t("retry") }));
  await screen.findByText(t("stem_empty_projects"));
  fireEvent.click(navigation.getByRole("button", { name: t("workspace_create") }));
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: t("title") }).value).toBe("Keep this draft");
});

it("keeps the Creator and workspace navigation usable when a library search fails to render", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((name, args) => name === "list_song_page" && args.filter.q === "broken"
    ? Promise.resolve({ songs: [{ id: "broken", status: "done", params: null }], total: 1 })
    : invoke(name, args));
  vi.spyOn(console, "error").mockImplementation(() => {});
  await mount();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("startup_complete", { attempt: 1 }));
  fireEvent.change(screen.getByRole("searchbox", { name: t("search") }), { target: { value: "broken" } });

  const failure = await screen.findByRole("alert");
  expect(screen.getByRole("navigation", { name: "Music Generator" })).toBeTruthy();
  expect(screen.getByRole("button", { name: t("workspace_remix") })).toBeTruthy();
  const prompt = screen.getByRole<HTMLTextAreaElement>("textbox", { name: t("prompt") });
  fireEvent.change(prompt, { target: { value: "Keep writing" } });
  expect(mocks.invoke).toHaveBeenCalledWith("runtime_error", { area: "library", error: expect.any(String) });
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());

  fireEvent.click(within(failure).getByRole("button", { name: t("retry") }));
  await screen.findByRole("searchbox", { name: t("search") });
  expect(prompt.value).toBe("Keep writing");
});

it("recovers from a settings render failure without leaving the workspace blocked by a modal", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  let broken = true;
  const access = { ...phoneAccess, get web_addresses() {
    if (broken) throw new Error("Settings render failed");
    return phoneAccess.web_addresses;
  } };
  mocks.invoke.mockImplementation((name, args) => name === "phone_access_status" ? Promise.resolve(access) : invoke(name, args));
  vi.spyOn(console, "error").mockImplementation(() => {});
  await mount();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("startup_complete", { attempt: 1 }));
  fireEvent.click(screen.getByRole("button", { name: t("settings_title") }));

  const failure = await screen.findByRole("alert");
  expect(failure.textContent).toContain("Settings render failed");
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: t("title") }).disabled).toBe(false);
  expect(screen.getByRole("searchbox", { name: t("search") })).toBeTruthy();
  const titlebar = within(screen.getByRole("navigation", { name: "Music Generator" }));
  fireEvent.click(titlebar.getByRole("button", { name: t("desktop_minimize") }));
  expect(mocks.minimize).toHaveBeenCalledOnce();
  expect(mocks.invoke).toHaveBeenCalledWith("runtime_error", { area: "settings", error: "Settings render failed" });
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());

  broken = false;
  fireEvent.click(within(failure).getByRole("button", { name: t("retry") }));
  const dialog = within(await screen.findByRole("dialog", { name: t("settings_title") }));
  fireEvent.click(dialog.getByRole("button", { name: t("desktop_close") }));
  expect(screen.queryByRole("dialog")).toBeNull();
});

it("reports a bootstrap failure as a startup error and keeps the window controls available", async () => {
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((name, args) => name === "bootstrap"
    ? Promise.reject(new Error("Bootstrap unavailable"))
    : invoke(name, args));
  vi.spyOn(console, "error").mockImplementation(() => {});
  vi.spyOn(console, "warn").mockImplementation(() => {});
  await mount();

  const failure = await screen.findByRole("alert");
  expect(failure.textContent).toContain("Bootstrap unavailable");
  expect(within(failure).getByRole("button", { name: t("retry") })).toBeTruthy();
  expect(screen.getByRole("navigation", { name: "Music Generator" })).toBeTruthy();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("startup_error", { attempt: 1, error: "Bootstrap unavailable" }));
  expect(mocks.invoke.mock.calls.some(([name]) => name === "runtime_error" || name === "startup_complete")).toBe(false);
});

it("reports an unhandled rejection after startup without replacing the studio", async () => {
  firstRun = false;
  await mount();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("startup_complete", { attempt: 1 }));

  const event = new Event("unhandledrejection");
  Object.defineProperty(event, "reason", { value: new Error("Background task failed") });
  window.dispatchEvent(event);

  expect(mocks.invoke).toHaveBeenCalledWith("runtime_error", { area: "unhandled-rejection", error: "Background task failed" });
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());
  expect(screen.getByRole("textbox", { name: t("title") })).toBeTruthy();
});

it("keeps the title bar and reports a route failure as a runtime error after startup", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  let broken = true;
  const models = [...setupFixture.manifest.models];
  Object.defineProperty(models, "filter", { get() {
    if (broken) throw new Error("Setup render failed");
    return Array.prototype.filter;
  } });
  mocks.invoke.mockImplementation(async (name, args) => name === "bootstrap"
    ? { ...setupFixture, needs_setup: false, manifest: { ...setupFixture.manifest, models } }
    : invoke(name, args));
  vi.spyOn(console, "error").mockImplementation(() => {});
  vi.spyOn(console, "warn").mockImplementation(() => {});
  const router = await mount();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("startup_complete", { attempt: 1 }));
  await act(() => router.navigate({ to: "/setup" }));

  const failure = await screen.findByRole("alert");
  expect(failure.textContent).toContain("Setup render failed");
  expect(screen.getByRole("navigation", { name: "Music Generator" })).toBeTruthy();
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("runtime_error", { area: "workspace", error: "Setup render failed" }));
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_error", expect.anything());

  broken = false;
  fireEvent.click(within(failure).getByRole("button", { name: t("retry") }));
  await screen.findByRole("heading", { name: t("desktop_welcome") });
});

it("switches between Create, Remix and Mix from the icon navigation and keeps the Create draft", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => name === "stem_jobs" ? [] : invoke(name, args));
  await mount();
  const navigation = within(await screen.findByRole("navigation", { name: "Workspace" }));
  const create = navigation.getByRole("button", { name: "Create" });
  const remix = navigation.getByRole("button", { name: "Remix" });
  const mix = navigation.getByRole("button", { name: "Mix" });
  expect(create.getAttribute("aria-current")).toBe("page");
  expect([create, remix, mix].every(button => button.textContent === "")).toBe(true);
  const title = await screen.findByRole<HTMLInputElement>("textbox", { name: t("title") });
  fireEvent.change(title, { target: { value: "In progress" } });
  fireEvent.click(remix);
  expect(remix.getAttribute("aria-current")).toBe("page");
  expect(screen.getByRole("region", { name: "Remix" })).toBeTruthy();
  expect(document.querySelector("#studio .top > .logo")).toBeTruthy();
  const remixTitle = screen.getByRole<HTMLInputElement>("textbox", { name: t("title") });
  expect(remixTitle.value).toBe("");
  fireEvent.change(remixTitle, { target: { value: "Remix draft" } });
  fireEvent.click(mix);
  expect(mix.getAttribute("aria-current")).toBe("page");
  expect(await screen.findByText(t("stem_empty_projects"))).toBeTruthy();
  fireEvent.click(create);
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: t("title") }).value).toBe("In progress");
  fireEvent.click(remix);
  expect(screen.getByRole<HTMLInputElement>("textbox", { name: t("title") }).value).toBe("Remix draft");
});

it("counts running audio jobs and downloads from another tab and cancels the selected download", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  const file = "model.gguf";
  let running = true;
  mocks.invoke.mockImplementation(async (name, args) => name === "work_queue" ? {
    jobs: [
      ...(running ? [{ id: "running-song", caption: "Night Session", kind: "song", status: "running" }] : []),
      { id: "waiting-song", caption: "Morning Session", kind: "song", status: "queued" },
    ],
    progress: { job_id: "running-song", overall_percent: 42 },
    downloads: [
      { id: "model", file, phase: running ? "downloading" : "done", downloaded: 10 * 1024 ** 2, total: 20 * 1024 ** 2, error: null },
      { id: "engine", file: "engine.zip", phase: "queued", downloaded: 0, total: 100, error: null },
    ],
    download_limit: 4,
  } : invoke(name, args));
  await mount();
  const navigation = within(await screen.findByRole("navigation", { name: "Workspace" }));
  const queue = navigation.getByRole("button", { name: "Job queue" });
  await waitFor(() => expect(queue.textContent).toBe("2"));
  expect(queue.getAttribute("aria-description")).toBe("2 running jobs");
  fireEvent.click(queue);
  expect(queue.getAttribute("aria-current")).toBe("page");
  expect(await screen.findByText("1 of 4 download slots in use")).toBeTruthy();
  expect(screen.getByRole("progressbar", { name: "Night Session" }).getAttribute("value")).toBe("42");
  expect(screen.getByRole("progressbar", { name: file }).getAttribute("value")).toBe(String(10 * 1024 ** 2));
  fireEvent.click(screen.getByRole("button", { name: `${t("cancel")} · ${file}` }));
  await waitFor(() => expect(mocks.invoke).toHaveBeenCalledWith("cancel_download", { id: "model" }));
  fireEvent.click(navigation.getByRole("button", { name: "Create" }));
  running = false;
  mocks.listen.mock.calls.find(([name]) => name === "library-changed")?.[1]({ payload: null });
  await waitFor(() => expect(queue.textContent).toBe(""), { timeout: 2500 });
});

it("refreshes the running badge on work events and leaves the queue idle between them", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  let jobs: WorkJob[] = [], downloads: QueuedDownload[] = [];
  mocks.invoke.mockImplementation(async (name, args) => name === "work_queue"
    ? { jobs, downloads, progress: null, download_limit: 4 }
    : invoke(name, args));
  vi.useFakeTimers();
  try {
    await mount();
    const advance = (ms: number) => act(async () => { await vi.advanceTimersByTimeAsync(ms); });
    await advance(100);
    const badge = screen.getByRole("button", { name: "Job queue" });
    const emit = (name: string) => mocks.listen.mock.calls.find(([event]) => event === name)?.[1]({ payload: null });
    const queueReads = () => mocks.invoke.mock.calls.filter(([name]) => name === "work_queue").length;
    const initialReads = queueReads();
    await advance(1600);
    expect(queueReads()).toBe(initialReads);

    jobs = [{ id: "song", caption: "Remix", kind: "song", status: "running" }];
    emit("library-changed");
    await advance(200);
    expect(badge.getAttribute("aria-description")).toBe("1 running job");

    const libraryQueueReads = mocks.invoke.mock.calls.filter(([name]) => name === "queue").length;
    downloads = [{ id: "model", file: "model.gguf", phase: "downloading", downloaded: 0, total: 100, error: null }];
    emit("work-queue-changed");
    await advance(200);
    expect(badge.getAttribute("aria-description")).toBe("2 running jobs");

    downloads = [{ ...downloads[0], phase: "cancelled" }];
    emit("work-queue-changed");
    await advance(200);
    expect(badge.getAttribute("aria-description")).toBe("1 running job");
    expect(mocks.invoke.mock.calls.filter(([name]) => name === "queue")).toHaveLength(libraryQueueReads);
  } finally {
    vi.useRealTimers();
  }
});

it("uses persisted progress for a running stem export", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => name === "work_queue" ? {
    jobs: [{ id: "export", caption: "Mix export", kind: "export", status: "running", progress: 37 }],
    progress: null, downloads: [], download_limit: 4,
  } : invoke(name, args));
  await mount();
  fireEvent.click(screen.getByRole("button", { name: "Job queue" }));
  const progress = await screen.findByRole("progressbar", { name: "Mix export" });
  expect(progress.getAttribute("value")).toBe("37");
});

it("shows the training area only while Labs enables it", async () => {
  firstRun = false;
  let labs_training = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "get_settings") return { ...setupFixture.settings, recommended_profiles: [standard], labs_training };
    return name === "training_datasets" ? [] : invoke(name, args);
  });
  const client = createAppQueryClient(), router = createAppRouter(client, createMemoryHistory({ initialEntries: ["/"] }));
  await act(async () => { render(<DesktopApp client={client} router={router} />); await router.load(); });
  const navigation = within(await screen.findByRole("navigation", { name: "Workspace" }));
  const training = () => navigation.queryByRole("button", { name: t("workspace_training") });
  const change = async (enabled: boolean) => { labs_training = enabled; await act(() => client.invalidateQueries({ queryKey: settingsQuery().queryKey })); };
  expect(training()).toBeNull();
  await change(true);
  fireEvent.click(await navigation.findByRole("button", { name: t("workspace_training") }));
  expect(training()!.getAttribute("aria-current")).toBe("page");
  await change(false);
  await waitFor(() => expect(training()).toBeNull());
  expect(navigation.getByRole("button", { name: t("workspace_create") }).getAttribute("aria-current")).toBe("page");
});

it("opens settings from the bottom of the workspace sidebar", async () => {
  firstRun = false;
  await mount();
  const navigation = within(await screen.findByRole("navigation", { name: "Workspace" }));
  const settings = navigation.getByRole("button", { name: t("settings_title") });
  expect(navigation.getAllByRole("button").at(-1)).toBe(settings);
  fireEvent.click(settings);
  expect(await screen.findByRole("dialog", { name: t("settings_title") })).toBeTruthy();
});

it("loads successful, failed and cancelled jobs without adding them to the running badge", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  const finishedAt = "2026-11-22T01:00:00Z";
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name !== "completed_work") return invoke(name, args);
    if (args.offset === 0) return {
      jobs: [
        { id: "recent", label: "Finished remix", kind: "remix", finished_at: finishedAt, status: "done" },
        { id: "failed", label: "Failed song", kind: "song", finished_at: finishedAt, status: "error" },
      ], next_offset: 25,
    };
    return { jobs: [{ id: "older", label: "Earlier export", kind: "export", finished_at: finishedAt, status: "cancelled" }], next_offset: null };
  });
  await mount();
  const queue = screen.getByRole("button", { name: t("workspace_queue") });
  fireEvent.click(queue);
  const completed = within(await screen.findByRole("region", { name: t("queue_completed") }));
  const recent = await completed.findByText("Finished remix");
  expect(recent.closest("li")?.querySelector("time")?.dateTime).toBe(finishedAt);
  expect(completed.getByText(`${t("queue_remix")} · ${t("queue_done")}`)).toBeTruthy();
  expect(completed.getByText(`${t("queue_song")} · ${t("queue_error")}`)).toBeTruthy();
  expect(completed.queryByRole("button", { name: /Cancel/ })).toBeNull();
  fireEvent.click(completed.getByRole("button", { name: t("queue_show_older") }));
  await completed.findByText("Earlier export");
  expect(completed.getByText(`${t("queue_export")} · ${t("queue_cancelled")}`)).toBeTruthy();
  expect(completed.getByText("Finished remix")).toBeTruthy();
  expect(queue.textContent).toBe("");
  expect(mocks.invoke).toHaveBeenCalledWith("completed_work", { offset: 25 });
});
it.each([[false, "cover-nofsq"], [true, "repaint"]] as const)("queues a library remix with its own model selection and source lyrics (generated %s, %s)", async (automatic, mode) => {
  firstRun = false;
  const lyrics = "[Chorus]\nTry again";
  const song: Song = { id: "source-song", title: "Library song", caption: "Acoustic", status: "done", path: "/songs/song.wav",
    group_id: "group", letter: "", created_at: "2026-01-01", finished_at: "2026-01-01", message: null, lyrics: automatic ? "" : lyrics,
    seed: 1, params: { vocal_language: "en" }, result_meta: automatic ? { lyrics } : null, file: "song.wav", audio_missing: false, favorite: false, folder_id: null };
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [song], total: 1 };
    if (name === "generate") return { ids: ["remix-song"] };
    if (name === "get_settings") return { ...setupFixture.settings, recommended_profiles: [standard, turbo] };
    return invoke(name, args);
  });
  await mount();
  const row = within(await screen.findByRole("article", { name: song.title! }));
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Remix" }));
  const remix = within(screen.getByRole("region", { name: "Remix" }));
  const model = remix.getByRole<HTMLSelectElement>("combobox", { name: t("picker_title") });
  const turboKey = JSON.stringify([turbo.provider, turbo.synthesis, turbo.language]);
  const standardKey = JSON.stringify([standard.provider, standard.synthesis, standard.language]);
  await waitFor(() => expect(model.value).toBe(standardKey));
  expect(Array.from(model.options).map(option => option.value)).toEqual([standardKey, turboKey]);
  fireEvent.change(model, { target: { value: turboKey } });
  expect(remix.getByRole<HTMLTextAreaElement>("textbox", { name: t("lyrics") }).value).toBe(lyrics);
  expect([...remix.getByRole<HTMLSelectElement>("combobox", { name: "Lyrics mode" }).options].map(option => option.value)).toEqual(["custom", "instrumental"]);
  expect(remix.getByRole<HTMLInputElement>("textbox", { name: t("title") }).value).toBe("Library song (Remix)");
  fireEvent.change(remix.getByRole("textbox", { name: t("title") }), { target: { value: "After Hours" } });
  fireEvent.change(remix.getByRole("textbox", { name: t("remix_prompt") }), { target: { value: "Warm jazz" } });
  fireEvent.change(remix.getByRole("textbox", { name: t("style") }), { target: { value: "Brush drums" } });
  fireEvent.change(remix.getByRole("combobox", { name: t("remix_mode") }), { target: { value: mode } });
  if (mode === "repaint") {
    fireEvent.click(remix.getByText(t("advanced")));
    fireEvent.click(remix.getByText("Reference audio"));
    fireEvent.change(remix.getByRole("slider", { name: "Range start (s)" }), { target: { value: "-2" } });
    fireEvent.change(remix.getByRole("slider", { name: "Range end (s)" }), { target: { value: "0" } });
  }
  const generate = remix.getByRole<HTMLButtonElement>("button", { name: t("remix_submit") });
  await waitFor(() => expect(generate.disabled).toBe(false));
  fireEvent.submit(generate.form!);
  expect(await remix.findByText(t("remix_queued"))).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: expect.objectContaining({
    title: "After Hours", prompt: "Warm jazz", style: "Brush drums", lyrics, model_selection: turbo,
    remix: { mode, source_song_id: song.id },
    ...(mode === "repaint" ? { ace: expect.objectContaining({ repainting_start: -2, repainting_end: 0 }) } : {}),
  }) });
  fireEvent.click(within(screen.getByRole("navigation", { name: "Workspace" })).getByRole("button", { name: "Create" }));
  expect(screen.getByRole<HTMLSelectElement>("combobox", { name: t("picker_title") }).value).toBe(standardKey);
});

async function openExtension(duration = 60.12) {
  firstRun = false;
  const lyrics = "[Chorus]\nA familiar voice";
  const song: Song = { id: "take", title: "After Hours", caption: "Brush drums, Warm jazz", status: "done",
    path: "/songs/take.wav", file: "take.wav", group_id: "takes", letter: "B", folder_id: "ideas",
    created_at: "2026-01-01", finished_at: "2026-01-01", message: null, lyrics: "", seed: 42, audio_missing: false, favorite: false,
    params: { model_selection: turbo, prompt: "Warm jazz", style: "Brush drums", vocal_language: "en", duration: 60, bpm: 0 },
    result_meta: { duration, duration_source: "wav", lyrics, bpm: 95, keyscale: "F# minor", timesignature: "3" } };
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [song], total: 1 };
    if (name === "generate") return { ids: ["longer"] };
    if (name === "get_settings") return { ...setupFixture.settings, recommended_profiles: [standard, turbo] };
    return invoke(name, args);
  });
  await mount();
  const row = within(await screen.findByRole("article", { name: "After Hours B" }));
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  fireEvent.click(screen.getByRole("menuitem", { name: "Extend song" }));
  const remix = within(screen.getByRole("region", { name: "Remix" }));
  const submit = remix.getByRole<HTMLButtonElement>("button", { name: "Extend song" });
  await waitFor(() => expect(submit.disabled).toBe(false));
  return { remix, lyrics, submit };
}

it("extends the selected take into a new song using its ACE model, musical context and generated lyrics", async () => {
  const { remix, lyrics, submit } = await openExtension();
  expect(remix.getByText(/Experimental.*original stays unchanged/)).toBeTruthy();
  expect(remix.getByRole("textbox", { name: t("title") })).toHaveProperty("value", "After Hours (+30 s)");
  const seconds = remix.getByRole("slider", { name: "Extra seconds" });
  expect(seconds).toHaveProperty("value", "30");
  expect(seconds).toHaveProperty("max", "539");
  fireEvent.change(seconds, { target: { value: "47" } });
  expect(remix.getByText("New length 1:47")).toBeTruthy();
  expect(remix.getByRole("textbox", { name: t("title") })).toHaveProperty("value", "After Hours (+47 s)");
  fireEvent.click(remix.getByText(t("advanced")));
  expect(remix.queryByText("Reference audio")).toBeNull();
  expect(remix.queryByText("Output")).toBeNull();
  fireEvent.submit(submit.form!);
  expect(await remix.findByText(t("remix_queued"))).toBeTruthy();
  const request = mocks.invoke.mock.calls.find(([name]) => name === "generate")![1].request;
  expect(request).toMatchObject({
    model_selection: turbo, title: "After Hours (+47 s)", folder_id: "ideas",
    remix: { mode: "extend", source_song_id: "take", extension: { seconds: 47, transition: "auto", crossfade_ms: 200 } },
    lyrics, instrumental: false, vocal_language: "en", prompt: "Warm jazz", style: "Brush drums",
    bpm: 95, keyscale: "F# minor", timesignature: "3", ace: { output_format: "wav16" },
  });
  expect(request.duration).toBeUndefined();
  expect(request.ace.repainting_start).toBeUndefined();
  expect(request.ace.repainting_end).toBeUndefined();
});

it("accepts a precise cut and crossfade without changing the total length or a custom title", async () => {
  const { remix, submit } = await openExtension(583.84);
  const title = remix.getByRole("textbox", { name: t("title") });
  expect(title).toHaveProperty("value", "After Hours (+16 s)");
  fireEvent.change(title, { target: { value: "Long version" } });
  fireEvent.change(remix.getByRole("slider", { name: "Extra seconds" }), { target: { value: "9" } });
  fireEvent.change(remix.getByRole("combobox", { name: "Transition" }), { target: { value: "manual" } });
  const cut = remix.getByRole("slider", { name: "Cut point (s)" });
  expect(cut).toHaveProperty("max", "583.84");
  fireEvent.keyDown(cut, { key: "Enter" });
  const input = remix.getByRole("spinbutton", { name: /Cut point/ });
  fireEvent.change(input, { target: { value: "577.35" } });
  fireEvent.keyDown(input, { key: "Enter" });
  fireEvent.change(remix.getByRole("slider", { name: "Crossfade (ms)" }), { target: { value: "450" } });
  expect(remix.getByText("New length 9:52")).toBeTruthy();
  fireEvent.submit(submit.form!);
  expect(await remix.findByText(t("remix_queued"))).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: expect.objectContaining({
    title: "Long version", remix: { mode: "extend", source_song_id: "take",
      extension: { seconds: 9, transition: "manual", cut_seconds: 577.35, crossfade_ms: 450 } },
  }) });
});

it("previews the last five seconds before a manual cut in the library player", async () => {
  const { remix } = await openExtension();
  const waveform = { loadBlob: vi.fn(), play: vi.fn().mockResolvedValue(undefined), pause: vi.fn(), destroy: vi.fn(),
    on: () => () => {}, setVolume: vi.fn(), playPause: vi.fn(), getCurrentTime: () => 0, getDuration: () => 60.12, setOptions: vi.fn() };
  vi.stubGlobal("WaveSurfer", { create: () => waveform });
  vi.stubGlobal("OfflineAudioContext", FakeOfflineAudioContext);
  fireEvent.change(remix.getByRole("combobox", { name: "Transition" }), { target: { value: "manual" } });
  const cut = remix.getByRole("slider", { name: "Cut point (s)" });
  fireEvent.change(cut, { target: { value: "56.75" } });
  const listen = remix.getByRole("button", { name: "Listen up to cut point" });
  fireEvent.click(listen);
  await waitFor(() => expect(waveform.play).toHaveBeenCalledWith(51.75, 56.75));
  expect(mocks.invoke).toHaveBeenCalledWith("read_song_audio", { id: "take", master: false });
  fireEvent.change(cut, { target: { value: "3" } });
  fireEvent.click(listen);
  expect(waveform.play).toHaveBeenLastCalledWith(0, 3);
  expect(waveform.loadBlob).toHaveBeenCalledOnce();
});

it("limits the overlap to the cut and drops both when keeping the full original", async () => {
  const { remix, submit } = await openExtension(599);
  const transition = remix.getByRole("combobox", { name: "Transition" });
  fireEvent.change(transition, { target: { value: "manual" } });
  fireEvent.change(remix.getByRole("slider", { name: "Cut point (s)" }), { target: { value: "0.12" } });
  expect(remix.getByRole("slider", { name: "Crossfade (ms)" })).toHaveProperty("value", "120");
  fireEvent.change(transition, { target: { value: "end" } });
  expect(remix.queryByRole("slider", { name: "Cut point (s)" })).toBeNull();
  expect(remix.queryByRole("slider", { name: "Crossfade (ms)" })).toBeNull();
  fireEvent.submit(submit.form!);
  expect(await remix.findByText(t("remix_queued"))).toBeTruthy();
  expect(mocks.invoke.mock.calls.find(([name]) => name === "generate")![1].request.remix.extension)
    .toEqual({ seconds: 1, transition: "end" });
});

it.each([undefined, { seconds: 17, transition: "manual" as const, cut_seconds: 57.35, crossfade_ms: 0 }])(
  "reopens the staged source and its original transition after a failed extension (%o)", async extension => {
  firstRun = false;
  const reference = "d".repeat(64);
  const song: Song = { id: "failed", title: extension ? "Night (+17 s)" : "Night (+30 s)", caption: "Acoustic", status: "error", path: null,
    group_id: "group", letter: "", created_at: "2026-01-01", finished_at: "2026-01-01", message: "extend_result_invalid",
    lyrics: "[Instrumental]", seed: 42, result_meta: { bpm: true, keyscale: "unknown", timesignature: [3] },
    file: null, audio_missing: false, favorite: false, folder_id: null,
    params: { model_selection: standard, reference_audio: reference, remix: { mode: "extend", source_song_id: "original", extension },
      duration: extension ? 76.84 : 89.84,
      prompt: "Acoustic", instrumental: true, keyscale: "D minor", timesignature: "6", bpm: 105 } };
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [song], total: 1 };
    if (name === "generate") throw new Error("extend_source_format");
    return invoke(name, args);
  });
  await mount();
  const row = within(await screen.findByRole("article", { name: song.title! }));
  expect(row.getByText(/ACE-Step could not generate a usable continuation/)).toBeTruthy();
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  fireEvent.click(screen.getByRole("menuitem", { name: t("reuse") }));
  const remix = within(screen.getByRole("region", { name: "Remix" }));
  const submit = remix.getByRole<HTMLButtonElement>("button", { name: t("extend_song") });
  await waitFor(() => expect(submit.disabled).toBe(false));
  expect(remix.getByRole("combobox", { name: "Transition" })).toHaveProperty("value", extension ? "manual" : "end");
  if (extension) {
    expect(remix.getByRole("slider", { name: "Crossfade (ms)" })).toHaveProperty("value", "0");
    expect(remix.getByRole("slider", { name: "Cut point (s)" })).toHaveProperty("max", "59.84");
  } else {
    expect(remix.queryByRole("slider", { name: "Crossfade (ms)" })).toBeNull();
  }
  fireEvent.submit(submit.form!);
  expect((await remix.findByRole("alert")).textContent).toContain(t("extend_source_format"));
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: expect.objectContaining({
    title: song.title, reference_audio: reference, instrumental: true, bpm: 105, keyscale: "D minor", timesignature: "6",
    remix: { mode: "extend", source_song_id: "original", extension: extension ?? { seconds: 30, transition: "end" } },
  }) });
  fireEvent.change(remix.getByRole("slider", { name: "Extra seconds" }), { target: { value: "5" } });
  expect(remix.getByRole("textbox", { name: t("title") })).toHaveProperty("value", "Night (+5 s)");
});

it("reopens a saved remix with its original description, style and reference", async () => {
  firstRun = false;
  const prompt = "  Build slowly\n雨  ", style = "  Brush drums, jazz  ";
  const reference = "a".repeat(64);
  const song: Song = { id: "saved-remix", title: "Saved Remix", caption: "Brush drums, jazz, Build slowly\n雨", status: "done", path: "/songs/remix.wav",
    group_id: "group", letter: "", created_at: "2026-01-01", finished_at: "2026-01-01", message: null, lyrics: "[Instrumental]", seed: 41,
    params: { model_selection: standard, reference_audio: reference, remix: { mode: "cover-nofsq", source_song_id: "original" }, style, prompt, instrumental: true },
    result_meta: null, file: "remix.wav", audio_missing: false, favorite: false, folder_id: null };
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [song], total: 1 };
    if (name === "generate") return { ids: ["new-remix"] };
    return invoke(name, args);
  });
  await mount();
  const row = within(await screen.findByRole("article", { name: song.title! }));
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  fireEvent.click(screen.getByRole("menuitem", { name: t("reuse") }));
  const remix = within(await screen.findByRole("region", { name: "Remix" }));
  expect(remix.getByRole<HTMLTextAreaElement>("textbox", { name: t("remix_prompt") }).value).toBe(prompt);
  expect(remix.getByRole<HTMLTextAreaElement>("textbox", { name: t("style") }).value).toBe(style);
  const submit = remix.getByRole<HTMLButtonElement>("button", { name: t("remix_submit") });
  await waitFor(() => expect(submit.disabled).toBe(false));
  fireEvent.submit(submit.form!);
  await remix.findByText(t("remix_queued"));
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: expect.objectContaining({
    prompt, style, model_selection: standard, reference_audio: reference, remix: song.params.remix,
  }) });
});

it("asks again before staging a replacement WAV for an external remix", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "pick_reference_audio") return { id: "approved-ref", name: "approved.wav" };
    if (name === "generate") return { ids: ["remix-song"] };
    return invoke(name, args);
  });
  mocks.confirm.mockResolvedValue(false);
  const upload = vi.fn();
  vi.stubGlobal("fetch", upload);
  await mount();
  fireEvent.click(within(screen.getByRole("navigation", { name: "Workspace" })).getByRole("button", { name: "Remix" }));
  const remix = within(screen.getByRole("region", { name: "Remix" }));
  fireEvent.click(remix.getByRole("button", { name: t("remix_source") }));
  await remix.findByText("approved.wav");
  expect(mocks.invoke).toHaveBeenCalledWith("pick_reference_audio", expect.objectContaining({
    remix: true, permission: expect.objectContaining({ question: expect.stringContaining("Publishing the remix may require separate permission.") }),
  }));

  const zone = remix.getByRole("group", { name: t("remix_source_label") });
  const replacement = new File(["music"], "replacement.wav");
  const read = vi.spyOn(replacement, "slice");
  await act(async () => fireEvent.drop(zone, { dataTransfer: { files: [replacement] } }));
  expect(mocks.confirm).toHaveBeenCalledWith(expect.stringContaining("replacement.wav"), expect.objectContaining({ okLabel: "Use as remix reference" }));
  expect(read).not.toHaveBeenCalled();
  expect(upload).not.toHaveBeenCalled();
  expect(remix.getByText("approved.wav")).toBeTruthy();

  mocks.confirm.mockResolvedValue(true);
  upload.mockResolvedValue(Response.json({ id: "replacement-ref", name: replacement.name }));
  await act(async () => fireEvent.drop(zone, { dataTransfer: { files: [replacement] } }));
  await remix.findByText(replacement.name);
  fireEvent.change(remix.getByRole("textbox", { name: t("remix_prompt") }), { target: { value: "Warm jazz" } });
  const submit = remix.getByRole<HTMLButtonElement>("button", { name: t("remix_submit") });
  await waitFor(() => expect(submit.disabled).toBe(false));
  fireEvent.submit(submit.form!);
  await remix.findByText(t("remix_queued"));
  expect(mocks.invoke).toHaveBeenCalledWith("generate", { request: expect.objectContaining({ reference_audio: "replacement-ref" }) });
});

it("still lets the Remix workspace choose a local WAV independently of Create", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => name === "pick_reference_audio"
    ? { id: "a".repeat(64), name: "local.wav" }
    : invoke(name, args));
  await mount();

  fireEvent.click(within(screen.getByRole("navigation", { name: "Workspace" })).getByRole("button", { name: "Remix" }));
  const remix = within(screen.getByRole("region", { name: "Remix" }));
  expect(screen.queryByRole("button", { name: t("dialog_audio_import") })).toBeNull();
  fireEvent.click(remix.getByRole("button", { name: t("remix_source") }));

  expect(await remix.findByText("local.wav")).toBeTruthy();
  expect(mocks.invoke).toHaveBeenCalledWith("pick_reference_audio", expect.objectContaining({ title: t("remix_source"), remix: true }));
});

it("opens the current song as a single track and offers separation from Mix", async () => {
  firstRun = false;
  const song: Song = { id: "current-song", title: "Current song", caption: "Piano", status: "done", path: "/songs/song.wav",
    group_id: "group", letter: "", created_at: "2026-01-01", finished_at: "2026-01-01", message: null,
    lyrics: null, seed: 1, params: {}, result_meta: null, file: "song.wav", audio_missing: false, favorite: false, folder_id: null };
  const invoke = mocks.invoke.getMockImplementation()!;
  const latestProject = vi.fn<() => Promise<StemJob>>().mockRejectedValue("stem_project_missing");
  const audio = { rate: 44100, channels: 2, frames: 44100, peaks: [] };
  const project: StemJob = {
    id: "finished-separation", status: "done", phase: "done", error: null, created_at: "", finished_at: "",
    project: { ...audio, source_start_frame: 0, source_frames: audio.frames, roles: ["vocals"], engine: "Demucs",
      engine_version: "4.0.1", backend: "cpu", original_peak: 0, track_peaks: [] },
    request: { source_id: "source", pin: { model: "htdemucs", repository: "fixture", revision: "abc" }, start: 0,
      end: null, name: "Separated song", quality: "standard", overlap: .25, outputs: ["vocals"], preview: false },
    source: { id: "source", song_id: song.id, name: song.title!, hash: "test", audio },
  };
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [song], total: 1 };
    if (name === "read_song_audio") return new ArrayBuffer(8);
    if (name === "stem_latest_project") return latestProject();
    if (name === "stem_mixes" || name === "stem_exports" || name === "stem_jobs") return [];
    if (name === "stem_song_source") return project.source;
    if (name === "stem_source_audio") return "song.wav";
    if (name === "stem_models") return { engine_ready: false, platform_supported: true, models: [] };
    return invoke(name, args);
  });
  vi.stubGlobal("WaveSurfer", { create: () => ({
    on: () => () => {}, loadBlob: async () => {}, play: async () => {}, pause: vi.fn(), destroy: vi.fn(), setVolume: vi.fn(),
  }) });
  vi.stubGlobal("OfflineAudioContext", class {
    async decodeAudioData() {
      return { sampleRate: 48000, length: 48000, numberOfChannels: 1, getChannelData: () => new Float32Array(48000) };
    }
  });
  const closeContext = vi.fn();
  vi.stubGlobal("AudioContext", class {
    sampleRate = 48000;
    state = "suspended";
    createScriptProcessor() { return { connect() {}, disconnect() {} }; }
    async suspend() { this.state = "suspended"; }
    async close() { this.state = "closed"; closeContext(); }
  });
  vi.stubGlobal("Worker", class {
    onmessage?: (event: { data: unknown }) => void;
    postMessage({ pcm }: { pcm: { left: Float32Array; right: Float32Array } }) {
      this.onmessage?.({ data: { pcm, waveform: { left: new Float32Array(2), right: new Float32Array(2), peak: 0 } } });
    }
    terminate() {}
  });
  await mount();
  const row = within(await screen.findByRole("article", { name: song.title! }));
  fireEvent.click(row.getByRole("button", { name: t("play") }));
  fireEvent.click(within(screen.getByRole("navigation", { name: "Workspace" })).getByRole("button", { name: "Mix" }));
  const mixer = within(await screen.findByRole("region", { name: "Stem-Mixer" }));
  expect(mixer.getByText(song.title!)).toBeTruthy();
  expect(mixer.getAllByRole("button", { name: / · MUTE$/ }).map(button => button.getAttribute("aria-label")))
    .toEqual(["Original · MUTE"]);
  await waitFor(() => expect(mixer.getByRole<HTMLButtonElement>("button", { name: t("stem_play") }).disabled).toBe(false));
  fireEvent.click(mixer.getByRole("button", { name: t("stem_split") }));
  const separation = within(await screen.findByRole("dialog", { name: t("stem_title") }));
  await separation.findByRole("button", { name: `${t("del")} · ${song.title}` });
  expect(mocks.invoke).toHaveBeenCalledWith("stem_song_source", { id: song.id });
  fireEvent.click(separation.getByRole("button", { name: t("desktop_close") }));
  const nav = within(screen.getByRole("navigation", { name: "Workspace" }));
  fireEvent.click(nav.getByRole("button", { name: "Job queue" }));
  expect(screen.getByRole("heading", { name: "Job queue" })).toBeTruthy();

  let finishLookup!: (project: StemJob) => void;
  latestProject.mockImplementationOnce(() => new Promise(resolve => { finishLookup = resolve; }));
  fireEvent.click(nav.getByRole("button", { name: "Mix" }));
  await waitFor(() => expect(latestProject).toHaveBeenCalledTimes(2));
  await act(async () => finishLookup(project));

  await screen.findByTitle(project.request.name);
  const projectMixer = within(screen.getByRole("region", { name: "Stem-Mixer" }));
  expect(projectMixer.getByRole("button", { name: "Vocals · MUTE" })).toBeTruthy();
  fireEvent.click(projectMixer.getByRole("button", { name: t("library") }));
  expect(screen.queryByRole("region", { name: "Stem-Mixer", hidden: true })).toBeNull();
  expect(closeContext).toHaveBeenCalledTimes(2);
});
it("starts another separation from the mixer and keeps its draft until the user switches projects", async () => {
  firstRun = false;
  const roles = ["vocals", "drums"];
  const metadata = { frames: 44100, channels: 2, rate: 44100 };
  const project: StemJob = {
    id: "separation", status: "done", phase: "done", error: null, created_at: "", finished_at: "",
    project: { ...metadata, source_start_frame: 0, source_frames: metadata.frames, roles, engine: "Demucs", engine_version: "4.0.1",
      backend: "cpu", original_peak: 0, track_peaks: [] },
    request: { source_id: "source", pin: { model: "htdemucs", repository: "fixture", revision: "abc" }, name: "Two channels",
      start: 0, end: null, quality: "standard", overlap: .25, preview: false, outputs: roles },
    source: { id: "source", name: "Test", song_id: null, hash: "hash", audio: { ...metadata, peaks: [] } },
  };
  const invoke = mocks.invoke.getMockImplementation()!;
  const nextProject = { ...project, id: "new-separation", request: { ...project.request, name: "New project" } };
  const preview = { ...project, id: "preview", request: { ...project.request, name: "Preview project", preview: true } };
  let queued = false;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "stem_jobs") return queued ? [nextProject, project] : [project];
    if (name === "stem_mixes" || name === "stem_exports") return [];
    if (name === "stem_models") return { engine_ready: true, platform_supported: true,
      models: [{ id: "htdemucs", name: "HTDemucs", status: "ready", roles, active: project.request.pin }] };
    if (name === "stem_source_audio") return "source.wav";
    if (name === "stem_preflight") return { frames: 44100, bytes: 1024, seconds: 1 };
    if (name === "stem_start") {
      if (args.request.preview) return preview.id;
      queued = true; return nextProject.id;
    }
    if (name === "stem_job") return args.id === preview.id ? preview : nextProject;
    return invoke(name, args);
  });
  await mount();
  fireEvent.click(await screen.findByRole("button", { name: t("stem_projects") }));
  fireEvent.click(await screen.findByRole("button", { name: t("stem_mixer") }));
  const mixer = await screen.findByRole("region", { name: "Stem-Mixer" });
  expect(mixer.closest("main")?.id).toBe("stem-mixer-view");
  expect(mixer.closest("dialog")).toBeNull();
  expect(document.getElementById("studio")?.hidden).toBe(true);

  const draft = within(mixer).getByLabelText<HTMLInputElement>(t("stem_mix_name"));
  fireEvent.change(draft, { target: { value: "Unsaved draft" } });
  const mute = within(mixer).getByRole("button", { name: /Vocals.*MUTE/ });
  fireEvent.click(mute);
  fireEvent.click(within(mixer).getByRole("button", { name: t("stem_new") }));
  const wizard = within(await screen.findByRole("dialog", { name: t("stem_title") }));
  await wizard.findByRole("button", { name: `${t("del")} · ${project.source.name}` });
  await waitFor(() => expect(wizard.getByRole<HTMLButtonElement>("button", { name: t("stem_continue") }).disabled).toBe(false));
  expect(mocks.invoke).not.toHaveBeenCalledWith("stem_song_source", expect.anything());
  fireEvent.click(wizard.getByRole("button", { name: t("stem_continue") }));
  const audition = wizard.getByText(t("stem_preview"), { selector: "summary" }).closest("details")!;
  audition.open = true;
  fireEvent.click(within(audition).getByRole("button", { name: t("stem_preview") }));
  fireEvent.click(await wizard.findByRole("button", { name: t("stem_preview_result") }));
  const previewName = await screen.findByText(preview.request.name);
  expect(mixer.closest("main")?.hidden).toBe(true);
  fireEvent.click(within(previewName.closest("main")!).getByRole("button", { name: t("stem_back") }));
  expect(await wizard.findByRole("button", { name: t("stem_preview_result") })).toBeTruthy();
  expect(mixer.closest("main")?.hidden).toBe(false);
  fireEvent.click(wizard.getByRole("button", { name: t("stem_continue") }));
  fireEvent.click(wizard.getByRole("button", { name: t("stem_start") }));
  await wizard.findByText(nextProject.request.name);
  expect(mocks.invoke).toHaveBeenCalledWith("stem_start", { request: expect.objectContaining({ source_id: project.source.id }) });
  fireEvent.click(wizard.getByRole("button", { name: t("desktop_close") }));
  expect(draft.isConnected && draft.value).toBe("Unsaved draft");
  expect(mute.getAttribute("aria-pressed")).toBe("true");
  fireEvent.click(within(mixer).getByRole("button", { name: t("stem_undo") }));
  expect(mute.getAttribute("aria-pressed")).toBe("false");
  const projects = await within(mixer).findByRole<HTMLSelectElement>("combobox", { name: t("stem_version") });
  mocks.confirm.mockResolvedValueOnce(false).mockResolvedValueOnce(true);
  await act(async () => fireEvent.change(projects, { target: { value: nextProject.id } }));
  expect(projects.value).toBe(project.id);
  expect(draft.isConnected && draft.value).toBe("Unsaved draft");
  expect(mocks.confirm).toHaveBeenCalledTimes(1);

  fireEvent.change(projects, { target: { value: nextProject.id } });
  await screen.findByTitle(nextProject.request.name);
  expect(draft.isConnected).toBe(false);
  expect(screen.queryByRole("dialog", { name: t("stem_title") })).toBeNull();
});
it("returns from a project mixer to the Mix project list without opening the separation dialog", async () => {
  const { mixer } = await openStemProject();
  fireEvent.click(within(mixer).getByRole("button", { name: t("stem_back") }));
  expect(await screen.findByRole("region", { name: t("stem_title") })).toBeTruthy();
  expect(screen.queryByRole("dialog", { name: t("stem_title") })).toBeNull();
  expect(mocks.confirm).not.toHaveBeenCalled();
});

it.each(["back", "library", "workspace", "shortcut"])("protects the mix draft when leaving via %s", async path => {
  const { mixer, navigation } = await openStemProject();
  const mute = within(mixer).getByRole("button", { name: "Vocals · MUTE" });
  fireEvent.click(mute);
  const leave = () => {
    if (path === "shortcut") fireEvent.keyDown(document, { altKey: true, code: "KeyB" });
    else if (path === "workspace") fireEvent.click(navigation.getByRole("button", { name: "Create" }));
    else fireEvent.click(within(mixer).getByRole("button", { name: t(path === "back" ? "stem_back" : "library") }));
  };
  mocks.confirm.mockResolvedValueOnce(false).mockResolvedValueOnce(true);
  await act(async () => leave());
  expect(screen.getByRole("region", { name: "Stem-Mixer" })).toBe(mixer);
  expect(mute.getAttribute("aria-pressed")).toBe("true");
  expect(mocks.confirm).toHaveBeenCalledWith(t("stem_discard_mix_confirm"), expect.objectContaining({
    okLabel: t("stem_discard_mix"), cancelLabel: t("cancel"),
  }));

  await act(async () => leave());
  expect(screen.queryByRole("region", { name: "Stem-Mixer" })).toBeNull();
  if (path !== "back") fireEvent.click(navigation.getByRole("button", { name: "Mix" }));
  const projects = within(await screen.findByRole("region", { name: t("stem_title") }));
  fireEvent.click(await projects.findByRole("button", { name: t("stem_mixer") }));
  const reopened = within(await screen.findByRole("region", { name: "Stem-Mixer" }));
  expect(reopened.getByRole("button", { name: "Vocals · MUTE" }).getAttribute("aria-pressed")).toBe("false");
});

it.each(["title bar", "native close", "request-exit"])("protects the mix draft on window close via %s", async path => {
  const { mixer } = await openStemProject();
  const mute = within(mixer).getByRole("button", { name: "Vocals · MUTE" });
  fireEvent.click(mute);
  const event = { preventDefault: vi.fn() };
  const exit = () => {
    if (path === "title bar") fireEvent.click(screen.getByRole("button", { name: t("desktop_close") }));
    else if (path === "native close") mocks.close.mock.calls[0][0](event);
    else mocks.listen.mock.calls.find(([name]) => name === "request-exit")![1]({});
  };
  mocks.confirm.mockResolvedValueOnce(false).mockResolvedValueOnce(true);
  await act(async () => exit());
  if (path === "native close") expect(event.preventDefault).toHaveBeenCalled();
  expect(mocks.invoke.mock.calls.some(([name]) => name === "exit_app")).toBe(false);
  expect(mute.getAttribute("aria-pressed")).toBe("true");
  expect(mocks.confirm).toHaveBeenCalledTimes(1);

  await act(async () => exit());
  expect(mocks.confirm).toHaveBeenCalledTimes(2);
  expect(mocks.invoke.mock.calls.filter(([name]) => name === "exit_app")).toHaveLength(1);
});

async function openStemProject() {
  firstRun = false;
  const roles = ["vocals", "drums"];
  const metadata = { frames: 44100, channels: 2, rate: 44100 };
  const project: StemJob = {
    id: "separation", status: "done", phase: "done", error: null, created_at: "", finished_at: "",
    project: { ...metadata, source_start_frame: 0, source_frames: metadata.frames, roles, engine: "Demucs", engine_version: "4.0.1",
      backend: "cpu", original_peak: 0, track_peaks: [] },
    request: { source_id: "source", pin: { model: "htdemucs", repository: "fixture", revision: "abc" }, name: "Two channels",
      start: 0, end: null, quality: "standard", overlap: .25, preview: false, outputs: roles },
    source: { id: "source", name: "Test", song_id: null, hash: "hash", audio: { ...metadata, peaks: [] } },
  };
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "stem_jobs") return [project];
    if (name === "stem_mixes" || name === "stem_exports") return [];
    return invoke(name, args);
  });
  await mount();
  const navigation = within(await screen.findByRole("navigation", { name: "Workspace" }));
  fireEvent.click(navigation.getByRole("button", { name: "Mix" }));
  const projects = within(await screen.findByRole("region", { name: t("stem_title") }));
  fireEvent.click(await projects.findByRole("button", { name: t("stem_mixer") }));
  const mixer = await screen.findByRole("region", { name: "Stem-Mixer" });
  return { mixer, navigation };
}
it("opens a song's latest project directly, returns to the library on back and restores separation after confirmed removal", async () => {
  firstRun = false;
  const song: Song = { id: "song", title: "Library song", caption: "Music", status: "done", path: "/songs/song.wav",
    group_id: "group", letter: "", created_at: "2026-01-01", finished_at: "2026-01-01", message: null,
    lyrics: null, seed: 1, params: {}, result_meta: null, file: "song.wav", audio_missing: false, favorite: false, folder_id: null };
  const audio = { frames: 44100, channels: 2, rate: 44100, peaks: [] };
  const roles = ["vocals", "drums"];
  const project: StemJob = {
    id: "project", status: "done", phase: "done", error: null, created_at: "2026-01-01", finished_at: "2026-01-01",
    project: { ...audio, source_start_frame: 0, source_frames: audio.frames, roles, engine: "Demucs", engine_version: "4.0.1",
      backend: "cpu", original_peak: 0, track_peaks: [] },
    request: { source_id: "source", pin: { model: "htdemucs", repository: "fixture", revision: "abc" }, name: "Song project",
      start: 0, end: null, quality: "standard", overlap: .25, preview: false, outputs: roles },
    source: { id: "source", name: song.title!, song_id: song.id, hash: "hash", audio },
  };
  let exists = true;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [{ ...song, stem_project_count: Number(exists), stem_mix_count: exists ? 2 : 0 }], total: 1 };
    if (name === "stem_latest_project") return project;
    if (name === "stem_jobs") return exists ? [project] : [];
    if (name === "stem_mixes" || name === "stem_exports") return [];
    if (name === "stem_remove_project") { exists = false; return; }
    return invoke(name, args);
  });
  await mount();
  const row = within(await screen.findByRole("article", { name: song.title! }));
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  expect(screen.queryByRole("menuitem", { name: t("stem_split") })).toBeNull();
  fireEvent.click(screen.getByRole("menuitem", { name: t("stem_mixer") }));
  const mixer = await screen.findByRole("region", { name: "Stem-Mixer" });
  expect(mocks.invoke).toHaveBeenCalledWith("stem_latest_project", { songId: song.id });
  expect(screen.queryByRole("dialog", { name: t("stem_title") })).toBeNull();
  fireEvent.click(within(mixer).getByRole("button", { name: t("stem_back") }));
  await waitFor(() => expect(document.getElementById("studio")?.hidden).toBe(false));
  expect(screen.queryByRole("dialog", { name: t("stem_title") })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: t("stem_projects") }));
  const dialog = within(await screen.findByRole("dialog", { name: t("stem_title") }));
  const remove = await dialog.findByRole("button", { name: `${t("stem_remove_project")} · ${project.request.name}` });
  mocks.confirm.mockResolvedValueOnce(false).mockResolvedValueOnce(true);
  fireEvent.click(remove);
  await waitFor(() => expect((remove as HTMLButtonElement).disabled).toBe(false));
  expect(mocks.invoke).not.toHaveBeenCalledWith("stem_remove_project", { id: project.id });
  fireEvent.click(remove);
  await dialog.findByText(t("stem_empty_projects"));
  expect(mocks.invoke).toHaveBeenCalledWith("stem_remove_project", { id: project.id });
  fireEvent.click(dialog.getByRole("button", { name: t("desktop_close") }));
  fireEvent.click(row.getByRole("button", { name: t("song_actions") }));
  expect(await screen.findByRole("menuitem", { name: t("stem_split") })).toBeTruthy();
});
it("changes the title bar design immediately and restores it independently of the app theme", async () => {
  firstRun = false;
  await mount();
  fireEvent.click(await screen.findByRole("button", { name: t("settings_title") }));
  fireEvent.click(await screen.findByRole("button", { name: t("settings_page_appearance") }));
  const field = await screen.findByRole<HTMLSelectElement>("combobox", { name: t("settings_titlebar_design") });
  const titlebar = document.querySelector(".titlebar")!;
  const theme = document.documentElement.dataset.theme;
  expect(field.value).toBe("auto");
  fireEvent.change(field, { target: { value: "nightly" } });
  expect(titlebar.getAttribute("data-titlebar-design")).toBe("nightly");
  expect(titlebar.textContent).toContain("Music Generator");
  expect(titlebar.textContent).not.toContain("Daily");
  expect(document.documentElement.dataset.theme).toBe(theme);
  expect(localStorage.getItem("desktop_titlebar_design")).toBe("nightly");
  localStorage.setItem("desktop_titlebar_design", "dev");
  act(restoreTitlebarDesign);
  expect(field.value).toBe("dev");
  expect(titlebar.getAttribute("data-titlebar-design")).toBe("dev");
  expect(mocks.invoke.mock.calls.some(([command]) => command === "save_settings")).toBe(false);
});

it("shows overall progress and the estimated remaining time across phase and view changes", async () => {
  firstRun = false;
  const handlers = new Map<string, (event: { payload: unknown }) => void>();
  mocks.listen.mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => {}; });
  await mount();
  await screen.findByText("Nothing yet");
  const phase: JobProgress = { job_id: "running-song", sequence: 2, phase: "dit", step: 6, total_steps: 30, elapsed_seconds: 12, overall_percent: 62, estimated_remaining_seconds: 32 };
  const sendProgress = (progress: JobProgress) => act(() => handlers.get("generation-progress")?.({ payload: progress }));
  sendProgress({ ...phase, sequence: 1, phase: "loading", step: null, total_steps: null, overall_percent: 0, estimated_remaining_seconds: undefined });
  const meter = (parent: string) => document.querySelector<HTMLProgressElement>(`${parent} progress`);
  await waitFor(() => expect(meter(".titlebar")?.getAttribute("value")).toBe("0"));
  expect(document.querySelector(".titlebar .song-activity-estimate")).toBeNull();
  expect(document.querySelector("#dropzone .app-wave[data-active]")).toBeTruthy();
  sendProgress(phase);
  await waitFor(() => expect(meter(".titlebar")?.value).toBe(62));
  expect(meter(".titlebar")?.max).toBe(100);
  expect(meter(".genbar")).toBeNull();
  expect(meter(".titlebar")?.getAttribute("aria-valuetext")).toBe("DiT · 6/30 · 0:12 · ≈ 62% · Remaining ≈ 0:32");
  expect(meter(".library-generation-status")?.value).toBe(62);
  sendProgress({ ...phase, sequence: 3, phase: "vae", step: null, total_steps: null, overall_percent: 89, estimated_remaining_seconds: 10 });
  await waitFor(() => expect(meter(".titlebar")?.value).toBe(89));
  fireEvent.click(screen.getByRole("button", { name: t("settings_title") }));
  await waitFor(() => expect(document.querySelector("#settingsForm")).toBeTruthy());
  expect(meter("#settingsForm")).toBeNull();
  expect(meter(".titlebar")?.getAttribute("aria-valuetext")).toContain("Remaining ≈ 0:10");
  act(() => handlers.get("library-changed")?.({ payload: null }));
  await waitFor(() => expect(meter(".titlebar")).toBeNull());
  expect(document.querySelector("#dropzone .app-wave[data-active]")).toBeNull();
});
it.each([
  ["engine-download-progress", "engine.zip"],
  ["model-download-progress", "model.gguf"],
  ["setup-progress", "setup-model.gguf"],
])("shows %s in the app header until the backend clears it", async (event, file) => {
  firstRun = event === "setup-progress";
  const handlers = new Map<string, (event: { payload: unknown }) => void>();
  mocks.listen.mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => {}; });
  await mount();
  const emit = (payload: unknown) => act(() => handlers.get(event)!({ payload }));
  const titlebar = within(document.querySelector<HTMLElement>(".titlebar")!);
  emit({ file, phase: "downloading", downloaded: 40, total: 100, bytes_per_second: 10 });
  const meter = await titlebar.findByRole<HTMLProgressElement>("progressbar");
  expect(meter.value).toBe(40);
  expect(meter.getAttribute("aria-valuetext")).toBe(`Downloading… · ${file} · 40% · Remaining ≈ 0:06`);
  expect(meter.closest(".song-activity")?.querySelector(".app-wave[data-active]")).toBeTruthy();
  if (event === "engine-download-progress") {
    fireEvent.click(screen.getByRole("button", { name: t("settings_title") }));
    await screen.findByRole("dialog");
    expect(document.querySelector("#settingsForm .settings-page-header progress")).toBeNull();
    emit({ file, phase: "installing", downloaded: 0, total: 0, bytes_per_second: 0 });
    await waitFor(() => expect(meter.hasAttribute("value")).toBe(false));
    expect(meter.getAttribute("aria-label")).toBe(t("engine_installing"));
  }
  emit(null);
  await waitFor(() => expect(titlebar.queryByRole("progressbar")).toBeNull());
});
it("adds up all downloads in the app header and counts their files", async () => {
  firstRun = false;
  const handlers = new Map<string, (event: { payload: unknown }) => void>();
  mocks.listen.mockImplementation(async (name, handler) => { handlers.set(name, handler); return () => {}; });
  await mount();
  const emit = (event: string, payload: unknown) => act(() => handlers.get(event)!({ payload }));
  const titlebar = within(document.querySelector<HTMLElement>(".titlebar")!);
  emit("engine-download-progress", { file: "engine.zip", files: 1, phase: "downloading", downloaded: 10, total: 100, bytes_per_second: 5 });
  emit("model-download-progress", { file: "model.gguf", files: 3, phase: "downloading", downloaded: 90, total: 300, bytes_per_second: 45 });
  const meter = await titlebar.findByRole<HTMLProgressElement>("progressbar");
  await waitFor(() => expect(meter.getAttribute("aria-valuetext")).toBe("Downloading… · 4 files · 25% · Remaining ≈ 0:06"));
  emit("engine-download-progress", null);
  await waitFor(() => expect(meter.getAttribute("aria-valuetext")).toContain("3 files · 30%"));
});
it("keeps startup pending until the first library and saved form values are ready",async()=>{
  firstRun=false;const original=mocks.invoke.getMockImplementation()!;
  let finishPreferences!:(value:unknown)=>void,finishSongs!:(value:unknown)=>void;
  mocks.invoke.mockImplementation((name,args)=>name==="get_generation_form_preferences"?new Promise(resolve=>{finishPreferences=resolve;}):name==="list_song_page"?new Promise(resolve=>{finishSongs=resolve;}):original(name,args));
  await mount();
  await waitFor(()=>expect(finishSongs).toBeTypeOf("function"));
  expect(mocks.invoke.mock.calls.some(([name])=>name==="startup_complete")).toBe(false);
  finishSongs({songs:[],total:0});
  await screen.findByText("Nothing yet");
  expect(mocks.invoke.mock.calls.some(([name])=>name==="startup_complete")).toBe(false);
  finishPreferences({duration:60,bpm:0,inference_steps:30,lm_temperature:1.2,variants:1});
  await waitFor(()=>expect(mocks.invoke).toHaveBeenCalledWith("startup_complete",{attempt:1}));
  await waitFor(()=>expect(document.activeElement).toBe(document.querySelector('#genForm input[name="title"]')));
});
it("reports a failed initial library snapshot without completing startup",async()=>{
  firstRun=false;const original=mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((name,args)=>name==="list_song_page"?Promise.reject(new Error("database busy")):original(name,args));
  await mount();await waitFor(()=>expect(mocks.invoke).toHaveBeenCalledWith("startup_error",{attempt:1,error:"database busy"}));
  expect(mocks.invoke.mock.calls.some(([name])=>name==="startup_complete")).toBe(false);
});
it("guards direct studio navigation and reports readiness after the initial wizard renders",async()=>{
  const router=await mount("/studio");
  await screen.findByRole("heading",{name:"Welcome to Music Generator"});
  await waitFor(()=>expect(router.state.location.pathname).toBe("/setup"));
  await waitFor(()=>expect(mocks.invoke).toHaveBeenCalledWith("startup_complete",{attempt:1}));
  expect(mocks.invoke.mock.calls.filter(([name])=>name==="bootstrap")).toHaveLength(1);
});
it("lets a first-run user switch phone access on and off before configuring models",async()=>{
  const router=await mount("/studio");
  const advanced=await screen.findByRole<HTMLButtonElement>("button",{name:t("setup_advanced")});
  await waitFor(()=>expect(advanced.disabled).toBe(false));
  fireEvent.click(advanced);
  const access=await screen.findByRole("switch",{name:"Phone access"}) as HTMLInputElement;
  await waitFor(()=>expect(access.disabled).toBe(false));
  expect(router.state.location.pathname).toBe("/setup");
  expect(access.checked).toBe(false);

  fireEvent.click(access);
  await waitFor(()=>expect(access.checked).toBe(true));
  expect(mocks.invoke).toHaveBeenCalledWith("set_phone_access",{enabled:true,newToken:false});
  expect(await screen.findByTestId("phone-access-qr")).toBeTruthy();

  await waitFor(()=>expect(access.disabled).toBe(false));
  fireEvent.click(access);
  await waitFor(()=>expect(access.checked).toBe(false));
  expect(mocks.invoke).toHaveBeenCalledWith("set_phone_access",{enabled:false,newToken:false});
  expect(screen.queryByTestId("phone-access-qr")).toBeNull();
  expect(mocks.invoke.mock.calls.filter(([name])=>name==="setup_models")).toHaveLength(0);
});
it("keeps a studio draft when visiting setup and returning",async()=>{
  firstRun=false;await mount();
  const prompt=await screen.findByRole("textbox",{name:"Prompt"});
  await waitFor(()=>expect((prompt as HTMLTextAreaElement).disabled).toBe(false));
  fireEvent.change(prompt,{target:{value:"keep this idea"}});
  fireEvent.click(screen.getByRole("button",{name:"Settings"}));
  fireEvent.click(await screen.findByRole("button",{name:"Music generation"}));
  fireEvent.click(await screen.findByRole("button",{name:"Hardware test in setup wizard…"}));
  await screen.findByRole("heading",{name:"Welcome to Music Generator"});
  fireEvent.click(screen.getByRole("button",{name:"Back to studio"}));
  await waitFor(()=>expect((screen.getByRole("textbox",{name:"Prompt"}) as HTMLTextAreaElement).value).toBe("keep this idea"));
  expect(mocks.invoke.mock.calls.filter(([name])=>name==="bootstrap")).toHaveLength(1);
});

it("opens the creator model chooser directly on the settings models page", async () => {
  firstRun=false; await mount();
  fireEvent.click(await screen.findByRole("button",{name:t("picker_choose")}));
  expect(await screen.findByRole("dialog",{name:t("settings_title")})).toBeTruthy();
  expect(await screen.findByRole("table", { name: t("models_music") })).toBeTruthy();
  expect(screen.queryByRole("searchbox",{name:t("browser_search")})).toBeNull();
  expect(screen.getByRole("button",{name:t("settings_page_models")}).getAttribute("aria-current")).toBe("page");
  expect(screen.queryByRole("dialog",{name:t("picker_title")})).toBeNull();
});

it.each(["Create", "Remix"])("opens the engine settings from the update hint in %s", async area => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    const result = await invoke(name, args);
    return name === "model_catalog" ? { ...result, ace_step_update_available: true } : result;
  });
  await mount();
  const navigation = within(await screen.findByRole("navigation", { name: "Workspace" }));
  fireEvent.click(navigation.getByRole("button", { name: area }));
  const hint = (await screen.findAllByText(t("engine_update_hint"))).find(item => !item.closest("[hidden]"))!;
  fireEvent.click(within(hint.parentElement!).getByRole("button", { name: t("settings_page_engines") }));
  const dialog = within(await screen.findByRole("dialog", { name: t("settings_title") }));
  expect(dialog.getByRole("button", { name: t("settings_page_engines") }).getAttribute("aria-current")).toBe("page");
});

it("opens the engine settings from the quality menu of a Flash song", async () => {
  firstRun = false;
  const model_selection = { provider: "ace-music-flash", synthesis: "ace-music-flash-native-4bit", language: "" };
  const song = flashSong({ params: { ...flashSong().params, model_selection } });
  const profiles = catalogWithFlash(null).profiles!.map(profile => ({ ...profile, engine_update_available: profile.selection.synthesis === model_selection.synthesis }));
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    if (name === "list_song_page") return { songs: [song], total: 1 };
    const result = await invoke(name, args);
    return name === "model_catalog" ? { ...result, profiles } : result;
  });
  await mount();
  fireEvent.click(await screen.findByRole("button", { name: "Render again in another quality" }));
  fireEvent.click(await screen.findByRole("menuitem", { name: t("settings_page_engines") }));
  const dialog = within(await screen.findByRole("dialog", { name: t("settings_title") }));
  expect(dialog.getByRole("button", { name: t("settings_page_engines") }).getAttribute("aria-current")).toBe("page");
  expect(screen.queryByRole("menu")).toBeNull();
});

it("opens general settings from the Creator's Expert Mode notice", async () => {
  firstRun = false;
  const invoke = mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation(async (name, args) => {
    const result = await invoke(name, args);
    return name === "get_settings" ? { ...result, expert_mode: false, synthesis_model: turbo.synthesis } : result;
  });
  await mount();
  fireEvent.click(await screen.findByRole("button", { name: t("expert_settings") }));
  const dialog = within(await screen.findByRole("dialog", { name: t("settings_title") }));
  expect(dialog.getByRole("heading", { name: t("settings_page_general") })).toBeTruthy();
  expect(await dialog.findByRole("switch", { name: t("expert_mode") })).toBeTruthy();
  expect(dialog.getByLabelText(t("hf_token"))).toBeTruthy();
});

it.each([["de", "Musikerzeugung", "Hardwaretest im Einrichtungsassistenten …"], ["en", "Music generation", "Hardware test in setup wizard…"]])("opens model management before explicitly running the existing hardware test in %s", async (language, entry, action) => {
  setLang(language); firstRun=false;
  const router=await mount();
  const prompt=await screen.findByRole("textbox",{name:t("prompt")});
  await waitFor(()=>expect((prompt as HTMLTextAreaElement).disabled).toBe(false));
  fireEvent.change(prompt,{target:{value:"keep this idea"}});
  fireEvent.click(screen.getByRole("button",{name:t("settings_title")}));
  fireEvent.click(await screen.findByRole("button",{name:entry}));
  const dialog=await screen.findByRole("dialog",{name:t("settings_title")});
  expect(screen.queryByRole("dialog",{name:t("picker_title")})).toBeNull();
  expect(router.state.location.pathname).toBe("/studio");
  await screen.findByRole("table", { name: t("models_music") });
  fireEvent.click(screen.getByRole("button", { name: t("models_add") }));
  const picker = await screen.findByRole("dialog", { name: t("models_add") });
  expect(within(picker).queryByRole("button", { name: action })).toBeNull();
  expect(within(picker).queryByText(t("desktop_manage_hint"))).toBeNull();
  fireEvent.click(within(picker).getByRole("button", { name: t("desktop_close") }));
  await waitFor(() => expect(picker.isConnected).toBe(false));
  expect(mocks.invoke.mock.calls.some(([name])=>["setup_models","use_models","select_models"].includes(name))).toBe(false);
  const testButton=screen.getByRole("button",{name:action});
  expect(document.getElementById(testButton.getAttribute("aria-describedby")!)?.textContent).toBe(t("desktop_manage_hint"));
  fireEvent.click(testButton);
  await waitFor(()=>expect(router.state.location.pathname).toBe("/setup"));
  expect(dialog.isConnected).toBe(false);
  for(let step=0;step<2;step++){
    const next=screen.getByRole("button",{name:t("setup_next")}) as HTMLButtonElement;
    await waitFor(()=>expect(next.disabled).toBe(false));
    fireEvent.click(next);
  }
  const start=screen.getByRole("button",{name:t("desktop_start")}) as HTMLButtonElement;
  await waitFor(()=>expect(start.disabled).toBe(false));
  expect(mocks.invoke.mock.calls.filter(([name])=>name==="setup_models")).toHaveLength(0);
  fireEvent.click(start);
  await screen.findByRole("heading",{name:t("backend_setup_result")});
  expect(mocks.invoke.mock.calls.filter(([name])=>name==="setup_models")).toEqual([["setup_models",{request:{models_dir:"/models",songs_dir:"/songs",lm:"1.7B",xl:false}}]]);
  fireEvent.click(screen.getByRole("button",{name:t("backend_enter_studio")}));
  await waitFor(()=>expect(router.state.location.pathname).toBe("/studio"));
  expect((screen.getByRole("textbox",{name:t("prompt")}) as HTMLTextAreaElement).value).toBe("keep this idea");
});

it.each(["pending", "failed"])("keeps setup reachable when the model catalog is %s", async status => {
  firstRun=false;
  const original=mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((name,args)=>name==="model_catalog"
    ? status==="pending" ? new Promise(()=>{}) : Promise.reject(new Error("catalog unavailable"))
    : original(name,args));
  const router=await mount();
  fireEvent.click(await screen.findByRole("button",{name:"Settings"}));
  fireEvent.click(await screen.findByRole("button",{name:"Music generation"}));
  const dialog=within(await screen.findByRole("dialog",{name:"Settings"}));
  if(status==="failed")await dialog.findByText("catalog unavailable");
  fireEvent.click(dialog.getByRole("button",{name:"Hardware test in setup wizard…"}));
  await waitFor(()=>expect(router.state.location.pathname).toBe("/setup"));
  expect(mocks.invoke.mock.calls.some(([name])=>name==="setup_models")).toBe(false);
});

it("can reapply the same song twice even when the system clock has not advanced",async()=>{
  firstRun=false;
  const original=mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((name,args)=>name==="list_song_page"?Promise.resolve({songs:[{id:"one",title:"Old",caption:"old prompt",letter:"",group_id:"g",status:"done",params:{prompt:"old prompt",inference_steps:30},result_meta:null,created_at:"2026-01-01",path:null}],total:1}):original(name,args));
  await mount();
  const actions = await screen.findByRole("button", { name: t("song_actions") });
  const reuse = () => {
    fireEvent.click(actions);
    fireEvent.click(screen.getByRole("menuitem", { name: "Copy settings to the form" }));
  };
  vi.spyOn(Date,"now").mockReturnValue(Date.now());
  const prompt=screen.getByRole("textbox",{name:"Prompt"});
  reuse();
  await waitFor(()=>expect((prompt as HTMLTextAreaElement).value).toBe("old prompt"));
  fireEvent.change(prompt,{target:{value:"an edit"}});
  reuse();
  await waitFor(()=>expect((prompt as HTMLTextAreaElement).value).toBe("old prompt"));
});

it("waits for native presentation before two main-window frames and binds readiness to the launch attempt",async()=>{
  let presented!:()=>void;
  const original=mocks.invoke.getMockImplementation()!;
  mocks.invoke.mockImplementation((name,args)=>name==="startup_show_main"?new Promise<void>(resolve=>{presented=resolve;}):original(name,args));
  const frames:FrameRequestCallback[]=[];
  vi.spyOn(window,"requestAnimationFrame").mockImplementation(callback=>{frames.push(callback);return frames.length;});
  const client=createAppQueryClient(4),router=createAppRouter(client,createMemoryHistory({initialEntries:["/"]}));
  await act(async()=>{
    render(<DesktopApp client={client} router={router}/>);
    await router.load();
  });
  await waitFor(()=>expect(mocks.invoke).toHaveBeenCalledWith("startup_show_main",{attempt:4}));
  expect(mocks.invoke).toHaveBeenCalledWith("bootstrap",{attempt:4});
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_complete",{attempt:4});
  expect(frames).toHaveLength(0);
  await act(async()=>{presented();});
  await waitFor(()=>expect(frames).toHaveLength(1));
  frames.shift()!(0);await Promise.resolve();
  expect(mocks.invoke).not.toHaveBeenCalledWith("startup_complete",{attempt:4});
  frames.shift()!(16);
  await waitFor(()=>expect(mocks.invoke).toHaveBeenCalledWith("startup_complete",{attempt:4}));
});
