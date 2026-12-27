import type { Channel } from "@tauri-apps/api/core";
import { previewInsert } from "./browser-preview-insert";
import type { EffectList, MasterEffect, WindowChange } from "./mastering/effect/types";

type Handler = (args: Record<string, unknown>) => unknown;

const folder = "/Library/Audio/Plug-Ins/VST3";
const effect = (name: string, vendor: string): MasterEffect => ({ bundle: `${folder}/${name}.vst3`, class_id: name, name, vendor });
/** Works on the second look, like an effect that asked for its licence during the search. */
const licensed = effect("Licensed EQ", "Demo Audio");
const found: EffectList = {
  searched: true, effects: [effect("Bus Glue", "Demo Audio"), effect("Tape Colour", "Demo Audio")],
  broken: [{ bundle: `${folder}/Old Reverb.vst3`, problem: "not_loaded" }, { bundle: licensed.bundle, problem: "hung" }],
};

/** Stands in for the search and the windows of VST 3 effects. A window stays open until the dialog closes it. */
export function previewEffects(): Record<string, Handler> {
  let list: EffectList = { searched: false, effects: [], broken: [] }, close: (() => void) | undefined;
  return {
    ...previewInsert(),
    master_effects: () => list,
    search_master_effects: () => list = found,
    check_master_effect: ({ bundle }) => bundle === licensed.bundle ? list = {
      ...list, effects: [...list.effects, licensed], broken: list.broken.filter(item => item.bundle !== bundle),
    } : list,
    open_master_effect: ({ changes }) => new Promise(resolve => {
      close = () => resolve("ZGVtbw==");
      (changes as Channel<WindowChange>).onmessage("opened");
    }),
    stop_master_effect: () => close?.(),
  };
}
