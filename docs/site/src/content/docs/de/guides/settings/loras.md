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

## Welche Modelle passen?

- **ACE-Step 1.5**, in Studio und Remix
- **YuE2 3B**, **HeartMuLa 3B** und **Stable Audio 3**
- **MusicGen Small**, nur in den Dev- und Nightly-Versionen für Apple Silicon

Eine LoRA passt nur zu dem Modell, für das sie trainiert wurde. Die App prüft das, bevor sie den Auftrag einreiht.
