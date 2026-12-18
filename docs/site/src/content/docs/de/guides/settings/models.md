---
title: Engines und Modelle
description: Engines installieren, Musikmodelle auswählen und Speicherplatz freigeben.
sidebar:
  order: 1
---

Eine **Engine** ist das Programm, das rechnet. Ein **Modell** enthält das gelernte Wissen. Du brauchst beides. ACE-Step richtet der Assistent beim ersten Start ein. Für die meisten Songs reicht das.

## Weitere Engine installieren

Öffne **Einstellungen → Modelle → Engines** und klicke auf **Installieren**. Gibt es eine neue Version, steht dort **Aktualisieren**.

![Engine-Verwaltung mit installierten und verfügbaren Engines. Versionen und Größen sind Beispielwerte.](../../../../../assets/screenshots/manual/de/settings-engines.webp)

| Engine | Wofür | Läuft auf |
| --- | --- | --- |
| **ACE-Step** | Songs mit Gesang, Instrumentals, Remixe | macOS, Windows, Linux |
| **YuE2** | Songs mit Gesang | Apple Silicon ab 16 GiB RAM |
| **audio.cpp** (HeartMuLa, Stable Audio 3, MuLaCover) | Gesang, Instrumentals, Soundeffekte, Remixe | Apple Silicon ab 64 GiB RAM |
| **PyTorch** (Mimetic A0, Text2midi) | Kurze Clips ab 16 GiB, MIDI-Dateien ab 8 GiB RAM | Apple Silicon |

## Modell hinzufügen

1. Öffne **Einstellungen → Modelle → Musikerzeugung** und klicke auf **Modell hinzufügen**.
2. Wähle links eine Modellfamilie. Rechts stehen Größe, geschätzter RAM-Bedarf und Lizenz.
3. Klicke auf **Herunterladen und verwenden**.

Lies die Lizenz, wenn du deine Musik veröffentlichen willst. Einige Modelle sind nur für nichtkommerzielle Zwecke frei.

## Modell wechseln

Das geht direkt im Studio über die Auswahl **Modelle**. **Standard** ist schneller, **XL** klingt laut den Entwicklern besser, braucht aber etwa doppelt so lange und mehr Speicher. XL erscheint nur, wenn dein Rechner genug davon hat.

## Expert Mode

Der Expert Mode schaltet alle Varianten frei: Turbo-Modelle, andere Größen des Sprachmodells und kleinere oder genauere Fassungen (Quantisierungen). Schalte ihn unter **Einstellungen → Allgemeines → App-Einstellungen** ein und klicke auf **Expert Mode übernehmen**.

Für Turbo-Modelle gelten andere Iterationen. Klicke im Modellfenster auf **Empfohlene Iterationen übernehmen**.

## Geschützte Modelle laden

Manche Modelle auf Hugging Face verlangen eine Anmeldung. Stimme dort den Bedingungen zu, erstelle ein Lese-Token und füge es unter **Einstellungen → Allgemeines → App-Einstellungen** ein.

## Speicher freigeben

Unter **Musikerzeugung** siehst du, wie viel Platz jedes Modell belegt, und kannst es löschen. Das aktive Modell lässt sich erst löschen, wenn du zu einem anderen gewechselt bist. Deine Songs bleiben erhalten.

Ausführliche technische Angaben stehen in der [Modellübersicht auf GitHub](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.3.0/README.md#engines-und-voraussetzungen-in-030).
