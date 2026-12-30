---
title: Song in Spuren trennen
description: Gesang, Schlagzeug, Bass und weitere Instrumente aus einer Aufnahme herauslösen.
sidebar:
  order: 1
---

Music Generator zerlegt eine Aufnahme in einzelne Spuren, zum Beispiel Gesang, Schlagzeug, Bass und Begleitung. Das klappt mit Songs aus der Bibliothek und mit eigenen Dateien auf Apple Silicon, Windows und Linux.

## Einmal einrichten

Ab Version 0.6.0 trennst du mit **HTDemucs** und **HTDemucs 6s** ohne Python und PyTorch:

1. Öffne **Einstellungen → Modelle → Engines** und installiere **audio.cpp**. Hast du es schon, aktualisiere es, falls ein Update angeboten wird.
2. Öffne **Trennmodelle → Modell hinzufügen** und installiere eins der Modelle:
   - **HTDemucs** trennt Gesang, Schlagzeug, Bass und übrige Begleitung.
   - **HTDemucs 6s** trennt zusätzlich Gitarre und Klavier. Das Klavier ist experimentell.

Auf einem Mac mit Apple-Chip rechnet audio.cpp auf der Grafikeinheit. Unter Windows und Linux (x64) nutzt es zum Trennen nur die CPU und braucht länger als PyTorch.

Für [MVSep Mega 53](../mega-53/) mit bis zu 53 Spuren und für eigene Einstellungen [brauchst du PyTorch](#wann-du-pytorch-brauchst).

## Trennen

1. Wähle am Song **••• → In Spuren aufteilen**. Für eigene Dateien klickst du über der Bibliothek auf **Spurprojekte** und dann auf **Neue Trennung**.
2. Prüfe die **Audioquellen**. Importieren kannst du WAV, MP3, FLAC, M4A und OGG bis 60 MiB.
3. Wähle das **Trennziel**.
4. Gib dem **Ergebnisprojekt** einen Namen und klicke auf **Trennung einreihen**.

![Trennassistent mit Modell, Trennziel und den ausgewählten Ausgabespuren.](../../../../../assets/screenshots/manual/de/stem-wizard.webp)

Ist die Trennung fertig, steht im Songmenü **Mixer**. Damit [mischst du die Spuren](../mixer/).

Einige seltene WAV-Varianten wie RF64 oder ADPCM nimmt die App nicht an. Speichere sie vorher als PCM-WAV.

## Welches Trennziel?

| Trennziel | Ergebnis |
| --- | --- |
| **Mehrere Instrumente** | Alle Spuren des Modells, ideal zum Mischen |
| **Gesang und Instrumental** | Zwei Spuren, zum Beispiel für Karaoke |
| **Gesang isolieren** | Nur die Stimme |
| **Instrument und übrige Spuren** | Ein Instrument und der Rest |

Die **Rekonstruktionsdifferenz** enthält, was keiner Spur zugeordnet wurde. Lass sie eingeschaltet, dann ergeben alle Spuren zusammen wieder das Original.

## Erst probehören

Bei langen Songs lohnt sich die **Trennvorschau**. Sie bearbeitet bis zu zwölf Sekunden ab einer Stelle deiner Wahl. Das Ergebnis kann etwas anders klingen als die vollständige Trennung.

## Wann du PyTorch brauchst

Installiere unter **Einstellungen → Modelle → Engines** zusätzlich die **Laufzeit für Quelltrennung**, wenn du

- mit **MVSep Mega 53** trennen willst,
- im Assistenten unter **Erweiterte Einstellungen** eigene Werte setzen willst oder
- unter Windows oder Linux schneller trennen willst.

Unter Windows und Linux installierst du vorher [Python 3.12](https://www.python.org/downloads/) und startest die App neu. Mit einer passenden NVIDIA-Karte kannst du dort auch **CUDA 12.8 installieren** wählen. Auf dem Mac brauchst du kein eigenes Python.

Sind beide Engines installiert, ist PyTorch voreingestellt. Im Assistenten kannst du für jede Trennung mit den Standardeinstellungen eine andere **Trenn-Engine** wählen. Auf dem Mac änderst du auch die Voreinstellung: unter **Einstellungen → Modelle → Trennmodelle** mit **Standard-Engine für die Spurentrennung**.

Scheitert audio.cpp, übernimmt das installierte PyTorch. Die Projektliste zeigt den Wechsel an.

## Ohne Engine weiterarbeiten

Eine Engine brauchst du nur zum Trennen. In fertigen Projekten kannst du auch ohne sie Spuren hinzufügen oder ersetzen, Mischungen speichern und exportieren.

## Was du erwarten kannst

Die Spuren sind Schätzungen. Leise Reste anderer Instrumente sind normal. Mit der [Reparatur](../repair/) entfernst du einzelne Störgeräusche.
