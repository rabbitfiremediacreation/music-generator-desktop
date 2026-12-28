---
title: Work in the mixer
description: Mix stems, shape them with EQ and effects and add AI instruments.
sidebar:
  order: 2
---

Open a separated song with **••• → Mixer** or through **Mix** on the left. The waveforms are at the top, and each stem has its channel strip below. The **Master** on the right controls the sum.

![Mixer with waveforms, four channel strips and the master.](../../../../../assets/screenshots/manual/en/mixer.webp)

## The most important controls

- **Fader:** volume of the stem
- **Mute** and **Solo:** silence a stem or hear it alone. You can solo several stems.
- **Balance:** position between left and right
- **High, Mid, Low:** treble, mids and bass
- **Filter:** darker to the left, thinner to the right
- **Stereo:** width from mono to extra wide
- **Thresh, Ratio** and the controls below: compressor that evens out loud and quiet parts
- **De-Ess:** softens harsh S sounds
- **DETUNE:** vocals only, shifts the pitch by up to 100 cents, which is one semitone
- **FX 1 to 4:** reverb, echo and chorus shared by several stems
- **Maximizer** on the master: makes the whole mix [louder](../../library/mastering/#make-the-whole-mix-louder)

Drag controls up or down. Hold <kbd>Shift</kbd> for finer steps and double-click to reset. You can type values in the field below a control.

## A simple workflow

1. Set the volumes with the faders. Start with the vocals or melody.
2. Spread the instruments with **Balance**. Bass and vocals usually stay in the middle.
3. Remove unnecessary bass from guitars and voices with **Low** or **Filter**.
4. Add a little reverb.
5. Compare **Original** and **Mix** at the top. If the clipping light on the master comes on, lower the faders.

**MONO** on the master tells you whether the mix also works on a single speaker.

## Your own VST3 effect for each track (Labs)

From version 0.6.0, every track can have its own VST3 effect, on Macs with Apple silicon and on Windows x64. **This is experimental:** so far it has only been tested with example plug-ins, not with any purchased one and not on a real Windows computer.

1. Under **Settings → Labs**, turn on **VST3 effects in mastering and mixer** and save.
2. Click **VST3** at the top of the track's channel.
3. The first time, click **Search for effects**. Then choose an effect.
4. Click **Open window**. The loudest 20 seconds of the track play in a loop while you adjust the effect.
5. Close the window. The app now renders the whole track. Until it is done, the mixer plays the previous one.

The effect sits before all controls of the channel. You can keep changing the fader, EQ and compressor without the app rendering again. Any tail beyond the end of the track is cut off.

- **Remove:** Choose **No effect** and click **Remove effect**. The track then sounds as it did before.
- **Repair:** A [repair](../repair/) works on the track before the effect. The app then renders the effect again with the same settings.
- **Plug-in missing or Labs turned off:** The track still sounds as rendered, in the export too. You cannot change the effect then, but you can remove it.
- **Another job is running:** You can only render the track once it has finished.

:::caution
Plug-ins are third-party code and run in a process of their own, without a sandbox. Only use plug-ins you trust.
:::

To use an effect on the whole song, choose it [when mastering](../../library/mastering/#your-own-vst3-effect-labs).

## Save your mix

**Save mix** keeps your current state. **Save as new version** adds a second version so you can compare. **Undo** and **Redo** are at the top too.

## Add tracks

- **Add aligned audio** loads your own recording. It starts at the beginning of the project.
- **Generate AI track** lets ACE-Step play an instrument along with the mix. This needs **ACE-Step 1.5 Base** or **XL Base** and [Expert Mode](../../settings/models/#expert-mode). The mix can be ten minutes long at most.
- **Change voice (Labs)** makes vocals sound like your own voice, see [Vocals with your own voice](../voice/).

**Next:** [Export mix and stems](../export/)
