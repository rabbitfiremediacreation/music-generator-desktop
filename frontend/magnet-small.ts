import type { Generation, ModelSelection } from "./types";

export const PROFILE = "magnet-small-30secs";
export const PROVIDER = "audiocraft";
export const AUDIOCRAFT_VERSION = "1.3.0";
export const AUDIOCRAFT_REVISION = "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c";
export const DESKTOP_RUNTIME = "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c+desktop.1";
export const CHECKPOINT_REVISION = "7d62a3ef839d51abb5f087ac72732d6f45301460";
export const PRECISION = "PyTorch";
export const DEVICE = "cpu";
export const DURATION_SECONDS = 30;
export const CODEBOOK_STAGES = 4;
export const SAMPLE_RATE = 32_000;
export const CODEC_FRAME_RATE = 50;
export const MAX_SEED = 4_294_967_295;
export const MAX_STAGE_STEPS = 200;
export const MAX_TEMPERATURE = 20;
export const MAX_CFG = 50;
export const SPAN_ARRANGEMENTS = ["nonoverlap", "stride1"] as const;

export const DEFAULT_USE_SAMPLING = true;
export const DEFAULT_TOP_K = 0;
export const DEFAULT_TOP_P = 0.9;
export const DEFAULT_TEMPERATURE = 3;
export const DEFAULT_MAX_CFG_COEF = 10;
export const DEFAULT_MIN_CFG_COEF = 1;
export const DEFAULT_DECODING_STEPS = [20, 10, 10, 10] as const;
export const DEFAULT_SPAN_ARRANGEMENT = "nonoverlap";
export const RECOMMENDED_30S_DECODING_STEPS = [60, 10, 10, 10] as const;
export const RECOMMENDED_30S_SPAN = "stride1";

export type SpanArrangement = (typeof SPAN_ARRANGEMENTS)[number];
export type MagnetUiPlacement = "direct" | "advanced" | "engine_fixed";

export interface MagnetOptions {
  use_sampling?: boolean;
  top_k?: number;
  top_p?: number;
  temperature?: number;
  max_cfg_coef?: number;
  min_cfg_coef?: number;
  decoding_steps?: number[];
  span_arrangement?: SpanArrangement;
}

export type MagnetSongParams = Generation & { magnet?: MagnetOptions };

export interface MagnetEffective {
  use_sampling: boolean;
  top_k: number;
  top_p: number;
  temperature: number;
  max_cfg_coef: number;
  min_cfg_coef: number;
  decoding_steps: number[];
  span_arrangement: SpanArrangement;
}

export interface MagnetParameter {
  id: keyof MagnetEffective | "duration" | "seed";
  kind: "integer" | "float" | "boolean" | "enum" | "integer_list";
  units: string;
  min?: number;
  max?: number;
  default: number | string | boolean | number[];
  runnerValue: number | string | boolean | number[];
  ui: MagnetUiPlacement;
  runnerFlag: string;
  dependsOn: string[];
}

export const PARAMETERS: MagnetParameter[] = [
  {
    id: "duration", kind: "float", units: "seconds", min: 30, max: 30, default: 30, runnerValue: 30,
    ui: "direct", runnerFlag: "--duration", dependsOn: [],
  },
  {
    id: "seed", kind: "integer", units: "unsigned 32-bit", min: -1, max: MAX_SEED, default: -1, runnerValue: "torch.manual_seed",
    ui: "direct", runnerFlag: "--seed", dependsOn: [],
  },
  {
    id: "use_sampling", kind: "boolean", units: "", default: DEFAULT_USE_SAMPLING, runnerValue: DEFAULT_USE_SAMPLING,
    ui: "advanced", runnerFlag: "--use-sampling", dependsOn: [],
  },
  {
    id: "temperature", kind: "float", units: "softmax temperature", min: 0, max: MAX_TEMPERATURE,
    default: DEFAULT_TEMPERATURE, runnerValue: DEFAULT_TEMPERATURE,
    ui: "advanced", runnerFlag: "--temperature", dependsOn: ["use_sampling"],
  },
  {
    id: "top_p", kind: "float", units: "nucleus", min: 0, max: 1, default: DEFAULT_TOP_P, runnerValue: DEFAULT_TOP_P,
    ui: "advanced", runnerFlag: "--top-p", dependsOn: ["use_sampling"],
  },
  {
    id: "top_k", kind: "integer", units: "tokens", min: 0, max: 2_147_483_647, default: DEFAULT_TOP_K, runnerValue: DEFAULT_TOP_K,
    ui: "advanced", runnerFlag: "--top-k", dependsOn: ["use_sampling", "top_p"],
  },
  {
    id: "max_cfg_coef", kind: "float", units: "CFG start", min: 0, max: MAX_CFG,
    default: DEFAULT_MAX_CFG_COEF, runnerValue: DEFAULT_MAX_CFG_COEF,
    ui: "advanced", runnerFlag: "--max-cfg-coef", dependsOn: [],
  },
  {
    id: "min_cfg_coef", kind: "float", units: "CFG end", min: 0, max: MAX_CFG,
    default: DEFAULT_MIN_CFG_COEF, runnerValue: DEFAULT_MIN_CFG_COEF,
    ui: "advanced", runnerFlag: "--min-cfg-coef", dependsOn: ["max_cfg_coef"],
  },
  {
    id: "decoding_steps", kind: "integer_list", units: "masking iterations per RVQ codebook",
    min: 1, max: MAX_STAGE_STEPS, default: [...DEFAULT_DECODING_STEPS], runnerValue: [...DEFAULT_DECODING_STEPS],
    ui: "advanced", runnerFlag: "--decoding-steps", dependsOn: [],
  },
  {
    id: "span_arrangement", kind: "enum", units: "", default: DEFAULT_SPAN_ARRANGEMENT, runnerValue: DEFAULT_SPAN_ARRANGEMENT,
    ui: "advanced", runnerFlag: "--span-arrangement", dependsOn: [],
  },
];

