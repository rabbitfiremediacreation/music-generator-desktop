---
title: Customize CyberTek
description: Set the colors, scene, character and animations of the CyberTek theme.
draft: true
sidebar:
  order: 6
  badge: "0.5.0"
---

**CyberTek** is the release theme of 0.5.0: a cyberpunk city behind your studio, with rain, neon light and a character as a hologram. New installations start with it. If you already use the app, you keep your theme.

Choose CyberTek under **Settings → Appearance** among the **Release themes**. Its own settings then appear below the theme selection. Every change applies at once and is saved.

![Queue with CyberTek: the skyline in four colors, rain, a drone and the DJ as a hologram.](../../../../../assets/screenshots/0.5.0/queue-en.webp)

*0.5.0 development build with sample data.*

## Colors

- **Quad · four colors:** Prism, Volt, Ember, Arctic and Circuit glow in four colors at once. Prism is the default.
- **Duo · two colors:** Neon, Acid, Toxic, Ice and Redline.

The colors apply to the interface and to the light in the scene. Only Prism and Neon contain pink.

![CyberTek settings with ten color palettes, color changes and eight scenes.](../../../../../assets/screenshots/0.5.0/cybertek-colors-en.webp)

## Scene

| Scene | Background | Rain and lightning |
| --- | --- | --- |
| **Skyline**, **Night market**, **Maglev station** | Picture with effects | yes |
| **Speaker wall**, **Producer loft** | Picture with effects | no |
| **Night drive** | Fully animated | yes |
| **Data grid**, **Sea of sound** | Fully animated | no |

In the **Sea of sound**, your song turns into waves. Every line shows the frequencies of one moment, with low notes on the left and high notes on the right. Loud moments rise into crests. The lines appear at the horizon, roll towards you and dissolve in front of you. This way you see about the last ten seconds of the song, and more than that with calm motion. Without music, gentle waves keep moving.

## Character

Choose **Netrunner**, **DJ**, **Android vocalist**, **Bassist** or **Street samurai**. With **Nobody**, the scene stays empty.

![CyberTek settings with five characters, character changes, effects, effect strength and transparency.](../../../../../assets/screenshots/0.5.0/cybertek-character-en.webp)

## Change automatically

Set **Change colors**, **Change scene** and **Change character** separately:

- **Never:** Your choice stays.
- **With every new song:** The next one follows when a different song starts in the player.
- **Every minute:** The next one follows by the clock, even without music.

When the colors change, the four colors of a Quad palette swap places, in the interface too. Duo palettes do not change. By default, the colors and the character change with every new song and the scene stays.

## Effects and transparency

Under **Effects**, you switch each effect on or off:

- **Rain and lightning** only appear in scenes under the open sky, see the table.
- **Air traffic** also draws its light trails only there. The drone flies through every scene.
- **Flickering neon** works in the five scenes with a picture.
- **Fog**, **Light beams**, **Glitch** and **Scanlines** work everywhere.
- **React to music** makes the light, the character and the level meter follow the song in the player. The stem mixer is not connected.

**Effect strength** controls all effects together. **Panel transparency** sets how much of the scene shines through the form and library. If text is hard to read, lower it.

## Motion and performance

- **Full:** normal speed.
- **Calm:** runs slower and is easier on the graphics card.
- **Off:** shows a still image. The automatic changes pause too.

If your system reduces motion, CyberTek always shows a still image and the selection is locked. Without WebGL 2 or graphics acceleration, you only see a still background without the character and scene effects.

## Shuffle and reset

**Shuffle** draws new colors, a new scene, character, effects and effect strength. Motion, transparency and the automatic changes stay as they are. **Reset CyberTek** returns all CyberTek settings to their defaults.
