---
title: KI-Assistenten per MCP
description: Einen MCP-Client mit Music Generator Desktop verbinden und das Studio im Gespräch steuern.
sidebar:
  order: 5
---

Über MCP steuert ein KI-Assistent dein laufendes Studio. Du sagst zum Beispiel: *Erzeuge drei ruhige Klavierstücke mit je 60 Sekunden und exportiere sie als MP3.* Alles, was der Assistent tut, siehst du auch in der App.

## Einrichten

1. Öffne **Einstellungen → MCP & Integrationen** und schalte **MCP aktivieren** ein.
2. Lass **Erreichbarkeit** auf **Nur dieser Rechner**, wenn der Assistent auf demselben Computer läuft.
3. Klicke auf **MCP anwenden**. Der Dienst steht jetzt auf **Aktiv**.
4. Klicke auf **Client-Konfiguration kopieren** und füge sie in die MCP-Einstellungen deines Assistenten ein.

![MCP-Dienst mit lokaler Erreichbarkeit, Port und Serveradresse.](../../../../../assets/screenshots/manual/de/settings-mcp.webp)

Die App muss geöffnet bleiben. Behalte den festen Port bei, dann musst du die Konfiguration nur einmal eintragen.

:::caution
Die kopierte Konfiguration enthält deinen Zugangsschlüssel. Teile sie nicht und lade sie nicht in ein öffentliches Repository hoch.
:::

## Was der Assistent kann

- Songs, Varianten und Remixe erzeugen und die Warteschlange verfolgen, auch mit [ACE Music v1 Flash](../../music/flash/#vom-handy-oder-per-mcp-starten)
- Flash-Songs in höherer Qualität neu rechnen
- Songs [mastern](../../library/mastering/#per-mcp-mastern) und zwischen Original und Master wechseln, auch mit Vorschlägen je Spur und eigenen Kurven
- die Bibliothek durchsuchen, Songs umbenennen und in Ordner sortieren
- Audiodateien analysieren
- Spuren trennen, mischen und reparieren
- Songs und Spuren exportieren
- Modelle auswählen und Einstellungen ändern

Bevor er einen fertigen Song löscht oder einen Master entfernt, ist eine Bestätigung nötig.

Arbeitest du mit einem Coding-Agent, kann er mit den **Debug-Funktionen für MCP** unter **Labs** auch Protokolle lesen und einen Fehlerbericht entwerfen, siehe [Problem melden](../../help/report-problem/).

## Von einem anderen Rechner aus

Mit **Lokales Netzwerk** erreichst du das Studio auch von anderen Computern. Die Verbindung ist verschlüsselt, deshalb muss der Client dem Zertifikat der App vertrauen. Wie das geht, steht zusammen mit allen Werkzeugen in der [technischen MCP-Anleitung](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.1/docs/mcp.md).
