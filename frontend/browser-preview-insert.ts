import type { Channel } from "@tauri-apps/api/core";
import type { LiveChange, MasterEffect } from "./mastering/effect/types";
import { HEADER } from "./mastering/live/insert";

type Args = Record<string, unknown>;

/** Browser demo only. A small audible stand-in, with a mix slider in place of a native window. */
export function previewInsert() {
  let session: {
    request: number; effect: MasterEffect; mix: number; changes: Channel<LiveChange>;
    editor?: HTMLLabelElement; stop: () => void;
  } | undefined;

  function active(request: unknown) {
    if (!session || session.request !== request) throw new Error("effect_processing");
    return session;
  }

  return {
    start_master_insert: (args: Args) => new Promise<void>(resolve => {
      session?.stop();
      const effect = args.effect as MasterEffect, changes = args.changes as Channel<LiveChange>;
      const mix = effect.state ? Number(atob(effect.state)) : NaN;
      session = {
        request: Number(args.request), effect, changes, mix: Number.isFinite(mix) ? mix : 75,
        stop() { this.editor?.remove(); resolve(); },
      };
      changes.onmessage({ ready: 0 });
    }),
    process_master_insert: (args: Args) => {
      const buffer = args as unknown as ArrayBuffer;
      const { effect, mix } = active(Number(new DataView(buffer).getBigUint64(0, true)));
      const samples = new Float32Array(buffer, HEADER);
      const drive = effect.name === "Tape Colour" ? 6 : 3;
      for (let i = 0; i < samples.length; i++) {
        const input = samples[i], wet = Math.tanh(input * drive) / 4;
        samples[i] = input + (wet - input) * mix / 100;
      }
      return buffer.slice(HEADER);
    },
    master_insert_window: ({ request, show }: Args) => {
      const item = active(request);
      item.editor?.remove();
      if (!show) return item.changes.onmessage("closed");
      const label = item.editor = document.createElement("label");
      label.className = "master-effect-status small";
      const title = document.createElement("strong"), slider = document.createElement("input");
      slider.type = "range";
      slider.value = String(item.mix);
      slider.oninput = () => {
        item.mix = slider.valueAsNumber;
        title.textContent = `Demo · ${item.effect.name} · Mix ${item.mix}%`;
        item.changes.onmessage({ settings: btoa(slider.value) });
      };
      label.append(title, slider);
      document.querySelector(".master-dialog .master-effect")?.append(label);
      slider.dispatchEvent(new Event("input"));
      item.changes.onmessage("opened");
    },
    master_insert_settings: ({ request }: Args) => btoa(String(active(request).mix)),
    stop_master_insert: ({ request }: Args) => {
      if (session && session.request === request) {
        session.stop();
        session = undefined;
      }
    },
  };
}
