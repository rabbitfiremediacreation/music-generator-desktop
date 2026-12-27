---
title: Problem melden
description: Einen Fehler mit einer fertigen Vorlage auf GitHub melden, von Hand oder mit einem Coding-Agent.
sidebar:
  order: 3
---

Unter **Einstellungen → Problem melden** stellt die App alles zusammen, was für eine gute Fehlermeldung nötig ist. Sie sendet nichts. Was du veröffentlichst, entscheidest du.

Schau vorher unter [Probleme lösen](../troubleshooting/) nach, ob es schon eine Lösung gibt.

## Vorlage erstellen

1. Klicke auf **Vorhandene Issues ansehen** und prüfe, ob das Problem schon gemeldet ist.
2. Beschreibe unter **Was ist passiert?** den Fehler und darunter, wie er sich auslösen lässt.
3. Lies die Vorschau durch und klicke auf **Vorlage kopieren**.
4. Klicke auf **Neues Issue öffnen**, füge die Vorlage im Browser ein, gib einen Titel ein und sende das Issue ab. Dafür brauchst du ein GitHub-Konto.

## Was in der Vorlage steht

Neben deiner Beschreibung enthält sie App-Version, Rechner, gespeicherte Einstellungen, installierte Engines und die letzten fünf Fehler. Prompts, Songtexte und Titel nimmt die App nicht auf. Ordnerpfade, Benutzernamen in Pfaden und übliche Zugangsschlüssel blendet sie aus.

Eine Fehlermeldung kann trotzdem einen Dateinamen enthalten. Issues auf GitHub sind öffentlich, lies die Vorlage deshalb immer durch.

## Protokolle speichern

Reicht die Vorlage nicht aus, klicke auf **Protokolle speichern** und wähle einen Ort auf deinem Computer. Die ZIP-Datei enthält die Protokolle der App und ihrer Engines und die Angaben zu App und Rechner. Die App sendet sie nicht.

:::caution
Sieh dir die Datei an, bevor du sie weitergibst. In den Protokollen können Prompts, Songtexte, Titel und Dateinamen stehen. Ordnerpfade und übliche Zugangsschlüssel blendet die App aus.
:::

## Mit einem Coding-Agent

Ein Agent, der [per MCP](../../settings/mcp/) verbunden ist, kann den Fehler selbst untersuchen und ein Issue entwerfen. Schalte dafür unter **Einstellungen → Labs** die **Debug-Funktionen für MCP** ein und speichere.

:::caution
Der Agent kann dann die Protokolle der App lesen. Darin können Songtexte, Titel und Dateinamen stehen. Schalte die Funktion wieder aus, wenn du sie nicht mehr brauchst.
:::

Die App veröffentlicht auch hier nichts und weist den Agenten an, dir den Text vorher zu zeigen. Ob er sich daran hält, kann sie nicht prüfen. Hat er eigenen Zugriff auf GitHub, erlaube ihm das Veröffentlichen am besten nur mit Rückfrage.
