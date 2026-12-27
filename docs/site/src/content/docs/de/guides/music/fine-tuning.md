---
title: Feineinstellungen
description: Länge, Tempo, Iterationen, Varianz, Tonart und Seed in Music Generator Desktop gezielt einsetzen.
sidebar:
  order: 3
---

Für den Anfang brauchst du nichts davon. Wenn du mehr Einfluss willst, findest du **Länge** und **BPM** direkt im Formular und den Rest unter **Erweitert**. Die Angaben hier gelten für ACE-Step. Andere Modelle zeigen eigene Regler.

| Einstellung | Was sie bewirkt | Guter Startwert |
| --- | --- | --- |
| **Länge** | 10 Sekunden bis 10 Minuten. Lange Songs brauchen viel Zeit und Speicher. | 0:30 zum Testen, 1:30 für einen Song |
| **BPM** | Das Tempo. Ganz links wählt das Modell selbst. | Auto |
| **Iterationen** | Rechenschritte der Klangerzeugung. Mehr Schritte dauern länger. | 80 mit Grafikkarte, höchstens 30 auf der CPU |
| **Varianz** | Niedrig bleibt nah an deiner Beschreibung, hoch klingt freier, zu hoch zerfahren. | 0,85 |
| **Tonart** und **Takt** | Geben eine Richtung vor. | Auto |
| **Seed** | Startwert für den Zufall. | leer |

Die App merkt sich Länge, BPM, Iterationen, Varianz und Versionen bis zum nächsten Start. **Grundeinstellungen zurücksetzen** stellt die Startwerte wieder her. Ab Version 0.5.1 machst du das mit dem Notensymbol **Neuer Song…** in der Titelleiste. Es leert zusätzlich Titel, Prompt, Stil und Songtext.

## Ein Ergebnis wiederholen

Bleibt **Seed** leer, klingt jeder Versuch anders. Mit einem festen Seed und denselben Angaben kommst du einem früheren Ergebnis sehr nahe. Dafür müssen auch Modell und App-Version gleich sein. Ganz identisch wird es nicht immer.

So vergleichst du gezielt: Setze einen Seed, ändere eine einzige Einstellung und höre beide Fassungen nacheinander an.

## Wenn die CPU rechnet

Ohne passende Grafikkarte rechnet die App auf der CPU. Ab 30 Iterationen wird der Regler rot, und über 30 fragt die App nach. **Mit 30 starten** ist dann meist die richtige Wahl. Was künftig passieren soll, legst du unter **Einstellungen → Generierung → Verhalten bei hohen CPU-Iterationen** fest.
