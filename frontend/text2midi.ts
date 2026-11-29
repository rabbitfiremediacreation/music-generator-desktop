/** Text2midi generation-parameter inventory for the pinned AMAAI Lab CPU runner. */

export type Text2midiParameterType = "integer" | "float" | "string";
export type Text2midiUiPlacement = "direct" | "advanced" | "session" | "engine_fixed";

export interface Text2midiParameter {
  id: string;
  kind: Text2midiParameterType;
  units: string;
  min?: number;
  max?: number;
  default: number | string;
  runnerDefault: number | string;
  ui: Text2midiUiPlacement;
  runnerField: string;
  dependsOn: string[];
}

export interface Text2midiOptions {
  max_tokens?: number;
  temperature?: number;
}

export const TEXT2MIDI_PINNED_RUNTIME_REVISION = "f3245ee402b29ba00b86c6eb9813032f3f05954f";
export const TEXT2MIDI_PINNED_MODEL_REVISION = "9bc91479c4a9b08a9a28a7dcfb3f1a56ee2ded36";
export const TEXT2MIDI_PINNED_ENCODER_REVISION = "7bcac572ce56db69c1ea7c8af255c5d7c9672fc2";
export const TEXT2MIDI_DEFAULT_MAX_TOKENS = 512;
export const TEXT2MIDI_MAX_TOKENS = 2000;
export const TEXT2MIDI_DEFAULT_TEMPERATURE = 1;
export const TEXT2MIDI_MAX_TEMPERATURE = 2;
export const TEXT2MIDI_PROMPT_TOKEN_LIMIT = 512;
export const TEXT2MIDI_PRECISION = "cpu-fp32";

const PARAMETERS: Text2midiParameter[] = [
  {
    id: "caption",
    kind: "string",
    units: "caption",
    default: "",
    runnerDefault: "",
    ui: "direct",
    runnerField: "--prompt",
    dependsOn: [],
  },
  {
    id: "seed",
    kind: "integer",
    units: "u32 seed",
    min: 0,
    max: 4_294_967_295,
    default: -1,
    runnerDefault: "",
    ui: "direct",
    runnerField: "--seed",
    dependsOn: [],
  },
  {
    id: "max_tokens",
    kind: "integer",
    units: "REMI tokens",
    min: 1,
    max: TEXT2MIDI_MAX_TOKENS,
    default: TEXT2MIDI_DEFAULT_MAX_TOKENS,
    runnerDefault: TEXT2MIDI_DEFAULT_MAX_TOKENS,
    ui: "direct",
    runnerField: "--max-tokens",
    dependsOn: [],
  },
  {
    id: "temperature",
    kind: "float",
    units: "sampling temperature",
    min: 0,
    max: TEXT2MIDI_MAX_TEMPERATURE,
    default: TEXT2MIDI_DEFAULT_TEMPERATURE,
    runnerDefault: TEXT2MIDI_DEFAULT_TEMPERATURE,
    ui: "advanced",
    runnerField: "--temperature",
    dependsOn: [],
  },
  {
    id: "prompt_token_limit",
    kind: "integer",
    units: "FLAN-T5 tokens",
    min: TEXT2MIDI_PROMPT_TOKEN_LIMIT,
    max: TEXT2MIDI_PROMPT_TOKEN_LIMIT,
    default: TEXT2MIDI_PROMPT_TOKEN_LIMIT,
    runnerDefault: TEXT2MIDI_PROMPT_TOKEN_LIMIT,
    ui: "engine_fixed",
    runnerField: "tokenizer max_length",
    dependsOn: ["flan-t5-base"],
  },
];

export const TEXT2MIDI_PROFILE = {
  provider: "text2midi",
  family: "text2midi",
  precision: TEXT2MIDI_PRECISION,
  revision: TEXT2MIDI_PINNED_RUNTIME_REVISION,
  modelRevision: TEXT2MIDI_PINNED_MODEL_REVISION,
  encoderRevision: TEXT2MIDI_PINNED_ENCODER_REVISION,
  parameters: PARAMETERS,
};

export function text2midiParameter(id: string): Text2midiParameter | undefined {
  return TEXT2MIDI_PROFILE.parameters.find(parameter => parameter.id === id);
}

export function text2midiField(
  params: { text2midi?: Text2midiOptions } & Record<string, unknown>,
  field: keyof Text2midiOptions,
): number | undefined {
  return params.text2midi?.[field]
    ?? (typeof params[field] === "number" ? params[field] as number : undefined);
}

export function text2midiOptionsError(options: Text2midiOptions): string | undefined {
  const tokens = options.max_tokens;
  if (tokens !== undefined && (!Number.isInteger(tokens) || tokens < 1 || tokens > TEXT2MIDI_MAX_TOKENS)) {
    return "text2midi_invalid_options";
  }
  const temperature = options.temperature;
  if (temperature !== undefined && !(Number.isFinite(temperature) && temperature >= 0 && temperature <= TEXT2MIDI_MAX_TEMPERATURE)) {
    return "text2midi_invalid_options";
  }
}
