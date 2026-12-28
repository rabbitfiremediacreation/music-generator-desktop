---
title: Engines und Modelle
description: Engines installieren, Musikmodelle auswählen und Speicherplatz freigeben.
sidebar:
  order: 1
---

Eine **Engine** ist das Programm, das rechnet. Ein **Modell** enthält das gelernte Wissen. Du brauchst beides. ACE-Step richtet der Assistent beim ersten Start ein. Für die meisten Songs reicht das.

## Was du wirklich brauchst

Nötig ist genau ein Musikmodell. Alles andere ist optional, zum Beispiel Modelle für Songtitel, Bilder, Cover und Stems. Ab Version 0.5.1 steht das auch in der App: Unter **Einstellungen → Modelle** nennt jede Modellseite, wofür ihre Modelle da sind und ob du eins davon brauchst.

## Weitere Engine installieren

Öffne **Einstellungen → Modelle → Engines** und klicke auf **Installieren**. Gibt es eine neue Version, steht dort **Aktualisieren**. Ist die Engine eines Modells veraltet, weist auch die Modellauswahl darauf hin: „Für die Engine dieses Modells gibt es ein Update.“ **Engines** führt direkt zur Aktualisierung. Erzeugen geht bis dahin trotzdem.

![Engine-Verwaltung mit installierten und verfügbaren Engines. Versionen und Größen sind Beispielwerte.](../../../../../assets/screenshots/manual/de/settings-engines.webp)

| Engine | Wofür | Läuft auf |
| --- | --- | --- |
| **ACE-Step** | Songs mit Gesang, Instrumentals, Remixe | macOS, Windows, Linux |
| [**ACE Music v1 Flash**](../flash/) | Songs mit Gesang, Instrumentals, Umbau über die Partitur | Apple Silicon ab 16 GiB RAM, Linux mit NVIDIA ab 7,5 GiB Grafikspeicher. Vorerst nicht unter Windows |
| **YuE2** | Songs mit Gesang | Apple Silicon ab 16 GiB RAM, Windows und Linux ab 8 GB Grafikspeicher |
| **audio.cpp** (HeartMuLa, Stable Audio 3, MuLaCover) | Gesang, Instrumentals, Soundeffekte, Remixe, ab Version 0.6.0 auch [Spuren trennen](../../stems/separate/) | Apple Silicon ab 16 GiB RAM, Windows und Linux ab 6 GB Grafikspeicher. Zum Trennen genügt dort die CPU |
| **Mimetic A0** | Kurze Clips | Apple Silicon ab 16 GiB RAM |
| **Text2midi** | MIDI-Dateien | Apple Silicon, Windows und Linux ab 8 GB RAM |

Größere Modelle brauchen mehr Speicher, HeartMuLa zum Beispiel mindestens 24 GiB RAM auf dem Mac oder 12 GB Grafikspeicher. Unter Windows und Linux sind außer ACE-Step alle diese Modelle noch nicht auf echten Grafikkarten getestet. Reicht der Grafikspeicher für ein Modell nicht, nennt die Modellauswahl, wie viel es braucht und wie viel dein Rechner hat.

## Modell hinzufügen

1. Öffne **Einstellungen → Modelle → Musikerzeugung** und klicke auf **Modell hinzufügen**.
2. Wähle links eine Modellfamilie. Rechts stehen Größe, geschätzter RAM-Bedarf und Lizenz.
3. Klicke auf **Herunterladen und verwenden**.

Ab Version 0.5.1 zeigt die Liste auch Modelle, deren Engine noch fehlt. Ein Klick auf **Herunterladen und verwenden** installiert dann erst die Engine und lädt danach das Modell. Du musst sie also nicht vorher selbst installieren. Bei Modellen, deren Dateien du selbst besorgst, installiert der Knopf nur die Engine.

**ONE** steht für Open Native Engines, unsere eigenen Engines ohne Python. Gibt es für ein Modell mehrere Engines, empfiehlt die App ab Version 0.5.1 diese. Bisher betrifft das ACE Music v1 Flash [auf dem Mac](../flash/#zwei-engines-für-den-mac).

Ab Version 0.5.1 ist die Liste geteilt: Unter **Musikmodelle** stehen Modelle für Songs und Instrumentalmusik. **Spezialmodelle** sind Extras, zum Beispiel für Soundeffekte oder MIDI-Noten. Empfiehlt die App ein Modell, nennt sie auch den Grund, zum Beispiel: „Passt zu deinem Arbeitsspeicher (16 GiB).“

Lies die Lizenz, wenn du deine Musik veröffentlichen willst. Einige Modelle sind nur für nichtkommerzielle Zwecke frei.

## Modell wechseln

Das geht direkt im Studio über die Auswahl **Modelle**. **Standard** ist schneller, **XL** klingt laut den Entwicklern besser, braucht aber etwa doppelt so lange und mehr Speicher. XL erscheint nur, wenn dein Rechner genug davon hat.

Mit **Stable Audio 3 Small SFX** erzeugst du Soundeffekte von 1 bis 60 Sekunden. Schalte sie vorher unter **Einstellungen → Labs** ein.

## Expert Mode

Der Expert Mode schaltet alle Varianten frei: Turbo-Modelle, andere Größen des Sprachmodells und kleinere oder genauere Fassungen (Quantisierungen). Schalte ihn unter **Einstellungen → Allgemeines → App-Einstellungen** ein und klicke auf **Expert Mode übernehmen**.

Auch einige andere Modelle brauchen den Expert Mode, zum Beispiel **MuLaCover** und MusicGen. Ab Version 0.5.2 weist die Liste der installierten Modelle darauf hin. Bisher fehlte dort nur die Schaltfläche **Auswahl verwenden**.

Für Turbo-Modelle gelten andere Iterationen. Klicke im Modellfenster auf **Empfohlene Iterationen übernehmen**.

## Geschützte Modelle laden

Manche Modelle auf Hugging Face verlangen eine Anmeldung. Stimme dort den Bedingungen zu, erstelle ein Lese-Token und füge es unter **Einstellungen → Allgemeines → App-Einstellungen** ein.

## Kopierte Modelle prüfen

Ab Version 0.5.0: Hast du Modelle selbst an einen anderen Ort kopiert, fehlen sie zunächst in der Auswahl **Modelle**. Ein Hinweis im Studio führt dich zur Liste der installierten Modelle. Klicke dort beim Modell auf **Prüfen**. Die App liest nur die vorhandenen Dateien und lädt nichts herunter. Bei großen Modellen kann das einige Minuten dauern.

Ist eine Datei beschädigt oder fehlt sie, nennt die App ihren Namen. Gelöscht wird nichts.

## Speicher freigeben

Unter **Musikerzeugung** siehst du, wie viel Platz jedes Modell belegt, und kannst es löschen. Das aktive Modell lässt sich erst löschen, wenn du zu einem anderen gewechselt bist. Deine Songs bleiben erhalten.

Ausführliche technische Angaben stehen in der [Modellübersicht auf GitHub](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/README.md#engines-und-voraussetzungen-in-052).
