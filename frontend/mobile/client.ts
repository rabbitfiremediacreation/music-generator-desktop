import type { Folder, Song } from "../types";

export const connectionKey = "music-generator-mobile-token";

export interface Connection { token: string; remembered: boolean }
export interface FolderList { folders: Folder[]; all: number; none: number }
export interface SongCard extends Pick<Song, "id" | "status" | "message" | "favorite" | "folder_id" | "output_kind"> {
  title: string;
  duration: number | null;
  bpm: number | null;
  has_audio: boolean;
  has_midi?: boolean;
}
interface Library { songs: SongCard[]; folders: FolderList }

/**
 * Reads the pairing key from the fragment or from storage and removes it from the address.
 * Outside a secure context the page must never hold a key: it is dropped from the address
 * and from storage, and the connection stays empty.
 */
export function readConnection(location: Pick<Location, "hash" | "pathname" | "search">, history: Pick<History, "replaceState">, secure: boolean, storage?: Pick<Storage, "getItem" | "removeItem">): Connection {
  const fragment = new URLSearchParams(location.hash.slice(1));
  if (fragment.has("token")) history.replaceState(null, "", location.pathname + location.search);
  if (!secure) {
    try { storage?.removeItem(connectionKey); } catch { /* Private browsing can deny storage. */ }
    return { token: "", remembered: false };
  }
  let saved = "";
  try { saved = storage?.getItem(connectionKey) || ""; } catch { /* Private browsing can deny storage. */ }
  const paired = fragment.get("token");
  return { token: paired ?? saved, remembered: Boolean(paired || saved) };
}

/** Decode pairing data only. A scanned URL is never used as a navigation target. */
export function pairingToken(value: string): string | null {
  try {
    const url = new URL(value.trim());
    let token: string | null = null;
    if (url.protocol === "http:" || url.protocol === "https:") token = new URLSearchParams(url.hash.slice(1)).get("token");
    if (url.protocol === "musicgenerator:" && url.hostname === "connect") token = url.searchParams.get("token");
    return token && /^[A-Za-z0-9_-]{1,256}$/.test(token) ? token : null;
  } catch { return null; }
}

/** Saves the key only in a secure context; in every other case a saved key is removed. */
export function rememberConnection(token: string, remember: boolean, secure: boolean, storage?: Pick<Storage, "setItem" | "removeItem">): boolean {
  try {
    if (secure && remember && token) storage?.setItem(connectionKey, token);
    else storage?.removeItem(connectionKey);
    return secure && Boolean(storage);
  } catch { return false; }
}

export class AuthenticationError extends Error {}

export class RemoteApi {
  private lifetime = new AbortController();
  constructor(private token: string, private language: string, private unauthorized: () => void) {}
  close() { this.lifetime.abort(); }
  private ensureOpen() { if (this.lifetime.signal.aborted) throw new DOMException("Connection closed", "AbortError"); }
  private async request(path: string, options: RequestInit = {}, allowNotModified = false): Promise<Response> {
    this.ensureOpen();
    if (!path.startsWith("/api/")) throw new Error("Invalid API path");
    if (!globalThis.isSecureContext) throw new Error("Insecure context");
    const headers = new Headers(options.headers);
    headers.set("Authorization", `Bearer ${this.token}`);
    headers.set("X-Lang", this.language);
    const response = await fetch(path, { ...options, headers, signal: this.lifetime.signal, cache: "no-store", credentials: "omit", redirect: "error", mode: "same-origin" });
    this.ensureOpen();
    if (!response.ok && !(allowNotModified && response.status === 304)) {
      let detail = `HTTP ${response.status}`;
      try { const body = await response.json() as { detail?: unknown }; if (typeof body.detail === "string") detail = body.detail; } catch { /* Keep the HTTP status. */ }
      this.ensureOpen();
      if (response.status === 401) {
        this.unauthorized();
        throw new AuthenticationError(detail);
      }
      throw new Error(detail);
    }
    return response;
  }
  async json<T>(path: string, options?: RequestInit): Promise<T> { const value = await (await this.request(path, options)).json() as T; this.ensureOpen(); return value; }
  async library(query: string, etag?: string): Promise<{ data: Library; etag?: string } | null> {
    const options = etag ? { headers: { "If-None-Match": etag } } : undefined;
    const response = await this.request(`/api/pwa/library?${query}`, options, Boolean(etag));
    if (response.status === 304) return null;
    const data = await response.json() as Library;
    this.ensureOpen();
    return { data, etag: response.headers.get("ETag") ?? undefined };
  }
  async write<T>(path: string, method: "POST" | "PATCH", value: unknown): Promise<T> {
    return this.json<T>(path, { method, headers: { "Content-Type": "application/json" }, body: JSON.stringify(value) });
  }
  async blob(path: string): Promise<{ blob: Blob; filename: string | null }> {
    const response = await this.request(path);
    const disposition = response.headers.get("Content-Disposition") || "";
    const encoded = disposition.match(/filename\*=UTF-8''([^;]+)/i)?.[1];
    const plain = disposition.match(/filename="([^"]+)"/i)?.[1];
    let filename = plain || null;
    if (encoded) { try { filename = decodeURIComponent(encoded); } catch { /* Use the ASCII fallback. */ } }
    const blob = await response.blob();
    this.ensureOpen();
    return { blob, filename };
  }
}

export function releaseMedia(audio: HTMLAudioElement | null, objectUrl: string | null) {
  if (audio) { audio.pause(); audio.removeAttribute("src"); audio.load(); }
  if (objectUrl) URL.revokeObjectURL(objectUrl);
}
