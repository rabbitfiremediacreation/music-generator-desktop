import { profileKey, selectionLabel } from "../creator-models";
import { hasModelEngine, profile } from "../model-options";
import type { ModelAbilities, ModelCatalog, ModelSelection } from "../types";

const SHORTEST_SONG_LIMIT = 60;
/** Free space that has to remain after a download, as in the model manager. */
const SPACE_RESERVE = 512 * 1024 ** 2;

export type EasyModel = ReturnType<typeof easyModel>;

/** Whether a prompt, a style and a length are all this model needs to make a song. */
function makesSongs({ output_kind, bars, reference_audio, sound_effects, max_duration }: ModelAbilities): boolean {
  return output_kind !== "midi" && !bars?.length && !reference_audio && !sound_effects && max_duration >= SHORTEST_SONG_LIMIT;
}

/** The engine package to install for this model, or undefined while its engine is in place. */
function missingEngine(catalog: ModelCatalog, selection: ModelSelection) {
  if (hasModelEngine(catalog, selection) && profile(catalog, selection).metadata?.engine_installed !== false) return undefined;
  return { id: selection.provider === "ace-step" ? "ace-step" : profile(catalog, selection).metadata?.engine_package };
}

export function easyModel(catalog: ModelCatalog, selection: ModelSelection) {
  const { metadata, verified, download } = profile(catalog, selection);
  return {
    value: profileKey(selection), label: selectionLabel(catalog, selection, true), selection, metadata,
    ready: verified, modelBytes: download, engine: missingEngine(catalog, selection),
  };
}

/** The publisher's engine is only offered where no open native one runs the same model, or once it is set up. */
function isPreferred(model: EasyModel, models: readonly EasyModel[]): boolean {
  return model.ready || !!model.metadata?.runtime.open_native ||
    !models.some(other => other.metadata?.runtime.open_native && other.selection.provider === model.selection.provider);
}

/**
 * One entry per model that suits this computer. Of several variants an installed one wins, then the first in the catalog.
 * `recommended` comes from the hardware alone, so models whose engine is still missing are part of it.
 */
export function easyModels(catalog: ModelCatalog, recommended: readonly ModelSelection[]): EasyModel[] {
  const models = new Map<string, EasyModel>();
  for (const selection of recommended) {
    const model = easyModel(catalog, selection);
    if (model.metadata && !makesSongs(model.metadata.capabilities)) continue;
    if (model.metadata?.acquisition === "manual" && !model.ready) continue;
    if (model.metadata?.runtime.open_native && model.engine && !model.engine.id) continue;
    const name = `${selection.provider}:${model.metadata?.name ?? selection.synthesis}`;
    if (!models.has(name) || (model.ready && !models.get(name)!.ready)) models.set(name, model);
  }
  const offered = [...models.values()];
  return offered.filter(model => isPreferred(model, offered));
}

/** The largest ACE-Step starter the hardware rules recommend. They list the smaller one first. */
export function bestModel(models: readonly EasyModel[]): EasyModel | undefined {
  return models.filter(model => model.selection.provider === "ace-step").at(-1) ?? models[0];
}

export function spaceLow(bytes: number, free: number | null): boolean {
  return bytes > 0 && free !== null && bytes + SPACE_RESERVE > free;
}
