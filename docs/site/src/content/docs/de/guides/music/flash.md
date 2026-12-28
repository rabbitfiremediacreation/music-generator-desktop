---
title: Songs mit ACE Music v1 Flash
description: Songs schon beim Entstehen anhören, umbauen, verlängern und die Qualität nachträglich erhöhen.
sidebar:
  order: 8
---

**ACE Music v1 Flash** von [ACE Music](https://acemusic.ai) schreibt zu deiner Idee erst eine Partitur und nimmt dann den Song auf. Dadurch kannst du Melodie und Aufbau später weiterverwenden. Vorher musst du die Engine [einrichten](../../settings/flash/).

## Song erzeugen

1. Wähle im Studio unter **Modelle wählen** das Modell **ACE Music v1 Flash**.
2. Beschreibe den Song. Für Gesang brauchst du einen Text, sonst schalte auf Instrumental.
3. Stelle die **Länge** ein, von 5 Sekunden bis 10 Minuten. **Länge vom Modell bestimmen lassen** macht deinen Wert zur Obergrenze.
4. Wähle die **Qualität**: **Schnell**, **Standard**, **Hoch** oder **Extra hoch**.
5. Lass **Kreativität** auf 0 oder verschiebe den Regler: nach links wird das Ergebnis vorhersehbarer, nach rechts abwechslungsreicher.
6. Klicke auf **Generieren**.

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

HQ rechnet den Klang immer am Stück statt in Abschnitten. Dadurch gibt es keine Übergänge, und der Klang kann sich auch im Detail und in der Stereobreite ändern. Sehr lange Songs brauchen so mehr Speicher: Bei 10 Minuten waren es im Test auf einem Mac rund 2,5 GiB zusätzlich. Reicht der Speicher nicht, siehst du eine Meldung, und dein Song bleibt, wie er ist.

Ist die Engine des Songs veraltet, steht im Menü **HQ** ein Hinweis darauf. **Engines** führt dann direkt zur Aktualisierung. Mit der offiziellen Engine geht Hochrechnen trotzdem, **Native MLX** braucht dafür ab Version 0.6.0 das aktuelle Enginepaket.

Die App prüft, ob beim Hochrechnen dieselbe Musik entsteht. Weicht sie ab, bleibt dein Song, wie er ist. Bei Songs aus 0.5.2 oder älter braucht sie dafür die Zwischenergebnisse. Hast du sie gelöscht, lässt sich ein solcher Song nicht mehr hochrechnen.

Mit der offiziellen Engine bleibt die Prozentzahl während der Klangberechnung stehen, auch wenn alles läuft. Dass die App noch rechnet, siehst du an der laufenden Uhr. Nach **Abbrechen** kann es gut 10 Sekunden dauern, bis die Engine frei ist.

Es entsteht kein neuer Song, sondern eine weitere Aufnahme derselben Musik. In den Songdetails wechselst du mit dem Regler **Qualität** zwischen den fertigen Stufen. Die gewählte gilt für Wiedergabe, Export und Weiterverarbeitung. Entwürfe, verlängerte Songs und Songs mit neuem Ende lassen sich nicht neu rechnen.

## Songparts ansteuern

Unter der Wellenform zeigt der Player Intro, Strophe, Refrain und die anderen Songparts. Ein Klick springt dorthin, **Songpart wiederholen** spielt den Teil in Schleife. Die Positionen sind aus der Partitur berechnet und meist auf eine halbe Sekunde genau.

## Aus einem Song neue Fassungen machen

Klicke in den Songdetails auf **Neue Version** und wähle, was du ändern willst. Im Songmenü geht es auch über **••• → Neue Version …**. Das Original bleibt immer unverändert.

| Du willst | Wähle |
| --- | --- |
| Stil, Instrumente oder Stimme ändern | **Anderer Stil** |
| einen anderen Text singen lassen | **Neuer Liedtext** |
| Refrain wiederholen, Teile verschieben oder entfernen | **Songparts umstellen** |
| nur das Ende neu | **Ab einer Stelle neu** |
| den Song länger machen | **Verlängern** |

![Aufgeklappter Song mit den fünf Wegen zu einer neuen Version und der Angabe der verwendeten LoRA.](../../../../../assets/screenshots/0.5.0/flash-versions-de.webp)

*Entwicklungsstand von 0.5.0 mit Beispieldaten.*

**Die ersten drei** füllen das Formular aus, und du startest selbst. Das Modell nimmt dann den ganzen Song neu auf, auch die Begleitung. Beim Umstellen folgt der Liedtext der neuen Reihenfolge, wenn seine Abschnitte eindeutig zur Partitur passen. Sonst bleibt er stehen, und die App weist darauf hin.

**Ab einer Stelle neu** behält alles vor der gewählten Stelle. Wähle einen Songpart, die Wiedergabeposition oder eine Sekunde und klicke auf **Neues Ende erzeugen**. Die Auswahl erscheint nur, solange die Zwischenergebnisse des Songs noch da sind. Ist gar keine neue Version möglich, nennt die App den Grund.

**Remix aus der Aufnahme** im Songmenü ist ein anderer Weg: Er nimmt die Aufnahme als Vorlage und braucht [ACE-Step](../remix/).

## Einen Song verlängern

**Verlängern** gibt es nur für fertige Songs der experimentellen Engine **Native MLX**, siehe [Zwei Engines für den Mac](../../settings/flash/#zwei-engines-für-den-mac).

1. Gib die neue Gesamtlänge ein: mindestens 10 Sekunden mehr als bisher, höchstens 600 Sekunden.
2. Ergänze bei Songs mit Gesang am Ende neuen Text, wenn du magst.
3. Klicke auf **Song verlängern**.

Die App setzt etwa 10 Sekunden vor dem Ende an, bei Songs unter 20 Sekunden in der Mitte. Ab dort blendet die alte Aufnahme in die neue Musik über, auch der Schluss ist dann neu. Der neue Song kann einige Sekunden kürzer werden als gewünscht, und die Ergebnisse schwanken. Gefällt dir eins nicht, klicke beim verlängerten Song auf **Neuer Versuch mit neuem Seed**. Das geht, solange das Original und seine Zwischenergebnisse noch da sind.

Fehlt **Verlängern**, stammt der Song von der offiziellen Engine, ist ein Entwurf oder schon fast zehn Minuten lang, oder seine Zwischenergebnisse wurden gelöscht.

### Mit ACE-Step verlängern

Auch Songs der offiziellen Engine kannst du fortsetzen, dann mit ACE-Step: Wähle im Songmenü **••• → Aufnahme mit ACE-Step verlängern**. Wie es weitergeht, steht unter [Song verlängern](../extend/).

Flash speichert mit 24 Bit, die verlängerte Version hat 16 Bit. Das Original bleibt unverändert. Unter **••• → Nutzungsbedingungen** nennt die verlängerte Version im Abschnitt **Vorlage** auch die Bedingungen von ACE Music v1 Flash.

## Mit der Partitur arbeiten

**Partitur** in den Songdetails öffnet die Noten im ABC-Format. Ein Klick in den Text kopiert sie. Beim **Anderen Stil** steht die Partitur auch im Formular, dort kannst du sie bearbeiten.

Für deine DAW öffnest du in der Songzeile das Downloadmenü und wählst **MIDI · Partitur**. Gesang, Instrumentalmelodie und Akkorde liegen auf eigenen Spuren. Jede Spur bringt einen General-MIDI-Klang mit: Stimme, Klavier und Streicher. Du kannst ihn in der DAW ändern. Die Datei enthält die geplanten Noten und ist keine Mitschrift der Aufnahme. Beides kann voneinander abweichen.

Eine eigene Partitur fügst du unter **Erweitert → Partitur** ein oder lädst sie mit **ABC-Datei importieren**. Sobald dort Noten stehen, erscheinen zwei Regler nebeneinander:

- **Transponieren** verschiebt das ganze Stück um bis zu zwölf Halbtöne.
- **Gesangsoktave** verschiebt nur die gesungene Melodie um bis zu zwei Oktaven. Die Begleitung bleibt, wo sie ist.

Verwende nur Kompositionen, an denen du die Rechte hast.

![Der Abschnitt Partitur mit ABC-Noten, geöffneter Hilfe und den Reglern Transponieren und Gesangsoktave.](../../../../../assets/screenshots/0.5.0/flash-score-de.webp)

*Entwicklungsstand von 0.5.0 mit Beispieldaten.*

## Mit dem anderen Modell neu aufnehmen (Labs)

**ACE Music v1 Flash** und **YuE2** können dieselbe Partitur lesen. Mit dieser Labs-Funktion nimmst du einen fertigen Song mit dem jeweils anderen Modell neu auf. Schalte sie unter **Einstellungen → Labs → Songs mit dem anderen Modell neu aufnehmen** ein. Sie ist experimentell.

1. Öffne die Details eines fertigen Songs und klicke auf **Mit YuE2 3B neu aufnehmen** oder **Mit ACE Music v1 Flash neu aufnehmen**.
2. Klicke auf **Im Formular vorbereiten**. Die App wählt das andere Modell und füllt Partitur, Liedtext, Stil und Länge aus.
3. Ändere, was du möchtest, und starte die Aufnahme selbst.

**Es entsteht eine neue Aufnahme, keine Umwandlung.** Stimme, Klang und Begleitung sind neu, das Original bleibt unverändert. Eine Aufnahme mit Flash kann länger werden als der Song von YuE2: YuE2 hört an der eingestellten Länge auf, Flash spielt die ganze Partitur. Der neue Song nennt in den Details sein Original und zeigt auch Modell, Lizenz und Bedingungen hinter der Partitur.

### Wann es nicht geht

- **Keine Partitur:** Der Knopf fehlt bei Songs ohne gespeicherte Partitur. Gesungene YuE2-Songs aus Versionen vor 0.6.0 haben nur dann eine Partitur, wenn du sie selbst eingefügt hast.
- **Zu lang oder zu groß:** YuE2 nimmt höchstens 6 Minuten und 16 KiB Partitur an, Flash 10 Minuten und 32 KiB. Die App sagt es vorher und kürzt nichts.
- **Modell fehlt:** Ein Knopf führt dich zur Einrichtung. Läuft das Modell auf deinem Computer nicht, sagt die App das.

## Feinheiten einstellen

Die seltenen Einstellungen stehen unter **Erweitert**. Lässt du sie unverändert, gelten die Vorgaben des Modells. **ⓘ** neben einem Abschnitt blendet Erklärungen ein.

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Kreativität pro Stufe** | Stellt Songplan, Partitur und Musik einzeln ein. Bewegst du danach **Kreativität** oben im Formular, ersetzt der Regler die drei Temperaturen. |
| **Songplan → Eigene Beschreibung** | Ersetzt die Beschreibung, die sich das Modell vor der Musik selbst schreibt. Höchstens 2.048 Zeichen. Mit **Nur dieser Beschreibung folgen** zählt der Prompt oben im Formular für Partitur und Musik nicht mehr. |
| **Klangberechnung → Verfahren** | Bestimmt, wie aus der fertigen Musik Klang wird. Melodie und Text bleiben gleich. **Midpoint** ist die Vorgabe, **AB3** rechnet etwa so genau, **Euler** ungenauer. |
| **Klangberechnung → Überlappung** | Wie viel für einen glatten Übergang doppelt gerechnet wird. Wirkt nur bei Songs über etwa 30 Sekunden. |
| **Klangberechnung → Am Stück rendern** | Rechnet den Klang in einem Durchgang. Dann gibt es keine Live-Vorschau, und lange Songs brauchen mehr Speicher. Gilt für neue Songs, **HQ** rechnet immer so. |
| **Guidance (CFG)** | Nur auf dem Mac. Auf NVIDIA-Karten rechnet Flash ohne CFG, deshalb fehlt der Regler dort. |

Eine **eigene LoRA** fügst du unter **Erweitert → LoRA → Verwalten** hinzu und wählst sie daneben aus. Mehr dazu unter [Eigene LoRA verwenden](../../settings/flash/#eigene-lora-verwenden).

![Das Flash-Formular: Kreativität direkt unter Qualität, darunter unter Erweitert die LoRA-Auswahl mit Verwalten und Stärke.](../../../../../assets/screenshots/0.5.0/flash-form-de.webp)

*Entwicklungsstand von 0.5.0 mit Beispieldaten.*

Ein neues Ende, eine Verlängerung und eine andere Qualität rechnen mit den übrigen Einstellungen des Originals weiter. Eine LoRA muss dafür noch vorhanden sein.

## Vom Handy oder per MCP starten

Handy und KI-Assistent steuern deine laufende App, gerechnet wird weiter auf deinem Rechner. Der Lizenz stimmst du vorher in der Desktop-App zu, über Handy und MCP geht das nicht.

- **[Handy-Zugriff](../../settings/phone/):** Du gibst Idee, Stil, Text oder Instrumental, Länge, Versionen und Seed an. Alles Weitere entscheidet das Modell.
- **[MCP](../../settings/mcp/):** Ein KI-Assistent kann dieselben Flash-Optionen setzen wie das Songformular, etwa Tempo, Tonart, Gesangssprache oder eine eigene Partitur. Sie gehören in das Feld `flash`, [Beispiele stehen in der technischen Anleitung](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md#ace-music-v1-flash). Songs der Engine **Native MLX** kann er auch verlängern.

Per MCP kann der Assistent auch die [Qualität eines fertigen Songs erhöhen](#qualität-nachträglich-erhöhen) und ihn danach [mastern](../../library/mastering/#per-mcp-mastern). [So läuft es ab](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md#song-hochrechnen-und-mastern). Vom Handy aus geht beides nicht.

Eine LoRA für neue Songs wählst du nur in der Desktop-App.
