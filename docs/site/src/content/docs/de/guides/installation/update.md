---
title: Aktualisieren und sichern
description: Music Generator Desktop aktualisieren und Songs, Modelle und Einstellungen sichern.
sidebar:
  order: 6
---

Songs, Modelle und Einstellungen liegen außerhalb der App. Sie bleiben bei einem Update erhalten.

## Daten sichern

1. Schließe Music Generator.
2. Kopiere den Datenordner an einen sicheren Ort.
3. Kopiere auch deinen Song-Ordner, wenn du ihn selbst gewählt hast. Ab Version 0.5.1 gilt das auch für den Ordner für Spuren und Flash-Zwischenergebnisse.

| System | Datenordner |
| --- | --- |
| macOS | `~/Library/Containers/de.alphatester.music-generator/Data/Library/Application Support/de.alphatester.music-generator/` |
| Windows | `%LOCALAPPDATA%\de.alphatester.music-generator\` |
| Linux | `~/.local/share/de.alphatester.music-generator/` |

Im Datenordner liegt `music.db` mit deiner Bibliothek und den Einstellungen. Wo Songs und Modelle gespeichert sind, steht unter **Einstellungen → Bibliothek & Export**. Modelle musst du nicht sichern, du kannst sie neu laden.

Im Datenordner liegen auch Zugangsschlüssel, zum Beispiel für MCP. Gib eine Sicherung deshalb nicht weiter.

## App aktualisieren

:::caution[Update von 0.5.2 oder älter]
Beim ersten Start stellt 0.6.0 deine Bibliothek um und legt vorher eine Sicherung im Ordner `backups` an. 0.5.2 und ältere Versionen öffnen die umgestellte Bibliothek danach nicht mehr. Das gilt auch für 0.4.1 auf einem Intel-Mac, der dieselbe Bibliothek nutzt.
:::

Klicke auf **Einstellungen → Über die App → Nach Updates suchen**. Danach hängt es von deinem System ab:

- **macOS:** Die stabile Version lädt Updates im Hintergrund und installiert sie beim Beenden. Dafür muss die App im Ordner **Programme** liegen.
- **Windows mit Installer:** Lade das neue MSI herunter und öffne es. Es ersetzt die alte Version.
- **Windows portabel:** Entpacke das neue ZIP in einen neuen Ordner und lösche den alten.
- **Linux:** Lade das neue AppImage herunter, mache es ausführbar und lösche das alte.

## Vorschauversionen

Unter **Update-Stream** wählst du, welchen Versionen du folgst:

- **Stable:** veröffentlichte, stabile Versionen
- **Daily:** ein automatischer Build pro Tag
- **Develop:** Builds nach Änderungen am Quellcode

Vorschauversionen können Fehler enthalten. Sichere vorher deine Daten: Eine ältere App kann eine neuere Bibliothek unter Umständen nicht mehr öffnen.

## Speicherorte ändern

Alles findest du unter **Einstellungen → Bibliothek & Export**:

- **Song-Speicherort ändern** verschiebt deine Songs in einen neuen Ordner.
- **Modelle verschieben …** nimmt die geladenen Modelle mit.
- **Spuren und Flash-Zwischenergebnisse → Verschieben …** nimmt ab Version 0.5.1 getrennte Spuren und das mit, was Flash zum Fortsetzen von Songs aufhebt. Neue Dateien landen danach auch dort. **Zurück in den Datenordner** macht das rückgängig.

Liegt ein Ordner auf einem externen Laufwerk, schließ es an, bevor du die App startest. `music.db` und die Engines bleiben immer im Datenordner.

![Einstellungen für Song-Ordner, Modellordner und das Standardformat für Downloads.](../../../../../assets/screenshots/manual/de/settings-library.webp)
