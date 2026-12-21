---
title: Linux
description: Music Generator Desktop als AppImage unter Linux starten, mit Vulkan, CPU oder NVIDIA CUDA.
sidebar:
  order: 4
---

Music Generator kommt als AppImage, also als einzelne Datei ohne Installation. Es gibt zwei Ausgaben:

- `linux-x64.AppImage` rechnet mit Vulkan oder auf der CPU und passt für die meisten Rechner.
- `linux-x64-cuda.AppImage` ist für NVIDIA-Karten mit Treiber ab **570.124.06**. Diese Ausgabe ist noch nicht auf echter NVIDIA-Hardware abgenommen.

## Starten

Mache die Datei ausführbar und öffne sie:

```sh
chmod +x Music-Generator-0.5.0-linux-x64.AppImage
./Music-Generator-0.5.0-linux-x64.AppImage
```

Für die CUDA-Ausgabe passt du den Dateinamen an. Beim ersten Start öffnet sich die [Ersteinrichtung](../first-setup/).

## Wenn FUSE fehlt

Meldet dein System, dass FUSE nicht verfügbar ist, entpackst du das AppImage und startest es aus dem entstandenen Ordner:

```sh
./Music-Generator-0.5.0-linux-x64.AppImage --appimage-extract
./squashfs-root/AppRun
```
