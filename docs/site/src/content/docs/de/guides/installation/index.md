---
title: Installation
description: Das passende Paket von Music Generator Desktop für Mac, Windows oder Linux finden.
sidebar:
  label: Passendes Paket
  order: 1
---

Lade das Paket für deinen Rechner von der [Release-Seite von 0.5.2](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.5.2) herunter. Du findest es dort unter **Assets**.

| Rechner | Paket | Voraussetzungen |
| --- | --- | --- |
| Mac mit Apple-Chip (M1 oder neuer) | `macos-arm64.dmg` oder `.zip` | macOS 14 oder neuer |
| Windows-PC | `windows-x64.msi` oder `.zip` | Windows 10 oder 11 (x64), aktueller Grafiktreiber |
| Linux-PC | `linux-x64.AppImage` | x64, Ubuntu 22.04 oder kompatible neuere Distribution, aktueller Grafiktreiber |
| Linux-PC mit NVIDIA-Karte | `linux-x64-cuda.AppImage` | wie oben, dazu ein NVIDIA-Treiber ab 570.124.06 |

Alle Dateinamen beginnen mit `Music-Generator-0.5.2-`. Für Intel-Macs ist [0.4.1](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.4.1) die letzte Version.

## Weiter geht es mit deinem System

- [Auf dem Mac installieren](./macos/)
- [Unter Windows installieren](./windows/)
- [Unter Linux installieren](./linux/)

## Was du außerdem brauchst

- **Internet** für die erste Einrichtung. Danach erzeugst du Musik offline.
- **Mehrere GB freien Speicher** für die Modelle. Den genauen Bedarf zeigt der Einrichtungsassistent vor dem Download.
- **Python 3.12** nur unter Windows und Linux, und ab Version 0.6.0 nur noch, wenn du [Spuren mit PyTorch trennen](../stems/separate/#wann-du-pytorch-brauchst) willst.

## Download prüfen

Zu jedem Paket gibt es eine Datei mit der Endung `.sha256`. Stimmt die Prüfsumme deines Downloads mit ihr überein, ist die Datei vollständig und unverändert.

| System | Befehl |
| --- | --- |
| macOS | `shasum -a 256 DATEI` |
| Windows (PowerShell) | `Get-FileHash DATEI` |
| Linux | `sha256sum DATEI` |
