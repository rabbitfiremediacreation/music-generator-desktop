---
title: Gesang mit eigener Stimme
description: Eine Gesangsspur im Mixer mit deiner eigenen Stimme neu klingen lassen.
draft: true
sidebar:
  order: 6
  badge: "0.5.1"
---

Im Mixer lässt du eine getrennte Gesangsspur mit deiner Stimme neu klingen. Melodie und Text kommen aus der vorhandenen Spur. Das geht auf Macs mit Apple-Chip und unter Windows x64.

Die Funktion ist experimentell und standardmäßig aus. Erprobt ist sie nur mit kurzen Stücken auf einem Mac, unter Windows noch nicht.

:::caution[Nur mit Erlaubnis]
Verwende nur deine eigene Stimme oder eine, für die du die Erlaubnis der Person hast. Das bestätigst du bei jedem Import.
:::

## Was du brauchst

- Einen [in Spuren getrennten Song](../separate/), höchstens zehn Minuten lang
- Die aktuelle Engine **audio.cpp**. Fehlt sie, führt dich der Dialog zu den Einstellungen.
- Eine Stimme und das passende Modell. Die App bringt keine Stimmen mit.

| Stimme | Datei | Download beim ersten Mal |
| --- | --- | --- |
| Aufnahme | Audiodatei, in der nur du singst oder sprichst, mindestens 8 Sekunden | SoulX-Singer, 1,59 GB |
| Trainierte RVC-Stimme (v1 oder v2) | `.pth`, dazu falls vorhanden die `.index` | zwei Basismodelle, 353 MiB |

Von einer Aufnahme nutzt die App höchstens 15 Sekunden. Je weniger Hall und Rauschen darin sind, desto ähnlicher wird das Ergebnis. Deine Stimme bleibt auf deinem Computer.

Beim Modell für Aufnahmen gibt der Anbieter nicht an, woher der Gesang für das Training stammt und ob er ihn dafür nutzen durfte. Die App sagt dir das vor dem Download.

## Stimme ändern

1. Schalte unter **Einstellungen → Labs** den Schalter **Gesang mit eigener Stimme** ein und klicke auf **Speichern**.
2. Öffne den Song im [Mixer](../mixer/) und wähle **Stimme ändern (Labs)**.
3. Importiere unter **Eigene Stimme importieren** deine Datei und lade das angebotene Modell.
4. Wähle **Stimme**, **Gesangsspur** und bei Bedarf die **Tonhöhe in Halbtönen**.
5. Klicke auf **Neue Spur erzeugen**.

Das Ergebnis ist eine neue Spur. Das Original bleibt unverändert und wird im Mix stummgeschaltet. Zum Vergleichen wandelst du dieselbe Spur mit weiteren Stimmen um.

## Wenn es nicht gut klingt

- **Störgeräusche:** Reste anderer Instrumente in der Gesangsspur werden zu hörbaren Fehlern.
- **Undeutliche Wörter:** Das kommt vor, auch bei einer sauberen Aufnahme.
- **Falsche Lage:** Liegt deine Stimme deutlich höher oder tiefer als das Original, ändere die Tonhöhe.
