---
title: Im Mixer arbeiten
description: Spuren mischen, mit EQ und Effekten formen und KI-Instrumente ergänzen.
sidebar:
  order: 2
---

Öffne einen getrennten Song über **••• → Mixer** oder links über **Mix**. Oben siehst du die Wellenformen, darunter hat jede Spur ihren Kanalzug. Rechts sitzt der **Master** für die Summe.

![Mixer mit Wellenformen, vier Kanalzügen und dem Master.](../../../../../assets/screenshots/manual/de/mixer.webp)

## Die wichtigsten Regler

- **Fader:** Lautstärke der Spur
- **Mute** und **Solo:** Spur stummschalten oder allein hören. Mehrere Solos sind möglich.
- **Balance:** Position zwischen links und rechts
- **High, Mid, Low:** Höhen, Mitten und Bässe
- **Filter:** nach links dumpfer, nach rechts dünner
- **Stereo:** Breite von Mono bis extra breit
- **Thresh, Ratio** und die Regler darunter: Kompressor, der laute und leise Stellen angleicht
- **De-Ess:** mildert scharfe S-Laute
- **DETUNE:** nur bei Gesang, verschiebt die Tonhöhe um bis zu 100 Cent, also einen Halbton
- **FX 1 bis 4:** Hall, Echo und Chorus, die sich mehrere Spuren teilen
- **Maximizer** am Master: macht den ganzen Mix [lauter](../../library/mastering/#den-ganzen-mix-lauter-machen)

Ziehe Regler nach oben oder unten. Mit <kbd>Shift</kbd> geht es feiner, ein Doppelklick setzt zurück. Im Feld unter dem Regler kannst du Werte eintippen.

## Ein einfacher Ablauf

1. Stelle mit den Fadern die Lautstärken ein. Beginne bei Gesang oder Melodie.
2. Verteile die Instrumente mit **Balance**. Bass und Gesang bleiben meist in der Mitte.
3. Entferne mit **Low** oder **Filter** unnötige Bässe bei Gitarren und Stimmen.
4. Gib etwas Hall dazu.
5. Vergleiche oben mit **Original** und **Mix**. Leuchtet am Master die Übersteuerung auf, senke die Fader.

Mit **MONO** am Master prüfst du, ob der Mix auch auf einem einzelnen Lautsprecher funktioniert.

## Eigener VST3-Effekt je Spur (Labs)

Ab Version 0.6.0 kann jede Spur einen eigenen VST3-Effekt haben, auf Macs mit Apple-Chip und unter Windows x64. **Das ist experimentell:** Geprüft ist es bisher nur mit Beispiel-Plug-ins, noch mit keinem gekauften und noch nicht an einem echten Windows-Rechner.

1. Schalte unter **Einstellungen → Labs** die **VST3-Effekte in Mastering und Mixer** ein und speichere.
2. Klicke oben im Kanal der Spur auf **VST3**.
3. Klicke beim ersten Mal auf **Nach Effekten suchen** und wähle einen Effekt.
4. Klicke auf **Fenster öffnen**. Die lautesten 20 Sekunden der Spur laufen in Schleife, und du stellst den Effekt ein.
5. Schließe das Fenster. Die App rechnet jetzt die ganze Spur durch. Bis sie fertig ist, spielt der Mixer die bisherige.

Der Effekt sitzt vor allen Reglern des Kanals. Fader, EQ und Kompressor kannst du also weiter ändern, ohne dass die App neu rechnet. Nachklang über das Ende der Spur hinaus fällt weg.

- **Entfernen:** Wähle **Kein Effekt** und klicke auf **Effekt entfernen**. Die Spur klingt dann wieder wie vorher.
- **Reparieren:** Eine [Reparatur](../repair/) arbeitet auf der Spur vor dem Effekt. Danach rechnet die App ihn mit denselben Einstellungen neu.
- **Plug-in fehlt oder Labs ist aus:** Die Spur klingt weiter wie berechnet, auch im Export. Ändern kannst du den Effekt dann nicht, entfernen schon.
- **Ein anderer Auftrag läuft:** Berechnen kannst du die Spur erst, wenn er fertig ist.

:::caution
Plug-ins sind fremder Code und laufen ohne Sandbox in einem eigenen Prozess. Nutze nur Plug-ins, denen du vertraust.
:::

Einen Effekt für den ganzen Song wählst du [beim Mastern](../../library/mastering/#eigener-vst3-effekt-labs).

## Mischung speichern

Unter **Mix speichern** sicherst du deinen Stand. **Als neue Fassung speichern** legt eine zweite Version an, sodass du vergleichen kannst. **Rückgängig** und **Wiederholen** stehen ebenfalls oben.

## Spuren ergänzen

- **Zeitgleiche Audiospur hinzufügen** lädt eine eigene Aufnahme. Sie beginnt am Anfang des Projekts.
- **KI-Spur erzeugen** lässt ACE-Step ein Instrument zum laufenden Mix spielen. Dafür brauchst du **ACE-Step 1.5 Base** oder **XL Base** und den [Expert Mode](../../settings/models/#expert-mode). Der Mix darf höchstens zehn Minuten lang sein.
- **Stimme ändern (Labs)** lässt Gesang mit deiner eigenen Stimme neu klingen, siehe [Gesang mit eigener Stimme](../voice/).

**Weiter:** [Mix und Spuren exportieren](../export/)
