---
title: Song in Spuren trennen
description: Gesang, Schlagzeug, Bass und weitere Instrumente aus einer Aufnahme herauslösen.
sidebar:
  order: 1
---

Music Generator zerlegt eine Aufnahme in einzelne Spuren, zum Beispiel Gesang, Schlagzeug, Bass und Begleitung. Das klappt mit Songs aus der Bibliothek und mit eigenen Dateien auf Apple Silicon, Windows und Linux. Intel-Macs werden nicht unterstützt.

## Einmal einrichten

1. Nur unter Windows und Linux: Installiere [Python 3.12](https://www.python.org/downloads/).
2. Öffne **Einstellungen → Modelle → Engines** und installiere die **Demucs-Laufzeit**.
3. Öffne **Trennmodelle → Modell hinzufügen** und installiere eins der Modelle:
   - **HTDemucs** trennt Gesang, Schlagzeug, Bass und übrige Begleitung.
   - **HTDemucs 6s** trennt zusätzlich Gitarre und Klavier. Das Klavier ist experimentell.
   - **MVSep Mega 53** trennt [bis zu 53 Spuren](../mega-53/).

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
