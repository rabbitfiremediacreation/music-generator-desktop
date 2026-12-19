---
title: Songs mit ACE Music v1 Flash
description: Songs schon beim Entstehen anhören, umbauen, verlängern und die Qualität nachträglich erhöhen.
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

Klicke in der Songzeile auf **HQ** und wähle eine Stufe. Zur Wahl steht hier auch **Ultra** mit 100 Iterationen. Das dauert deutlich länger, der Klang ändert sich ab **Extra hoch** aber nur noch wenig. Während die App rechnet, kannst du den Song weiter abspielen.

Es entsteht kein neuer Song, sondern eine weitere Aufnahme derselben Musik. In den Songdetails wechselst du mit dem Regler **Qualität** zwischen den fertigen Stufen. Die gewählte gilt für Wiedergabe, Export und Weiterverarbeitung. Entwürfe, verlängerte Songs und Songs mit neuem Ende lassen sich nicht neu rechnen.

## Songparts ansteuern

Unter der Wellenform zeigt der Player Intro, Strophe, Refrain und die anderen Songparts. Ein Klick springt dorthin, **Songpart wiederholen** spielt den Teil in Schleife. Die Positionen sind aus der Partitur berechnet und meist auf eine halbe Sekunde genau.

## Aus einem Song neue Fassungen machen

Öffne **••• → Neue Version …** und wähle, was du ändern willst. Das Original bleibt immer unverändert. Angezeigt wird nur, was mit diesem Song geht.

| Du willst | Wähle |
| --- | --- |
| Stil, Instrumente oder Stimme ändern | **Anderer Stil** |
| einen anderen Text singen lassen | **Neuer Liedtext** |
| Refrain wiederholen, Teile verschieben oder entfernen | **Songparts umstellen** |
| nur das Ende neu | **Ab einer Stelle neu** |
| den Song länger machen | **Verlängern** |

**Die ersten drei** füllen das Formular aus, und du startest selbst. Das Modell nimmt dann den ganzen Song neu auf, auch die Begleitung. Beim Umstellen folgt der Liedtext der neuen Reihenfolge, wenn seine Abschnitte eindeutig zur Partitur passen. Sonst bleibt er stehen, und die App weist darauf hin.

**Ab einer Stelle neu** behält alles vor der gewählten Stelle. Wähle einen Songpart, die Wiedergabeposition oder eine Sekunde und klicke auf **Neues Ende erzeugen**.

**Remix aus der Aufnahme** im Songmenü ist ein anderer Weg: Er nimmt die Aufnahme als Vorlage und braucht [ACE-Step](../remix/).

## Einen Song verlängern

**Verlängern** gibt es nur für fertige Songs der experimentellen Engine **Native MLX**, siehe [Zwei Engines für den Mac](../../settings/flash/#zwei-engines-für-den-mac).

1. Gib die neue Gesamtlänge ein: mindestens 10 Sekunden mehr als bisher, höchstens 600 Sekunden.
2. Ergänze bei Songs mit Gesang am Ende neuen Text, wenn du magst.
3. Klicke auf **Song verlängern**.

Die App setzt etwa 10 Sekunden vor dem Ende an. Ab dort ist alles neu, auch der alte Schluss. Der neue Song kann einige Sekunden kürzer werden als gewünscht, und die Ergebnisse schwanken. Gefällt dir eins nicht, klicke beim verlängerten Song auf **Neuer Versuch mit neuem Seed**.

Fehlt **Verlängern**, stammt der Song von der offiziellen Engine, ist ein Entwurf oder schon fast zehn Minuten lang, oder seine Zwischenergebnisse wurden gelöscht. **••• → Aufnahme mit ACE-Step verlängern** geht auch dann, arbeitet aber [mit der Aufnahme](../extend/) statt mit der Partitur.

## Mit der Partitur arbeiten

**Partitur** in den Songdetails öffnet die Noten im ABC-Format. Ein Klick in den Text kopiert sie. Beim **Anderen Stil** steht die Partitur auch im Formular, dort kannst du sie bearbeiten.

Für deine DAW öffnest du in der Songzeile das Downloadmenü und wählst **MIDI · Partitur**. Gesang, Instrumentalmelodie und Akkorde liegen auf eigenen Spuren. Die Datei enthält die geplanten Noten und ist keine Mitschrift der Aufnahme. Beides kann voneinander abweichen.

Eine eigene Partitur fügst du unter **Erweitert → Partitur** ein oder lädst sie mit **ABC-Datei importieren**. Du kannst sie um bis zu zwölf Halbtöne transponieren. **Oktave des Gesangs** verschiebt nur die gesungene Melodie um bis zu zwei Oktaven, die Begleitung bleibt. Verwende nur Kompositionen, an denen du die Rechte hast.

## Feinheiten einstellen

Lässt du diese Einstellungen unverändert, gelten die Vorgaben des Modells.

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Kreativität** | Niedrige Werte halten sich an Naheliegendes. Hohe Werte wagen mehr und können danebenliegen. Für Songplan, Partitur und Musik lassen sich auch Einzelwerte setzen. |
| **Eigene Beschreibung für den Songplan** | Ersetzt die Beschreibung, die sich das Modell vor der Musik selbst schreibt. Höchstens 2.048 Zeichen. |
| **Rechenverfahren** | Bestimmt, wie aus der fertigen Musik Klang wird. Melodie und Text bleiben gleich. **Midpoint** ist die Vorgabe, **AB3** rechnet etwa so genau, **Euler** ungenauer. |
| **Überlappung der Abschnitte** | Wie viel für einen glatten Übergang doppelt gerechnet wird. Wirkt nur bei Songs über etwa 30 Sekunden. |
| **Song am Stück rendern** | Rechnet den Klang in einem Durchgang. Dann gibt es keine Live-Vorschau, und lange Songs brauchen mehr Speicher. |
| **Guidance (CFG)** | Nur auf dem Mac. Auf NVIDIA-Karten rechnet Flash ohne CFG, deshalb fehlt der Regler dort. |

Eine **eigene LoRA** wählst du ebenfalls im Formular, sobald du eine [hinzugefügt](../../settings/flash/#eigene-lora-verwenden) hast.

Ein neues Ende, eine Verlängerung und eine andere Qualität rechnen mit den Einstellungen des Originals weiter. Eine LoRA muss dafür noch vorhanden sein.
