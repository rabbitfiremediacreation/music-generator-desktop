---
title: Platz für deine Texte
description: Sehen, wie viel Beschreibung, Stil und Songtext ein Modell annimmt.
draft: true
sidebar:
  order: 2
  badge: "0.6.0"
---

Jedes Modell liest nur eine begrenzte Menge Text. Im Formular siehst du, wie viel Platz noch frei ist. Die Anzeige richtet sich nach dem gewählten Modell:

| Modell | Was du siehst | Was zählt |
| --- | --- | --- |
| **ACE Music v1 Flash** | Freie Zeichen, höchstens 4.061 | Beschreibung, Stil und Songtext zusammen |
| **YuE2**, **HeartMuLa**, **MuLaCover** und weitere | Belegter Anteil in Prozent | Beschreibung, Stil und Songtext zusammen |
| **Mimetic A0** | Freie Token, höchstens 128 | Beschreibung und Stil. Der Negativprompt hat eine eigene Anzeige |
| **Stable Audio 3** | Hinweis auf höchstens 256 Token | Beschreibung und Stil. Was darüber hinausgeht, lässt das Modell weg |
| **Text2midi** | Hinweis auf höchstens 512 Token | Beschreibung und Stil. Längere Texte lehnt das Modell ab |

Token sind Wortteile, wie das Modell sie liest. Angaben, die die App selbst ergänzt, zählen mit. Bei **Mimetic A0** zählt die App die Token, sobald das Modell installiert ist, vorher nennt sie nur die Grenze.

Bei der Anzeige in Prozent brauchen Umlaute, Emoji und viele Schriften mehr Platz als einfache Buchstaben. Auch bei Flash kann deshalb statt der Zeichen ein Prozentwert erscheinen, etwa bei japanischen Texten.

Bei **ACE-Step** erscheint keine Anzeige, denn dort kennt die App keine Grenze.

## Wenn der Text zu lang ist

Ab 90 % steht **Fast voll** an der Anzeige, über der Grenze **Zu lang**. **Generieren** ist dann gesperrt, und daneben steht, welche Texte du kürzen musst. Die App kürzt nichts von selbst.

- **Leere Beschreibung:** Die App setzt beim Generieren einen zufälligen Prompt ein. Er zählt in der Anzeige schon mit.
- **Instrumental mit Flash:** Der Songtext zählt nicht mit.
- **Eigene Songplan-Beschreibung:** Sie darf höchstens 2.048 Zeichen haben. Mit **Nur dieser Beschreibung folgen** kann die Anzeige **Platz für Songplan-Beschreibung und Songtext** heißen. Dann sind diese beiden Texte am knappsten.

## Beim Verlängern

Verlängerst du einen Flash-Song mit Gesang, steht die Anzeige auch unter **Verlängern**. Die Beschreibung des Originals zählt dort mit. Reicht es nicht, den Songtext zu kürzen, klicke auf **Einstellungen ins Formular übernehmen** und kürze dort die Beschreibung.

Hat ein älterer Flash-Song mehr als 4.061 Zeichen, gehen **Erneut versuchen** und **Ab einer Stelle neu** nicht mehr. Kürze seine Texte dann ebenfalls im Formular.
