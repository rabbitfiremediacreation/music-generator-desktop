import type { ReactNode } from "react";
import { QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import { createAppQueryClient } from "../react/data";
import { GenerationAdmissionProvider } from "../react/generation/admission";
import { I18nProvider } from "../react/i18n";
import { PlayerProvider } from "../react/player";
import type { Song } from "../types";
import type { FlashLiveStatus, FlashStatus, FlashTerms } from "./types";

export const termsFixture: FlashTerms = {
  license: "ACE Music v1 Flash Community License Agreement", text: "Section 5 text\nExhibit A. Acceptable Use Policy", sha256: "shown-hash",
  policy_revision: "2026-12-08", model_revision: "24af681c6be59f85cca8213a898de2e0b854ea04",
  source_url: "https://huggingface.co/ACE-Music/ACE-Music-V1-Flash/blob/24af681c6be59f85cca8213a898de2e0b854ea04/LICENSE",
  accepted: false, record: null,
};
export const acceptedTerms: FlashTerms = { ...termsFixture, accepted: true, record: {
  license: termsFixture.license, license_sha256: termsFixture.sha256, policy_revision: termsFixture.policy_revision,
  model_revision: termsFixture.model_revision, accepted_at: "2026-12-19T10:00:00Z",
} };
export const statusFixture: FlashStatus = {
  installed: false, update_available: false, installing: false, running: false, unsupported_reason: null,
  components: [
    { name: "acemusic", version: "0.3.2", source: "https://github.com/ACE-Music/ACE-Music-V1-Flash/releases/tag/v0.3.2", license: "Apache-2.0", bytes: 4_873_688 },
    { name: "python", version: "3.13", source: "https://github.com/ACE-Music/ACE-Music-V1-Flash/blob/v0.3.2/uv.lock", license: "PSF-2.0", bytes: null },
  ],
  runtime_bytes: 0, sessions_bytes: 0, free_bytes: 500 * 1024 ** 3, folders: ["/data/flash"],
};
export const liveFixture: FlashLiveStatus = { song_id: "song", status: "running", frames: 480_000, sample_rate: 48_000, score: null, keep: false };

export function flashSong(patch: Partial<Song> = {}): Song {
  return {
    id: "song", group_id: "group", created_at: "2026-12-19T10:00:00Z", finished_at: null, status: "done", message: null,
    title: "Harbour", caption: "calm piano", lyrics: "[Instrumental]", seed: 7, engine: "ace-music-flash",
    params: { model_selection: { provider: "ace-music-flash", synthesis: "ace-music-flash-mlx-4bit", language: "" }, prompt: "calm piano", instrumental: true },
    result_meta: { duration: 60, duration_source: "wav", flash: { session_id: "abc", score: "X:1\nK:C\nCDEF|", draft: false } },
    file: "song.wav", audio_missing: false, favorite: false, folder_id: null, letter: "A", path: "/songs/song.wav", ...patch,
  };
}

export function renderFlash(children: ReactNode) {
  const client = createAppQueryClient();
  const tree = (content: ReactNode) => <QueryClientProvider client={client}><I18nProvider><PlayerProvider><GenerationAdmissionProvider>
    {content}</GenerationAdmissionProvider></PlayerProvider></I18nProvider></QueryClientProvider>;
  const view = render(tree(children));
  return { client, ...view, update: (content: ReactNode) => view.rerender(tree(content)) };
}
