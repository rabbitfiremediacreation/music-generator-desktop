// @vitest-environment happy-dom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { AuthenticationError, connectionKey, pairingToken, readConnection, releaseMedia, rememberConnection, RemoteApi } from "./client";

const http = vi.fn();
beforeEach(() => { http.mockReset(); vi.stubGlobal("isSecureContext", true); });
afterEach(() => { vi.restoreAllMocks(); vi.unstubAllGlobals(); });

it("takes a pairing key from the fragment and removes it from the address before making requests", () => {
  const history = { replaceState: vi.fn() };
  const storage = { getItem: vi.fn(() => "old-key"), removeItem: vi.fn() };
  expect(readConnection({ hash: "#token=new-key", pathname: "/mobile/", search: "" }, history, true, storage)).toEqual({ token: "new-key", remembered: true });
  expect(storage.removeItem).not.toHaveBeenCalled();
  expect(history.replaceState).toHaveBeenCalledWith(null, "", "/mobile/");
  expect(storage.getItem).toHaveBeenCalledWith(connectionKey);
});

it("discards a key from the address and from storage outside a secure context", () => {
  const history = { replaceState: vi.fn() };
  const storage = { getItem: vi.fn(() => "old-key"), removeItem: vi.fn() };
  expect(readConnection({ hash: "#token=new-key", pathname: "/mobile/", search: "" }, history, false, storage)).toEqual({ token: "", remembered: false });
  expect(history.replaceState).toHaveBeenCalledWith(null, "", "/mobile/");
  expect(storage.getItem).not.toHaveBeenCalled();
  expect(storage.removeItem).toHaveBeenCalledWith(connectionKey);
  const denied = { getItem: vi.fn(), removeItem: () => { throw new Error("denied"); } };
  expect(readConnection({ hash: "", pathname: "/mobile/", search: "" }, history, false, denied)).toEqual({ token: "", remembered: false });
});

it("never saves a key outside a secure context", () => {
  const storage = { setItem: vi.fn(), removeItem: vi.fn() };
  expect(rememberConnection("key", true, false, storage)).toBe(false);
  expect(storage.setItem).not.toHaveBeenCalled();
  expect(storage.removeItem).toHaveBeenCalledWith(connectionKey);
});

it("refuses to send the key from a page that was not loaded over a secure connection", async () => {
  vi.stubGlobal("isSecureContext", false);
  vi.stubGlobal("fetch", http);
  await expect(new RemoteApi("secret", "en", vi.fn()).json("/api/queue")).rejects.toThrow("Insecure context");
  expect(http).not.toHaveBeenCalled();
});

it("continues pairing in memory when storage is denied and saves a key only when opted in", () => {
  const denied = { getItem: () => { throw new Error("denied"); }, removeItem: vi.fn() };
  expect(readConnection({ hash: "#token=key", pathname: "/mobile/", search: "" }, { replaceState: vi.fn() }, true, denied).token).toBe("key");
  const storage = { setItem: vi.fn(), removeItem: vi.fn() };
  rememberConnection("key", false, true, storage);
  expect(storage.setItem).not.toHaveBeenCalled();
  expect(storage.removeItem).toHaveBeenCalledWith(connectionKey);
  rememberConnection("key", true, true, storage);
  expect(storage.setItem).toHaveBeenCalledWith(connectionKey, "key");
});

it("keeps the key in the authorization header, refuses external paths and avoids cached API data", async () => {
  vi.stubGlobal("fetch", http.mockResolvedValue(new Response('{"ok":true}', { headers: { "Content-Type": "application/json" } })));
  const api = new RemoteApi("secret", "de", vi.fn());
  await expect(api.json("/api/queue")).resolves.toEqual({ ok: true });
  const [path, options] = http.mock.lastCall!;
  expect(path).toBe("/api/queue");
  expect(options.headers.get("Authorization")).toBe("Bearer secret");
  expect(options.headers.get("X-Lang")).toBe("de");
  expect(options).toMatchObject({ cache: "no-store", credentials: "omit", redirect: "error", mode: "same-origin" });
  await expect(api.json("https://external.test/api/songs")).rejects.toThrow("Invalid API path");
  api.close();
  expect(options.signal.aborted).toBe(true);
});

it("revokes the session on a rejected key and preserves the server's error message", async () => {
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response('{"detail":"key changed"}', { status: 401 })));
  const invalid = vi.fn(), api = new RemoteApi("old", "en", invalid);
  await expect(api.json("/api/songs")).rejects.toBeInstanceOf(AuthenticationError);
  expect(invalid).toHaveBeenCalledOnce();
});

it("fetches downloads with authorization and reads UTF-8 download names", async () => {
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(new Response(new Blob(["audio"]), { headers: { "Content-Disposition": "attachment; filename=\"song.wav\"; filename*=UTF-8''Regen%20am%20Meer.wav" } })));
  const value = await new RemoteApi("key", "en", vi.fn()).blob("/api/songs/one/audio?download=true");
  expect(value.filename).toBe("Regen am Meer.wav");
  expect(await value.blob.text()).toBe("audio");
});

it("releases the player and its blob when disconnecting or changing tracks", () => {
  const revoke = vi.fn(); vi.stubGlobal("URL", Object.assign(URL, { revokeObjectURL: revoke }));
  const audio = { pause: vi.fn(), removeAttribute: vi.fn(), load: vi.fn() };
  releaseMedia(audio as unknown as HTMLAudioElement, "blob:track");
  expect(audio.pause).toHaveBeenCalledOnce(); expect(audio.removeAttribute).toHaveBeenCalledWith("src"); expect(audio.load).toHaveBeenCalledOnce(); expect(revoke).toHaveBeenCalledWith("blob:track");
});

it("discards an old media response when its connection closes while reading the body", async () => {
  let finish!: (blob: Blob) => void;
  const response = { ok: true, headers: new Headers(), blob: () => new Promise<Blob>(resolve => { finish = resolve; }) };
  vi.stubGlobal("fetch", vi.fn().mockResolvedValue(response));
  const api = new RemoteApi("key", "en", vi.fn());
  const pending = api.blob("/api/songs/one/audio");
  await vi.waitFor(() => expect(finish).toBeTypeOf("function"));
  api.close(); finish(new Blob(["audio"]));
  await expect(pending).rejects.toMatchObject({ name: "AbortError" });
});


it("remembers a URL pairing automatically without an existing saved key", () => {
  expect(readConnection({ hash: "#token=paired-key", pathname: "/mobile/", search: "" }, { replaceState: vi.fn() }, true)).toEqual({ token: "paired-key", remembered: true });
});

it("extracts only the key from web or native connection QR data", () => {
  expect(pairingToken("https://studio.local:8768/mobile/#token=web-key")).toBe("web-key");
  expect(pairingToken("musicgenerator://connect?server=http%3A%2F%2Fstudio.local%3A8767&token=native_key")).toBe("native_key");
  expect(pairingToken("https://unrelated.test/#token=local-key")).toBe("local-key");
  expect(pairingToken("javascript:alert(1)#token=bad")).toBeNull();
  expect(pairingToken("musicgenerator://other?token=bad")).toBeNull();
  expect(pairingToken("https://studio.local/mobile/?token=in-query")).toBeNull();
  expect(pairingToken("not a QR connection")).toBeNull();
  expect(pairingToken("https://studio.local/mobile/#token=bad%0Akey")).toBeNull();
});
