---
title: CyberTek anpassen
description: Farben, Szene, Charakter und Animationen des Themes CyberTek einstellen.
draft: true
sidebar:
  order: 6
  badge: "0.5.0"
---

**CyberTek** ist das Release-Theme von 0.5.0: eine Cyberpunk-Stadt hinter deinem Studio, mit Regen, Neonlicht und einer Figur als Hologramm. Neue Installationen starten damit. Wer die App schon nutzt, behält sein Theme.

Wähle CyberTek unter **Einstellungen → Darstellung** bei den **Release-Themes**. Unter der Theme-Auswahl erscheinen dann seine eigenen Einstellungen. Jede Änderung wirkt sofort und wird gespeichert.

![Auftragsqueue mit CyberTek: Skyline in vier Farben, Regen, Drohne und der DJ als Hologramm.](../../../../../assets/screenshots/0.5.0/queue-de.webp)

*Entwicklungsstand von 0.5.0 mit Beispieldaten.*

## Farben

- **Quad · vier Farben:** Prism, Volt, Ember, Arctic und Circuit leuchten in vier Farben zugleich. Voreingestellt ist Prism.
- **Duo · zwei Farben:** Neon, Acid, Toxic, Ice und Redline.

Die Farben gelten für die Oberfläche und für das Licht in der Szene. Nur Prism und Neon enthalten Pink.

![CyberTek-Einstellungen mit zehn Farbpaletten, Farbwechsel und acht Szenen.](../../../../../assets/screenshots/0.5.0/cybertek-colors-de.webp)

## Szene

| Szene | Hintergrund | Regen und Gewitter |
| --- | --- | --- |
| **Skyline**, **Nachtmarkt**, **Magnetbahn** | Bild mit Effekten | ja |
| **Boxenwand**, **Produzentenloft** | Bild mit Effekten | nein |
| **Nachtfahrt** | vollständig animiert | ja |
| **Datennetz**, **Klangmeer** | vollständig animiert | nein |

Im **Klangmeer** wird dein Song zu Wellen. Jede Linie zeigt die Frequenzen eines Moments, tiefe Töne links und hohe rechts. Laute Momente türmen sich zu Wellenkämmen auf. Die Linien entstehen am Horizont, rollen auf dich zu und lösen sich vor dir auf. So siehst du etwa die letzten zehn Sekunden des Songs, bei ruhiger Bewegung entsprechend mehr. Ohne Musik bewegen sich sanfte Wellen.

## Charakter

Zur Wahl stehen **Netrunner**, **DJ**, **Android-Stimme**, **Bassistin** und **Straßensamurai**. Mit **Niemand** bleibt die Szene leer.

![CyberTek-Einstellungen mit fünf Figuren, Charakterwechsel, Effekten, Effektstärke und Transparenz.](../../../../../assets/screenshots/0.5.0/cybertek-character-de.webp)

## Automatisch wechseln

**Farbwechsel**, **Szenenwechsel** und **Charakterwechsel** stellst du getrennt ein:

- **Nie:** Deine Auswahl bleibt stehen.
- **Bei jedem neuen Song:** Es geht weiter, sobald im Player ein anderer Song startet.
- **Jede Minute:** Es geht nach der Uhr weiter, auch ohne Musik.

Beim Farbwechsel tauschen die vier Farben einer Quad-Palette die Plätze, auch in der Oberfläche. Duo-Paletten wechseln nicht. Voreingestellt wechseln Farben und Charakter mit jedem neuen Song, die Szene bleibt.

## Effekte und Transparenz

Unter **Effekte** schaltest du jeden Effekt einzeln:

- **Regen und Gewitter** gibt es nur in Szenen unter freiem Himmel, siehe Tabelle.
- **Flugverkehr** zieht seine Lichtspuren ebenfalls nur dort. Die Drohne fliegt durch jede Szene.
- **Flackerndes Neon** wirkt in den fünf Szenen mit Bild.
- **Nebel**, **Lichtstrahlen**, **Glitch** und **Bildzeilen** wirken überall.
- **Reaktion auf Musik** lässt Licht, Figur und Pegel dem Song im Player folgen. Der Spurmixer ist nicht angebunden.

**Effektstärke** regelt alle Effekte gemeinsam. **Transparenz der Flächen** bestimmt, wie stark die Szene durch Formular und Bibliothek scheint. Sind Texte schwer zu lesen, stell sie niedriger.

## Bewegung und Leistung

- **Voll:** normales Tempo.
- **Ruhig:** läuft langsamer und schont die Grafikkarte.
- **Aus:** zeigt ein Standbild. Auch die automatischen Wechsel ruhen dann.

Reduziert dein System Bewegung, zeigt CyberTek immer ein Standbild und die Auswahl ist gesperrt. Ohne WebGL 2 oder ohne Grafikbeschleunigung siehst du nur einen ruhenden Hintergrund ohne Figur und Szeneneffekte.

## Mischen und zurücksetzen

**Zufällig mischen** würfelt Farben, Szene, Charakter, Effekte und Effektstärke neu aus. Bewegung, Transparenz und die automatischen Wechsel bleiben, wie sie sind. **CyberTek zurücksetzen** stellt alle CyberTek-Einstellungen auf die Vorgaben zurück.
