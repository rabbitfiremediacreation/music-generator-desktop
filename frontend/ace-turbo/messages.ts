const en = {
  settings: "TURBO settings",
  reset: "Reset TURBO settings",
  guidance: "Guidance (CFG)",
  shift: "Time shift",
  lm_cfg: "Language-model CFG",
  lm_top_p: "Language-model top-p",
  lm_top_k: "Language-model top-k",
  lm_negative: "Negative prompt",
  solver: "Sampler",
  stork_substeps: "Stork substeps",
  dcw_scaler: "Wavelet correction",
  dcw_high_scaler: "High-band correction",
  dcw_mode: "Correction band",
  custom_timesteps: "Custom timesteps",
  use_cot: "Let the language model plan the caption",
  auto: "Model default",
  guidanceHelp: "Distilled TURBO already includes guidance. Values above 1 usually oversaturate.",
  shiftHelp: "Sampler shift for the flow schedule. Standard TURBO uses 3. Separate Shift GGUF families are different models.",
  cotHelp: "When off, the typed caption is sent unchanged. When on, the language model rewrites it before synthesis.",
  ace_turbo_invalid_options: "Check the TURBO values. Guidance is 0–20 and shift is 0–10. Empty means the engine auto.",
  ace_turbo_invalid_negative_prompt: "The negative prompt must fit in 8 KiB of UTF-8 text and cannot contain NUL characters.",
  ace_turbo_lm_mode_requires_generate: "The song editor needs full language-model generation so it can produce audio codes.",
  ace_turbo_invalid_solver: "Choose euler, sde, dpm3m or stork4.",
  ace_turbo_stork_requires_stork4: "Stork substeps are only used with the stork4 sampler.",
  ace_turbo_invalid_dcw_mode: "Choose a wavelet correction band of low, high, double or pix.",
  ace_turbo_high_scaler_requires_double: "The high-band scaler is only used in double mode.",
  ace_turbo_invalid_custom_timesteps: "Enter at least two comma-separated timestep values.",
  ace_turbo_lm_controls_require_language_model: "Language-model controls need a selected ACE-Step language model and are not used for remix.",
  ace_turbo_invalid_steps: "TURBO supports 1 to 200 diffusion steps.",
};

const de: typeof en = {
  settings: "TURBO-Einstellungen",
  reset: "TURBO-Einstellungen zurücksetzen",
  guidance: "Führung (CFG)",
  shift: "Zeitverschiebung",
  lm_cfg: "Sprachmodell-CFG",
  lm_top_p: "Sprachmodell Top-p",
  lm_top_k: "Sprachmodell Top-k",
  lm_negative: "Negativprompt",
  solver: "Sampler",
  stork_substeps: "Stork-Unterschritte",
  dcw_scaler: "Wavelet-Korrektur",
  dcw_high_scaler: "Hochband-Korrektur",
  dcw_mode: "Korrekturband",
  custom_timesteps: "Eigene Zeitschritte",
  use_cot: "Caption vom Sprachmodell planen lassen",
  auto: "Modellstandard",
  guidanceHelp: "Destilliertes TURBO enthält die Führung bereits. Werte über 1 übersättigen meist.",
  shiftHelp: "Sampler-Shift für den Flow-Zeitplan. Standard-TURBO nutzt 3. Die Shift-GGUF-Familien sind eigene Modelle.",
  cotHelp: "Aus: die eingegebene Caption geht unverändert weiter. Ein: das Sprachmodell schreibt sie vor der Synthese um.",
  ace_turbo_invalid_options: "Prüfe die TURBO-Werte. Führung ist 0–20, Shift 0–10. Leer bedeutet Engine-Auto.",
  ace_turbo_invalid_negative_prompt: "Der Negativprompt darf höchstens 8 KiB UTF-8 umfassen und keine NUL-Zeichen enthalten.",
  ace_turbo_lm_mode_requires_generate: "Der Songeditor braucht die volle Sprachmodell-Erzeugung, damit Audiocodes entstehen.",
  ace_turbo_invalid_solver: "Wähle euler, sde, dpm3m oder stork4.",
  ace_turbo_stork_requires_stork4: "Stork-Unterschritte gelten nur für den stork4-Sampler.",
  ace_turbo_invalid_dcw_mode: "Wähle als Wavelet-Korrekturband low, high, double oder pix.",
  ace_turbo_high_scaler_requires_double: "Der Hochband-Scaler gilt nur im Modus double.",
  ace_turbo_invalid_custom_timesteps: "Gib mindestens zwei durch Komma getrennte Zeitschritte ein.",
  ace_turbo_lm_controls_require_language_model: "Sprachmodell-Steuerungen brauchen ein gewähltes ACE-Step-Sprachmodell und gelten nicht für Remix.",
  ace_turbo_invalid_steps: "TURBO unterstützt 1 bis 200 Diffusionsschritte.",
};

export function aceTurboText(language: string): typeof en {
  return language.startsWith("de") ? de : en;
}

export function aceTurboErrorText(code: string, language: string): string {
  const t = aceTurboText(language);
  return code in t ? t[code as keyof typeof en] : code;
}
