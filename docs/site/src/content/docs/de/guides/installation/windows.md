---
title: Windows
description: Music Generator Desktop unter Windows 10 oder 11 mit Installer oder als portable App einrichten.
sidebar:
  order: 3
---

Du hast die Wahl: Der **MSI-Installer** richtet die App mit Startmenüeintrag ein. Das **ZIP** läuft ohne Installation aus einem Ordner.

## Mit dem Installer

1. Öffne die Datei `Music-Generator-0.5.2-windows-x64.msi`.
2. Folge dem Assistenten und bestätige die Frage nach Administratorrechten.
3. Starte **Music Generator** über das Startmenü.

## Als portable App

1. Entpacke das **gesamte ZIP** auf ein lokales Laufwerk, nicht auf ein Netzlaufwerk.
2. Lass die EXE und die Ordner `engine` und `WebView2` zusammen.
3. Öffne **Music Generator** in diesem Ordner.

## Wenn SmartScreen warnt

Windows kann beim ersten Start eine Warnung anzeigen. Prüfe zuerst, ob die Datei von der [offiziellen Release-Seite](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.5.2) stammt. Wähle dann **Weitere Informationen → Trotzdem ausführen**.

Beim ersten Start öffnet sich die [Ersteinrichtung](../first-setup/).

## Grafikkarte

Mit einem aktuellen Grafiktreiber nutzt die App deine Grafikkarte über Vulkan. Mit einer unterstützten NVIDIA-Karte ist auch CUDA möglich. Findet die App eine NVIDIA-Karte, aber keinen Treiber, weist sie dich bei der Einrichtung darauf hin. Fehlt die CUDA-Laufzeit, lädt **Easy** sie ab Version 0.5.1 beim Herunterladen eines ACE-Step-Modells gleich mit (rund 384 MiB, direkt von NVIDIA). Diesen Schritt kannst du überspringen. Ist dein Modell schon installiert, bietet **Easy** dir den Download nachträglich an. Welches Backend läuft, steht oben rechts neben **Rechenbackend**.
