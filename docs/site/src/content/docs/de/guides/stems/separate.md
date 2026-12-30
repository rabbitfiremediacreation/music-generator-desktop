---
title: Song in Spuren trennen
description: Gesang, Schlagzeug, Bass und weitere Instrumente aus einer Aufnahme herauslösen.
sidebar:
  order: 1
---

Music Generator zerlegt eine Aufnahme in einzelne Spuren, zum Beispiel Gesang, Schlagzeug, Bass und Begleitung. Das klappt mit Songs aus der Bibliothek und mit eigenen Dateien auf Apple Silicon, Windows und Linux.

## Einmal einrichten

Ab Version 0.6.0 kannst du **HTDemucs** und **HTDemucs 6s** mit den Standardeinstellungen ohne Python und PyTorch verwenden.

1. Öffne **Einstellungen → Modelle → Engines** und installiere **audio.cpp**, falls das Paket fehlt.
2. Öffne **Trennmodelle → Modell hinzufügen** und installiere **HTDemucs** für Gesang, Schlagzeug, Bass und übrige Begleitung. **HTDemucs 6s** trennt zusätzlich Gitarre und Klavier. Das Klavier ist experimentell.

Unter **Windows und Linux (x64)** rechnet audio.cpp auf der CPU. Das dauert länger als mit PyTorch. Wenn du PyTorch bereits installiert hast, bleibt es voreingestellt, auch mit CUDA. Auf **Apple Silicon** nutzt audio.cpp Metal. Dort kannst du bei zwei installierten Engines die Voreinstellung unter **Trennmodelle** ändern.

Für eigene Einstellungen und [MVSep Mega 53 mit bis zu 53 Spuren](../mega-53/) brauchst du PyTorch. Installiere unter Windows und Linux zuerst [Python 3.12](https://www.python.org/downloads/), dann unter **Engines** die **Demucs-Laufzeit**. Bei einer passenden NVIDIA-Karte kannst du dort CUDA installieren.

Sind beide Engines installiert, kannst du im Trennassistenten für den einzelnen Auftrag wechseln. Scheitert audio.cpp, übernimmt das installierte PyTorch. Den Wechsel und das verwendete Rechenbackend siehst du in der Projektliste.

## Trennen

1. Wähle am Song **••• → In Spuren aufteilen**. Für eigene Dateien klickst du über der Bibliothek auf **Spurprojekte** und dann auf **Neue Trennung**.
2. Prüfe die **Audioquellen**. Importieren kannst du WAV, MP3, FLAC, M4A und OGG bis 60 MiB.
3. Wähle das **Trennziel**.
4. Gib dem **Ergebnisprojekt** einen Namen und klicke auf **Trennung einreihen**.

![Trennassistent mit Modell, Trennziel und den ausgewählten Ausgabespuren.](../../../../../assets/screenshots/manual/de/stem-wizard.webp)

Ist die Trennung fertig, steht im Songmenü **Mixer**. Damit [mischst du die Spuren](../mixer/).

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

## Was du erwarten kannst

Die Spuren sind Schätzungen. Leise Reste anderer Instrumente sind normal. Mit der [Reparatur](../repair/) entfernst du einzelne Störgeräusche.
