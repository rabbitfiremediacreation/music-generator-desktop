---
title: LoRAs verwenden
description: Den Klang eines Modells mit kleinen Zusatzgewichten anpassen.
sidebar:
  order: 2
---

Eine LoRA ist ein kleines Zusatzpaket, das ein Modell in eine klangliche Richtung lenkt, etwa zu einem Genre. Ab Version 0.4.0 lädst du LoRAs im Modellmanager und stellst ihre Stärke für jeden Song ein.

## Laden und einsetzen

1. Öffne den Modellmanager über **Modelle wählen** im Studio.
2. Wähle einen geprüften Vorschlag oder suche auf Hugging Face.
3. Lies Lizenz und Hinweise und lade die LoRA herunter.
4. Wähle sie im Formular aus und stelle die **Stärke** ein.

Beginne mit einer mittleren Stärke. Klingt der Song verzerrt oder verliert er deine Beschreibung, geh herunter.

:::caution[ACE-Step auf dem Mac]
In Version 0.5.0 kann die Engine auf Macs mit Apple-Chip abstürzen, wenn du eine LoRA mit ACE-Step in `Q4_K_M`, `Q5_K_M` oder `Q6_K` verwendest. Wähle im Modellmanager unter **Quantisierung** stattdessen `Q8_0` oder `BF16`. Eine Korrektur ist für die nächste Version vorgesehen.
:::

## Welche Modelle passen?

- **ACE-Step 1.5**, in Studio und Remix
- **YuE2 3B**, **HeartMuLa 3B** und **Stable Audio 3**
- **ACE Music v1 Flash** ab Version 0.5.0, nur mit eigenen Dateien, siehe unten
- **MusicGen Small**, nur in den Dev- und Nightly-Versionen für Apple Silicon

Eine LoRA passt nur zu dem Modell, für das sie trainiert wurde. Die App prüft das, bevor sie den Auftrag einreiht.

## Eigene LoRAs für ACE Music v1 Flash

Das geht ab Version 0.5.0. Für Flash bietet die App keine LoRAs an und lädt auch keine herunter. Du fügst eine eigene hinzu:

1. Öffne im Studio mit einem Flash-Modell **Erweitert** und klicke neben **LoRA** auf **Verwalten**.
2. Nimm **Datei wählen** für eine `.safetensors`-Datei oder **Ordner wählen** für einen PEFT-Ordner. Zu einer `adapter_model.safetensors` gehört immer die `adapter_config.json` daneben. Auf dem Mac wählst du dafür den Ordner.
3. Schließe das Fenster, wähle die LoRA im Formular aus und stelle die Stärke ein, höchstens 2.

Dieselbe Liste steht im Modellmanager, wenn du eine Flash-Variante wählst und **LoRA** aufklappst.

Es passen nur normale LoRAs für das Sprachmodell von Flash. Ein neues Ende, eine Verlängerung oder eine andere Qualität braucht dieselbe LoRA und Stärke wie der Song selbst.

Verwende nur LoRAs, an denen du die Rechte hast. Die Lizenz von Flash verbietet es, echte Künstler ohne deren Zustimmung nachzuahmen.
