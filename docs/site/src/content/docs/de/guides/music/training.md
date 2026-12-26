---
title: Eigene LoRA trainieren
description: Aus eigenen Aufnahmen auf dem Mac eine LoRA für ACE-Step 1.5 trainieren.
draft: true
sidebar:
  order: 9
  badge: "0.5.1"
---

Aus deinen Aufnahmen kann die App eine [LoRA](../../settings/loras/) lernen, die ACE-Step 1.5 in deine klangliche Richtung lenkt. Gerechnet wird nur auf deinem Mac, und deine Aufnahmen bleiben dort.

**Das ist eine Labs-Funktion und noch experimentell.** Erprobt ist sie bisher nur mit kurzen, meist instrumentalen Aufnahmen auf einem Mac mit M5 Pro. Gesang und ganze Songs sind ungetestet, das größere Modell XL SFT kennt bisher nur künstliche Klänge.

## Das brauchst du

- einen Mac mit Apple-Chip und genug Arbeitsspeicher für das Modell
- Platz für dessen Gewichte. Die App lädt nur, was noch fehlt.
- Aufnahmen, die du dafür verwenden darfst

| Modell | Arbeitsspeicher | Wird knapp | Gewichte |
| --- | --- | --- | --- |
| **ACE-Step 1.5 SFT** | mindestens 16 GB | unter 24 GB | 5,9 GB |
| **ACE-Step 1.5 XL SFT** | mindestens 32 GB | unter 48 GB | 11,1 GB |

Beginne mit SFT. XL SFT braucht je Schritt gut doppelt so viel Zeit und Speicher. Ist der Speicher knapp, kann das Training abbrechen. Schließe dann vorher andere Programme. Die Grenzen sind geschätzt, gemessen wurde nur auf einem Mac mit 64 GB.

Unter Windows und Linux gibt es das Training noch nicht.

## Einschalten

1. Öffne **Einstellungen → Labs** und schalte **LoRA-Training mit eigenen Aufnahmen** ein.
2. Speichere. Links erscheint der Bereich **Training**.

Schaltest du es wieder aus, verschwindet nur der Bereich. Datensätze und fertige LoRAs bleiben.

## Aufnahmen sammeln

1. Gib unter **Training** einen Namen ein und klicke auf **Datensatz anlegen**.
2. Füge Aufnahmen hinzu: mit **Dateien wählen …**, **Ordner wählen …**, **Aus der Bibliothek …** oder per Drag-and-drop. Es gehen WAV, MP3, FLAC, M4A und OGG, je Datei bis 250 MB und 30 Minuten.
3. Wähle für jede Aufnahme das **Nutzungsrecht**.
4. Beschreibe jeden Ausschnitt: Stil, Instrumente, Stimmung und Gesang. Lange Aufnahmen kannst du kürzen oder **In Abschnitte teilen**. Ein Songtext geht beim Teilen verloren.

Steht dort **Bereit zum Training**, ist alles ausgefüllt. Deine Dateien und deine Bibliothek ändert die App nicht, sie arbeitet mit Kopien.

**Songs von ACE Music v1 Flash** darfst du hier nicht verwenden. Laut deren Lizenz dürfen sie nur Flash selbst trainieren, und das kann die App noch nicht. Bei Songs aus der Bibliothek erkennt sie das. Bei Dateien musst du selbst darauf achten.

### Ein paar Aufnahmen zurückhalten

Stelle mindestens eine Aufnahme unter **Verwendung** auf **Hörtest**. Sie wird nicht trainiert. Dadurch sieht die App, ob das Modell deinen Stil lernt oder nur noch deine Aufnahmen auswendig. Ab 5 Aufnahmen schlägt sie etwa jede fünfte dafür vor.

## Trainieren

1. Wähle unter **Modell trainieren** das **Modell** und die Länge: **Kurz**, **Normal** oder **Lang**.
2. Fehlen Gewichte, klicke auf **Gewichte laden**.
3. Klicke auf **Training starten**.

Das Training steht in derselben Warteschlange wie deine Songs. Neue Songs warten, bis es fertig ist oder du es anhältst. Mit **Anhalten** bleibt der Stand erhalten, mit **Fortsetzen** geht es dort weiter. Auch nach dem Beenden der App musst du es selbst fortsetzen.

Unter **Verlauf und Zwischenstände** siehst du die Kurve deiner Testaufnahmen. Fällt sie, lernt das Modell den Stil. Steigt sie, lernt es nur noch auswendig. **Empfohlen** markiert den Zwischenstand, der dabei am besten abschnitt. Verlass dich trotzdem auf dein Ohr.

## Anhören und übernehmen

1. Öffne den **Hörvergleich** und klicke auf **Vergleich erzeugen**. Die App erzeugt dieselbe Musik ohne und mit deiner LoRA. Die Stücke kommen nicht in die Bibliothek.
2. Gefällt dir das Ergebnis, klicke auf **Ergebnis übernehmen**. Einen Zwischenstand übernimmst du genauso.
3. Wähle die LoRA danach im Songformular mit dem passenden Modell aus und stelle die **Stärke** ein. Bei 1 wirkt der volle gelernte Stil.

Eine LoRA für SFT passt nur zu SFT, eine für XL SFT nur zu XL SFT.

Nimm im Modellmanager unter **Quantisierung** am besten `Q8_0` oder `BF16`. Mit `Q6_K`, `Q5_K_M` und vor allem `Q4_K_M` wirkt eine LoRA schwächer, und jeder Song dauert länger.

Ein Triggerwort ist optional. Der Stil wirkt auch ohne dieses Wort.

Löschst du das Training, bleibt eine übernommene LoRA erhalten.
