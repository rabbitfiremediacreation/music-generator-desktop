// @vitest-environment happy-dom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { profileKey } from "../creator-models";
import { setLang } from "../i18n.js";
import { I18nProvider } from "../react/i18n";
import { catalogWithStableAudio } from "../react/models/model-fixtures";
import type { ModelSelection } from "../types";
import { SoundEffectsEntry } from "./SoundEffectsEntry";

beforeEach(() => setLang("de"));
afterEach(cleanup);

function mount({ enabled = true, installed = false, chosen }: { enabled?: boolean; installed?: boolean; chosen?: "sound" } = {}) {
  const catalog = catalogWithStableAudio(true);
  const profiles = catalog.profiles!.filter(profile => profile.selection.synthesis.includes("small-sfx"));
  if (enabled) for (const profile of profiles) profile.capabilities.sound_effects = true;
  const selections: ModelSelection[] = profiles.map(profile => profile.selection);
  const onChoose = vi.fn(), onInstall = vi.fn();
  render(<I18nProvider><SoundEffectsEntry catalog={catalog} disabled={false} chosen={chosen && selections[0]}
    ready={installed ? [{ value: profileKey(selections[1]) }] : []} onChoose={onChoose} onInstall={onInstall} /></I18nProvider>);
  return { selections, onChoose, onInstall };
}
const button = () => screen.queryByRole("button", { name: "Soundeffekt erstellen" });

it("stays away while the switch is off or a sound effects model is chosen", () => {
  mount({ enabled: false });
  expect(button()).toBeNull();
  cleanup();
  mount({ chosen: "sound" });
  expect(button()).toBeNull();
});

it("chooses the installed sound effects model", () => {
  const { selections, onChoose, onInstall } = mount({ installed: true });
  fireEvent.click(button()!);
  expect(onChoose).toHaveBeenCalledWith(profileKey(selections[1]));
  expect(onInstall).not.toHaveBeenCalled();
});

it("names the missing model and opens its page", () => {
  const { selections, onChoose, onInstall } = mount();
  expect(screen.getByText(/Dafür brauchst du noch das Modell Stable Audio 3 Small SFX/)).toBeTruthy();
  fireEvent.click(button()!);
  expect(onInstall).toHaveBeenCalledWith(selections[0]);
  expect(onChoose).not.toHaveBeenCalled();
});
