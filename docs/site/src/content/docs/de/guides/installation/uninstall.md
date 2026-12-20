---
title: Deinstallieren
description: Music Generator Desktop von Mac, Windows oder Linux entfernen, mit oder ohne deine Songs und Modelle.
sidebar:
  order: 7
---

Das Entfernen der App löscht deine Songs, Modelle und Einstellungen nicht. Installierst du sie später wieder, ist alles noch da. Willst du auch die Daten loswerden, löschst du sie in einem zweiten Schritt.

## Vorher erledigen

1. **Songs sichern:** [Exportiere](../../library/export/), was du behalten möchtest, oder [sichere den Datenordner](../update/#daten-sichern).
2. **Ordner notieren:** Schau unter **Einstellungen → Bibliothek & Export** nach, wo Songs und Modelle liegen. Eigene Ordner musst du später von Hand löschen.
3. **App beenden:** Warte laufende Aufträge ab oder brich sie ab und schließe die App.

:::caution[Löschen ist endgültig]
Die Schritte unter „Daten löschen“ entfernen auch deine Bibliothek. Ohne Sicherung lässt sie sich nicht wiederherstellen.
:::

## Mac

### App entfernen

Öffne im Finder **Programme** und ziehe **Music Generator** in den Papierkorb.

### Daten löschen

1. Wähle im Finder **Gehe zu → Gehe zum Ordner …** (<kbd>⇧</kbd> <kbd>⌘</kbd> <kbd>G</kbd>).
2. Gib `~/Library/Containers/` ein.
3. Lege den Ordner `de.alphatester.music-generator` in den Papierkorb. Der Finder kann ihn auch als **Music Generator** anzeigen.
4. Lösche deine eigenen Ordner für Songs und Modelle, falls du welche gewählt hast.

In diesem Ordner liegen Bibliothek, Einstellungen, Engines, Protokolle und alle Songs und Modelle ohne eigenen Speicherort. Unter `~/Library/Application Scripts/` kann ein leerer Ordner mit demselben Namen übrig bleiben. Auch ihn kannst du löschen.

## Windows

### App entfernen

- **Mit Installer:** Öffne **Einstellungen → Apps → Installierte Apps** (in Windows 10 **Apps & Features**), suche **Music Generator** und wähle **Deinstallieren**.
- **Portabel:** Lösche den entpackten Ordner.

### Daten löschen

1. Drücke <kbd>Windows</kbd> + <kbd>R</kbd>, gib `%LOCALAPPDATA%` ein und lösche dort den Ordner `de.alphatester.music-generator`. Er enthält Bibliothek, Einstellungen, Engines und Protokolle.
2. Öffne auf demselben Weg `%APPDATA%` und lösche auch dort den Ordner `de.alphatester.music-generator`. Darin steht nur die Fensterposition.
3. Hast du ACE Music v1 Flash mit einer Vorabversion eingerichtet, lösche in `%LOCALAPPDATA%` auch den Ordner `mg-flash`.
4. Lösche deine eigenen Ordner für Songs und Modelle, falls du welche gewählt hast.

Hast du Python 3.12 nur für das Trennen von Spuren installiert, kannst du es ebenfalls unter **Apps** entfernen.

## Linux

### App entfernen

Lösche das AppImage. Hast du es entpackt, lösche auch den Ordner `squashfs-root`. Einen Starter im Anwendungsmenü entfernst du nur, wenn du selbst einen angelegt hast.

### Daten löschen

```sh
rm -r ~/.local/share/de.alphatester.music-generator
rm -r ~/.config/de.alphatester.music-generator
```

Der erste Ordner enthält Bibliothek, Einstellungen, Engines und Protokolle, der zweite nur die Fensterposition. Hast du `XDG_DATA_HOME` oder `XDG_CONFIG_HOME` gesetzt, liegen die Ordner dort. Lösche danach deine eigenen Ordner für Songs und Modelle, falls du welche gewählt hast.

## Auf anderen Geräten aufräumen

- **Handy:** Entferne die App oder die Web-App vom Startbildschirm. Lösche auch das Zertifikat. Auf dem iPhone steht es unter **Einstellungen → Allgemein → VPN und Geräteverwaltung**, unter Android in den Sicherheitseinstellungen.
- **MCP:** Entferne den Eintrag `music-generator` aus der Konfiguration deines KI-Assistenten. Hast du für den Netzwerkzugriff ein Zertifikat importiert, lösche es dort ebenfalls.
- **Hugging Face:** Ein Token, das du nur für Music Generator angelegt hast, widerrufst du in deinem Hugging-Face-Konto.