export function magnetParameter(id: string): MagnetParameter | undefined {
  return PARAMETERS.find(parameter => parameter.id === id);
}

export function matches(synthesis = ""): boolean {
  return (synthesis.split(/[/\\]/).pop() ?? synthesis) === PROFILE;
}

export function matchesSelection(selection?: ModelSelection | null): boolean {
  return selection?.provider === PROVIDER && matches(selection.synthesis);
}

export function defaults(): MagnetEffective {
  return {
    use_sampling: DEFAULT_USE_SAMPLING,
    top_k: DEFAULT_TOP_K,
    top_p: DEFAULT_TOP_P,
    temperature: DEFAULT_TEMPERATURE,
    max_cfg_coef: DEFAULT_MAX_CFG_COEF,
    min_cfg_coef: DEFAULT_MIN_CFG_COEF,
    decoding_steps: [...DEFAULT_DECODING_STEPS],
    span_arrangement: DEFAULT_SPAN_ARRANGEMENT,
  };
}

function magnetSource(params: MagnetSongParams = {}): MagnetOptions {
  return params.magnet ?? params as MagnetOptions;
}

function finite(value: number | undefined, min: number, max: number): boolean {
  return value == null || (Number.isFinite(value) && value >= min && value <= max);
}

export function validate(requested: MagnetOptions & { duration?: number; seed?: number } = {}): string | undefined {
  if (requested.duration != null && requested.duration !== DURATION_SECONDS) return "magnet_invalid_duration";
  if (requested.seed != null && !(requested.seed === -1 || (Number.isInteger(requested.seed) && requested.seed >= 0 && requested.seed <= MAX_SEED))) {
    return "magnet_invalid_seed";
  }
  if (requested.use_sampling != null && typeof requested.use_sampling !== "boolean") return "magnet_invalid_use_sampling";
  if (requested.top_k != null && (!Number.isInteger(requested.top_k) || requested.top_k < 0)) return "magnet_invalid_top_k";
  if (!finite(requested.top_p, 0, 1)) return "magnet_invalid_top_p";
  if (!finite(requested.temperature, 0, MAX_TEMPERATURE)) return "magnet_invalid_temperature";
  if (!finite(requested.max_cfg_coef, 0, MAX_CFG)) return "magnet_invalid_max_cfg_coef";
  if (!finite(requested.min_cfg_coef, 0, MAX_CFG)) return "magnet_invalid_min_cfg_coef";
  if (requested.min_cfg_coef != null && requested.max_cfg_coef != null && requested.min_cfg_coef > requested.max_cfg_coef) {
    return "magnet_invalid_cfg_anneal";
  }
  if (requested.decoding_steps && (requested.decoding_steps.length !== CODEBOOK_STAGES ||
    requested.decoding_steps.some(step => !Number.isInteger(step) || step < 1 || step > MAX_STAGE_STEPS))) {
    return "magnet_invalid_decoding_steps";
  }
  if (requested.span_arrangement && !SPAN_ARRANGEMENTS.includes(requested.span_arrangement)) {
    return "magnet_invalid_span_arrangement";
  }
}

export function effective(requested: MagnetOptions = {}): MagnetEffective {
  const fallback = defaults();
  return {
    use_sampling: requested.use_sampling ?? fallback.use_sampling,
    top_k: requested.top_k ?? fallback.top_k,
    top_p: requested.top_p ?? fallback.top_p,
    temperature: requested.temperature ?? fallback.temperature,
    max_cfg_coef: requested.max_cfg_coef ?? fallback.max_cfg_coef,
    min_cfg_coef: requested.min_cfg_coef ?? fallback.min_cfg_coef,
    decoding_steps: requested.decoding_steps ? [...requested.decoding_steps] : [...fallback.decoding_steps],
    span_arrangement: requested.span_arrangement ?? fallback.span_arrangement,
  };
}

/** Restore a stored job. Missing MAGNeT fields keep the AudioCraft 1.3.0 API defaults. */
export function restoreFromSong(params: MagnetSongParams = {}): MagnetEffective {
  return effective(magnetSource(params));
}

