---
title: Bis zu 53 Spuren trennen
description: Mit MVSep Mega 53 einzelne Instrumente trennen, gruppieren und zusammenführen.
sidebar:
  order: 5
---

Ab Version 0.4.0 trennt **MVSep Mega 53** Aufnahmen in bis zu 53 Spuren, von Kick und Snare bis Saxofon und Leadgesang. Du findest das Modell unter **Einstellungen → Modelle → Trennmodelle → Modell hinzufügen** (rund 1,4 GB). Es braucht die **Laufzeit für Quelltrennung** mit PyTorch, auch [auf dem Mac](../separate/#wann-der-mac-pytorch-braucht).

## Spuren auswählen

Wähle unter **Trennziel** nur, was du brauchst. Das spart Rechenzeit und Speicher.

- **Alles ohne Summenspuren** nimmt alle einzelnen Instrumente.
- **Nur Summenspuren** nimmt zusammengefasste Spuren wie Schlagzeug oder Streicher.

Wählst du beides, sind überlappende Summenspuren im Mixer zuerst stumm. Sonst wären Instrumente doppelt zu hören.

## Den Überblick behalten

- Der Mixer fasst viele Spuren in **Gruppen** wie Drums, Bass und Vocals zusammen. Ein Klick klappt eine Gruppe auf. Jede Gruppe hat eigene Regler.
- **Spuren aufräumen** wählt sehr leise Spuren vor und fasst sie als **Reste** zusammen. Höre vorher mit **S** hinein.
- **Spuren zusammenführen** macht aus einer Auswahl eine neue Spur. Effekte und Fader werden dabei nicht eingerechnet.

Speichere danach die Mischung, sonst geht die neue Spur verloren.
