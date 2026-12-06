import {
  ACE_MAX_INFERENCE_STEPS,
  type AceParameter,
  type AceProfile,
} from "./ace-parameters";

export const ACE_BASE_FAMILY = "acestep-v15-base";

const BASE_PARAMETERS: AceParameter[] = [
  {
    id: "inference_steps",
    kind: "integer",
    units: "DiT steps",
    min: 1,
    max: ACE_MAX_INFERENCE_STEPS,
    default: 80,
    runnerAuto: 50,
    ui: "advanced",
    runnerField: "inference_steps",
    dependsOn: ["custom_timesteps"],
  },
  {
    id: "guidance_scale",
    kind: "float",
    units: "CFG",
    min: 0,
    max: 20,
    default: 1,
    runnerAuto: 0,
    ui: "advanced",
    runnerField: "guidance_scale",
    dependsOn: [],
  },
  {
    id: "shift",
    kind: "float",
    units: "flow-matching shift",
    min: 0,
    max: 10,
    default: 1,
    runnerAuto: 0,
    ui: "advanced",
    runnerField: "shift",
    dependsOn: ["custom_timesteps"],
  },
  {
    id: "lm_temperature",
    kind: "float",
    units: "temperature",
    min: 0.3,
    max: 1.5,
    default: 0.85,
    runnerAuto: 0.85,
    ui: "advanced",
    runnerField: "lm_temperature",
    dependsOn: [],
  },
  {
    id: "lm_cfg_scale",
    kind: "float",
    units: "LM CFG",
    min: 0,
    max: 20,
    default: 2,
    runnerAuto: 2,
    ui: "advanced",
    runnerField: "lm_cfg_scale",
    dependsOn: [],
  },
  {
    id: "use_cot_caption",
    kind: "boolean",
    units: "",
    default: false,
    runnerAuto: true,
    ui: "direct",
    runnerField: "use_cot_caption",
    dependsOn: [],
  },
];

export const ACE_BASE_PROFILE: AceProfile = {
  family: ACE_BASE_FAMILY,
  turbo: false,
  engineAutoSteps: 50,
  catalogRecommendedSteps: 80,
  engineAutoShift: 1,
  engineAutoGuidance: 1,
  precisions: ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"],
  optionalLmFamilies: ["acestep-5Hz-lm-0.6B", "acestep-5Hz-lm-1.7B", "acestep-5Hz-lm-4B"],
  lmRequiredForText2music: true,
  parameters: BASE_PARAMETERS,
};

export function aceBaseParameter(id: string): AceParameter | undefined {
  return ACE_BASE_PROFILE.parameters.find(parameter => parameter.id === id);
}