export function requestFromEditor(values: MagnetEffective): MagnetSongParams {
  return {
    duration: DURATION_SECONDS,
    magnet: {
      use_sampling: values.use_sampling,
      top_k: values.top_k,
      top_p: values.top_p,
      temperature: values.temperature,
      max_cfg_coef: values.max_cfg_coef,
      min_cfg_coef: values.min_cfg_coef,
      decoding_steps: [...values.decoding_steps],
      span_arrangement: values.span_arrangement,
    },
  };
}

export function compatibleOnModelChange(previous: MagnetSongParams, nextSynthesis: string): MagnetSongParams {
  if (!matches(nextSynthesis)) {
    const { magnet: _magnet, ...rest } = previous;
    return rest;
  }
  return { ...previous, ...requestFromEditor(restoreFromSong(previous)) };
}

export function generationKwargs(values: MagnetEffective): Record<string, unknown> {
  return {
    use_sampling: values.use_sampling,
    top_k: values.top_k,
    top_p: values.top_p,
    temperature: values.temperature,
    max_cfg_coef: values.max_cfg_coef,
    min_cfg_coef: values.min_cfg_coef,
    decoding_steps: [...values.decoding_steps],
    span_arrangement: values.span_arrangement,
  };
}

export const NON_DEFAULT_REGRESSION: MagnetEffective = {
  use_sampling: true,
  top_k: 0,
  top_p: 0.9,
  temperature: 1.5,
  max_cfg_coef: 10,
  min_cfg_coef: 1,
  decoding_steps: [...RECOMMENDED_30S_DECODING_STEPS],
  span_arrangement: RECOMMENDED_30S_SPAN,
};

const en = {
  settings: "MAGNeT settings",
  use_sampling: "Sampling",
  temperature: "Temperature",
  top_p: "Top-p",
  top_k: "Top-k",
  max_cfg_coef: "Max CFG",
  min_cfg_coef: "Min CFG",
  decoding_steps: "Decoding stages",
  stage: (index: number) => `Stage ${index + 1}`,
  span_arrangement: "Span arrangement",
  nonoverlap: "Non-overlapping",
  stride1: "Overlapping (stride1)",
  reset: "Reset MAGNeT settings",
  magnet_invalid_duration: "MAGNeT Small 30s always generates a 30-second clip.",
  magnet_invalid_seed: "Use a seed from 0 to 4,294,967,295, or −1 to pick one at random.",
  magnet_invalid_temperature: "Temperature must be between 0 and 20.",
  magnet_invalid_top_p: "Top-p must be between 0 and 1. 0 switches sampling to top-k.",
  magnet_invalid_top_k: "Top-k must be 0 or a positive integer.",
  magnet_invalid_max_cfg_coef: "Max CFG must be between 0 and 50.",
  magnet_invalid_min_cfg_coef: "Min CFG must be between 0 and 50.",
  magnet_invalid_cfg_anneal: "Min CFG cannot be greater than max CFG.",
  magnet_invalid_decoding_steps: "Provide four codebook stages from 1 to 200 decoding steps each.",
  magnet_invalid_span_arrangement: "Choose non-overlapping spans or overlapping stride1 spans.",
};

const de: typeof en = {
  settings: "MAGNeT-Einstellungen",
  use_sampling: "Sampling",
  temperature: "Temperatur",
  top_p: "Top-p",
  top_k: "Top-k",
  max_cfg_coef: "Max. CFG",
  min_cfg_coef: "Min. CFG",
  decoding_steps: "Dekodierstufen",
  stage: (index: number) => `Stufe ${index + 1}`,
  span_arrangement: "Span-Anordnung",
  nonoverlap: "Ohne Überlappung",
  stride1: "Überlappend (stride1)",
  reset: "MAGNeT-Einstellungen zurücksetzen",
  magnet_invalid_duration: "MAGNeT Small 30s erzeugt immer einen 30-Sekunden-Clip.",
  magnet_invalid_seed: "Verwende einen Seed von 0 bis 4.294.967.295 oder −1 für einen Zufallswert.",
  magnet_invalid_temperature: "Die Temperatur muss zwischen 0 und 20 liegen.",
  magnet_invalid_top_p: "Top-p muss zwischen 0 und 1 liegen. 0 schaltet auf Top-k um.",
  magnet_invalid_top_k: "Top-k muss 0 oder eine positive ganze Zahl sein.",
  magnet_invalid_max_cfg_coef: "Max. CFG muss zwischen 0 und 50 liegen.",
  magnet_invalid_min_cfg_coef: "Min. CFG muss zwischen 0 und 50 liegen.",
  magnet_invalid_cfg_anneal: "Min. CFG darf nicht größer als Max. CFG sein.",
  magnet_invalid_decoding_steps: "Gib vier Codebook-Stufen mit je 1 bis 200 Dekodierschritten an.",
  magnet_invalid_span_arrangement: "Wähle nicht überlappende Spans oder überlappende stride1-Spans.",
};

export const magnetText = (language: string) => language === "de" ? de : en;

export function magnetErrorText(message: string, language: string): string {
  const t = magnetText(language);
  return message.startsWith("magnet_") && Object.hasOwn(t, message) ? t[message as keyof typeof t] as string : message;
}
