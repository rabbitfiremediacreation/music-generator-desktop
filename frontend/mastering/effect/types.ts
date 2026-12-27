/** One effect in a VST 3 bundle, with the settings from its window. Without `state` it starts with its own. */
export interface MasterEffect { bundle: string; class_id: string; name: string; vendor: string; state?: string }

/** A layer of a mixer project that an effect was rendered into. `source` is the audio role that went in. */
export interface TrackEffect extends MasterEffect { role: string; source: string }

/** Why a bundle or an effect cannot be used. The text for it is `effect_<problem>`. */
export type EffectProblem = "crashed" | "hung" | "missing" | "not_loaded" | "not_stereo" | "no_window" | "settings" | "sample_rate" | "processing" | "internal";
export interface BrokenBundle { bundle: string; problem: EffectProblem }

/** What the last search on this computer found. */
export interface EffectList { searched: boolean; effects: MasterEffect[]; broken: BrokenBundle[] }

/** What the host reports about an open window. */
export type WindowChange = "opened" | "silent" | { settings: string };
export type LiveChange = "opened" | "closed" | "no_window" | { settings: string } | { ready: number };

export const sameEffect = (one: MasterEffect, other: MasterEffect) => one.bundle === other.bundle && one.class_id === other.class_id;
