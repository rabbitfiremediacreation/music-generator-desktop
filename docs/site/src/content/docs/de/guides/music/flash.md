---
title: Songs mit ACE Music v1 Flash
description: Songs schon beim Entstehen anhören, die Partitur bearbeiten, Songparts umstellen und die Qualität nachträglich erhöhen.
draft: true
sidebar:
  order: 8
  badge: "0.5.0"
---

**ACE Music v1 Flash** von [ACE Music](https://acemusic.ai) schreibt zu deiner Idee erst eine Partitur und nimmt dann den Song auf. Dadurch kannst du Melodie und Aufbau später weiterverwenden. Vorher musst du die Engine [einrichten](../../settings/flash/).

## Song erzeugen

1. Wähle im Studio unter **Modelle wählen** das Modell **ACE Music v1 Flash**.
2. Beschreibe den Song. Für Gesang brauchst du einen Text, sonst schalte auf Instrumental.
3. Stelle die **Länge** ein, von 5 Sekunden bis 10 Minuten. **Länge vom Modell bestimmen lassen** macht deinen Wert zur Obergrenze.
4. Wähle die **Qualität**: **Schnell**, **Standard**, **Hoch** oder **Extra hoch**.
5. Klicke auf **Generieren**.

Melodie, Text und Aufbau bleiben bei gleichen Einstellungen und gleichem Seed in jeder Stufe gleich. Höhere Stufen arbeiten den Klang genauer aus und dauern länger. Du kannst also mit **Schnell** Ideen sammeln und die beste später hochrechnen.

Unter **Erweitert** gibst du Tempo, Tonart, Taktart und Gesangssprache vor. Das sind Hinweise, das Modell kann davon abweichen.

## Schon beim Entstehen anhören

Während der Song entsteht, erscheinen in der Songzeile:

- **Jetzt anhören** spielt ab, was schon fertig ist. Danach übernimmt der Player an derselben Stelle.
- **Generierung pausieren** hält an. Mit **Generierung fortsetzen** geht es weiter, auch nach einem Neustart der App.
- **Stoppen und als Entwurf behalten** speichert den fertigen Teil.

**Abbrechen** verwirft den Song.

## Qualität nachträglich erhöhen

Klicke in der Songzeile auf **HQ** und wähle eine Stufe. Zur Wahl steht hier auch **Ultra** mit 100 Iterationen. Das dauert deutlich länger, der Klang ändert sich ab **Extra hoch** aber nur noch wenig.

Es entsteht kein neuer Song, sondern eine weitere Fassung. In den Details wechselst du zwischen den Fassungen. Die gewählte gilt für Wiedergabe, Export und Weiterverarbeitung. Entwürfe und Songs mit neuem Ende lassen sich nicht neu rechnen.

## Songparts ansteuern

Unter der Wellenform zeigt der Player Intro, Strophe, Refrain und die anderen Songparts. Ein Klick springt dorthin, **Songpart wiederholen** spielt den Teil in Schleife. Die Positionen sind aus der Partitur berechnet und meist auf eine halbe Sekunde genau.

## Aus einem Song neue Fassungen machen

Alle Wege lassen das Original unverändert. Bei den ersten drei füllt die App das Formular aus, und du startest selbst. Das Modell nimmt dann den ganzen Song neu auf, auch die Begleitung.

| Du willst | So geht es |
| --- | --- |
| Stil, Instrumente oder Stimme ändern | **••• → Über die Partitur remixen** |
| einen anderen Text singen lassen | **••• → Neuer Liedtext, gleiche Melodie** |
| Refrain wiederholen, Teile verschieben oder entfernen | in den Details **Songparts umstellen**, dann **Ins Formular übernehmen** |
| nur das Ende neu | in den Details **Ab einer Position neu erzeugen**, dann **Neues Ende erzeugen** |

Beim Umstellen folgt der Liedtext der neuen Reihenfolge, wenn seine Abschnitte eindeutig zur Partitur passen. Sonst bleibt er stehen, und die App weist darauf hin. Beim neuen Ende bleibt alles vor der gewählten Position erhalten.

**Remix** im selben Menü ist ein anderer Weg: Er nimmt die Aufnahme als Vorlage und braucht [ACE-Step](../remix/).

## Mit der Partitur arbeiten

**Partitur anzeigen** in den Details öffnet die Noten im ABC-Format. Du kannst sie kopieren oder mit **Partitur für neuen Song verwenden** ins Formular holen.

**Als MIDI exportieren** speichert Gesang, Instrumentalmelodie und Akkorde auf eigenen Spuren für deine DAW. Die Datei enthält die geplante Partitur und ist keine Mitschrift der Aufnahme. Beides kann voneinander abweichen.

Eine eigene Partitur fügst du unter **Erweitert → Partitur** ein oder lädst sie mit **ABC-Datei importieren**. Dort transponierst du sie auch um bis zu zwölf Halbtöne. Verwende nur Kompositionen, an denen du die Rechte hast.

## Experimentelle Engine für Apple-Chips

**ACE Music v1 Flash · Native MLX** ist unsere eigene Umsetzung ohne Python. ACE Music hat sie weder entwickelt noch geprüft. Sie nutzt dieselben Modelldateien und bietet dieselben Funktionen. Jede der beiden Engines kann nur ihre eigenen Songs ab einer Position neu erzeugen.

Auf einem M5 Pro mit 64 GB war ein Song von 74 Sekunden (4-bit, 16 Iterationen) nach 37 statt 45 Sekunden fertig, wenn das Modell schon geladen war. Dafür brauchte sie 2 bis 3 GB mehr Speicher.
