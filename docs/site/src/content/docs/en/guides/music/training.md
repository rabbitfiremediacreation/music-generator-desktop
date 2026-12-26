---
title: Train your own LoRA
description: Train a LoRA for ACE-Step 1.5 from your own recordings on a Mac.
draft: true
sidebar:
  order: 9
  badge: "0.5.1"
---

The app can learn a [LoRA](../../settings/loras/) from your recordings that steers ACE-Step 1.5 towards your sound. All computing happens on your Mac, and your recordings stay there.

**This is a Labs feature and still experimental.** So far it has only been tried with short, mostly instrumental recordings on a Mac with M5 Pro. Vocals and whole songs are untested, and the larger XL SFT model has only been trained on artificial sounds.

## What you need

- a Mac with Apple silicon and enough memory for the model
- space for its weights. The app only downloads what is missing.
- recordings you are allowed to use for this

| Model | Memory | Gets tight | Weights |
| --- | --- | --- | --- |
| **ACE-Step 1.5 SFT** | at least 16 GB | below 24 GB | 5.9 GB |
| **ACE-Step 1.5 XL SFT** | at least 32 GB | below 48 GB | 11.1 GB |

Start with SFT. XL SFT needs a good twice the time and memory per step. If memory is tight, the training can stop early, so close other programs first. The limits are estimates, measured only on a Mac with 64 GB.

Training is not available on Windows and Linux yet.

## Turn it on

1. Open **Settings → Labs** and turn on **LoRA training with your own recordings**.
2. Save. The **Training** area appears on the left.

If you turn it off again, only the area disappears. Datasets and finished LoRAs stay.

## Collect recordings

1. Under **Training**, enter a name and click **Create dataset**.
2. Add recordings with **Choose files…**, **Choose folder…**, **From the library…** or by dragging them in. WAV, MP3, FLAC, M4A and OGG work, up to 250 MB and 30 minutes per file.
3. Choose the **Right of use** for every recording.
4. Describe every clip: style, instruments, mood and vocals. You can shorten long recordings or **Split into sections**. Splitting removes the lyrics.

**Ready for training** means that everything is filled in. The app works with copies and does not change your files or your library.

**Songs made with ACE Music v1 Flash** may not be used here. Under its license they may only train Flash itself, which the app cannot do yet. The app recognizes such songs from the library. With files, you have to take care of this yourself.

### Hold back a few recordings

Set **Used for** to **Listening test** for at least one recording. It is not trained. This lets the app see whether the model learns your style or only memorizes your recordings. From 5 recordings on, it suggests about every fifth one.

## Train

1. Under **Train a model**, choose the **Model** and the length: **Short**, **Normal** or **Long**.
2. If weights are missing, click **Download weights**.
3. Click **Start training**.

The training waits in the same queue as your songs. New songs wait until it is finished or you stop it. **Stop** keeps the current state, and **Continue** picks up from there. After you quit the app, you also have to continue it yourself.

**Progress and checkpoints** shows the curve of your test recordings. While it falls, the model learns the style. Once it rises, it only memorizes. **Recommended** marks the checkpoint that did best. Still, trust your ears.

## Listen and add it to your LoRAs

1. Open the **Listening comparison** and click **Generate comparison**. The app generates the same music without and with your LoRA. The pieces are not added to the library.
2. If you like the result, click **Add result to LoRAs**. You can add a checkpoint the same way.
3. In the song form, select the LoRA with the matching model and set its **strength**. At 1, the learned style has its full effect.

A LoRA for SFT only works with SFT, and one for XL SFT only with XL SFT.

In the model manager, `Q8_0` or `BF16` under **Quantization** work best. With `Q6_K`, `Q5_K_M` and especially `Q4_K_M`, a LoRA has less effect and every song takes longer.

A trigger word is optional. The style also works without it.

If you delete the training, a LoRA you added stays.
