---
draft: true
title: Weniger Speicher mit ACE Music v1 Flash
description: DiT precision und Low VRAM der nativen MLX-Engine einstellen.
sidebar:
  order: 7
  badge: "0.5.1"
---

<!-- Für 0.5.1: gehört als Abschnitt in flash.md, vor „Eigene LoRA verwenden“. -->

Unter **Einstellungen → Modelle → Engines** klappst du unter der Tabelle **ACE Music v1 Flash · Native MLX** auf. Der Bereich erscheint, sobald die experimentelle Engine installiert ist.

- **DiT precision:** `BF16` ist voreingestellt, auf Macs mit weniger als 24 GiB Arbeitsspeicher `8-bit`. `8-bit` und `4-bit` brauchen weniger Speicher für den Teil, der aus der geschriebenen Musik den Klang macht. **Auch bei gleichem Seed kann ein anderer Song entstehen.**
- **Low VRAM:** hält nur die Modellteile im Speicher, die gerade rechnen. Vorschau, Pause und Fortsetzen bleiben. Dafür lädt jeder Song die Modelle neu und dauert länger, auch nach einer Pause. Eine Änderung gilt ab dem nächsten Song. Auf Macs mit weniger als 24 GiB ist Low VRAM immer an.

Eine neue Precision gilt für neue Songs. Neues Ende, Verlängern und andere Qualität behalten die des Originals. Was benutzt wurde, steht unter **ⓘ Aufnahmedetails**. Über MCP und Handy gelten die Einstellungen des Desktops.

Sprachmodell, Drafter und Text-Encoder rechnen mit 4-bit oder 8-bit, je nachdem, welche Variante du als Modell wählst.

Mit dieser Engine bietet die App **MLX 4-bit** ab 16 GiB Arbeitsspeicher an. Auf einem Mac mit 16 GB ist das noch nicht getestet, die Grenze folgt aus Messungen auf größeren Macs. **MLX 8-bit** braucht weiter 32 GiB.

Auf einem M5 Pro brauchten Testsongs von rund 60 s mit der 8-bit-Variante höchstens 11,1 GB. Mit `8-bit` waren es 9,8 GB, mit `4-bit` 9,1 GB und mit Low VRAM 6,4 bis 7,1 GB. Low VRAM änderte am Ergebnis nichts.

Auf einem M1 Pro mit 32 GB brauchte die Engine ohne die App mit der 4-bit-Variante und Low VRAM 9,5 GB für einen Song von 60 s, mit `8-bit` 8,2 GB. Ein Instrumental von knapp 10 Minuten brauchte 9,8 GB. Andere Macs sind nicht gemessen.
