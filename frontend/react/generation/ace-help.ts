/**
 * Explain the ACE-Step synthesis sliders. The statements follow the pinned acestep.cpp sources:
 * `pipeline-synth-ops.cpp` (schedule, latent post-processing), `dit-sampler.h` (DCW) and `solver-stork.h`.
 */
export function aceHelp(de: boolean, shiftDefault: number) {
  return de ? {
    shift: "Verteilt die Berechnungsschritte über das Entrauschen. Höher: mehr Schritte am stark verrauschten Anfang, " +
      `weniger am Ende. 1 verteilt sie gleichmäßig. Standard für dieses Modell: ${shiftDefault}. 0 überlässt der Engine die Wahl.`,
    stork_substeps: "In wie viele Teilschritte der Solver stork4 jeden Schritt zerlegt. Höher rechnet feiner, niedriger gröber. " +
      "Zusätzliche Modellberechnungen entstehen nicht. Der Standard 10 ist der Vorgabewert der Engine.",
    dcw_scaler: "Korrigiert zwischen den Schritten eine systematische Abweichung beim Entrauschen. Höher korrigiert stärker, " +
      "0 schaltet ab und ist der Standard. Zum Ausprobieren empfiehlt die Engine 0,1. Der DCW-Modus wählt den Anteil: " +
      "low grobe Verläufe, high feine Details, double beides getrennt, pix alles zusammen. Mit dem Solver sde ohne Wirkung.",
    dcw_high_scaler: "Stärke der DCW-Korrektur für feine Details im Modus double. Sie wirkt vor allem gegen Ende des Entrauschens. " +
      "Der Regler DCW gilt dann nur für grobe Verläufe. Höher korrigiert stärker, der Standard 0 lässt feine Details unverändert.",
    latent_shift: "Addiert einen festen Wert auf die fertige interne Darstellung (Latents), bevor daraus Audio wird. " +
      "Positiv verschiebt nach oben, negativ nach unten. Er regelt nicht direkt Lautstärke oder Tonhöhe. " +
      "Der Standard 0 lässt das Ergebnis des Modells unverändert.",
    latent_rescale: "Multipliziert die fertige interne Darstellung (Latents), bevor daraus Audio wird. Über 1 verstärkt ihre Werte, " +
      "zwischen 0 und 1 schwächt sie ab. Er regelt nicht direkt die Lautstärke. " +
      "Der Standard 1 lässt das Ergebnis des Modells unverändert.",
  } : {
    shift: "Distributes the steps across denoising. Higher: more steps at the noisy start, fewer at the end. " +
      `1 spreads them evenly. Default for this model: ${shiftDefault}. 0 leaves the choice to the engine.`,
    stork_substeps: "How many substeps the stork4 solver splits each step into. Higher calculates in finer steps, lower in coarser ones. " +
      "It adds no model evaluations. The default of 10 is the engine’s own.",
    dcw_scaler: "Corrects a systematic deviation in denoising between the steps. Higher corrects more, " +
      "0 turns it off and is the default. To try it, the engine recommends 0.1. DCW mode selects the part: " +
      "low for coarse shapes, high for fine detail, double for both separately, pix for everything at once. No effect with the sde solver.",
    dcw_high_scaler: "Strength of the DCW correction for fine detail in double mode. It acts mostly towards the end of denoising. " +
      "The DCW slider then covers coarse shapes only. Higher corrects more, the default of 0 leaves fine detail unchanged.",
    latent_shift: "Adds a fixed value to the finished internal representation (latents) before it becomes audio. " +
      "Positive moves it up, negative moves it down. It does not directly control volume or pitch. " +
      "The default of 0 leaves the model’s result unchanged.",
    latent_rescale: "Multiplies the finished internal representation (latents) before it becomes audio. Above 1 amplifies its values, " +
      "between 0 and 1 weakens them. It does not directly control volume. " +
      "The default of 1 leaves the model’s result unchanged.",
  };
}
