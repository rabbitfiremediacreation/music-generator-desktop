---
title: Songs mastern
description: Klang, Stereobreite und Lautheit fertiger Songs anpassen und mit dem Original vergleichen.
sidebar:
  order: 4
---

Beim Mastern bekommt ein fertiger Song seinen letzten Schliff: Die App misst ihn und passt Klang, Stereobreite und Lautheit an. Das geht mit allen Songs, die als Audio vorliegen, egal mit welcher Engine sie entstanden sind. Nichts davon läuft von selbst, und das Original bleibt immer erhalten.

## Song mastern

1. Klicke in der Songzeile oder in den Songdetails auf **Mastern**.
2. Wähle ein **Preset**.
3. Prüfe die **Stilrichtung** und ihre **Stilstärke**. Meist passen **Automatisch** und 50 %.
4. Wähle die **Grundlage**: **Stereosumme** oder **Getrennte Spuren**.
5. Prüfe die **Tiefbass-Kontrolle**. Meist passen 50 %.
6. Wähle die Stärke des **Spektralfilters** oder schalte ihn aus.
7. Soll der Song lauter werden, wähle beim **Maximizer** ein Verfahren.
8. Ist der Song für TikTok, schalte die **TikTok-Optimierung** ein.
9. Wähle die **Lautheit**: die des Presets oder ein festes Ziel wie **Streaming**.
10. Spiel den Song ab und hör dir an, was die Regler bewirken. Mehr dazu unter [Live vorhören](#live-vorhören).
11. Klicke auf **Mastern**.

Das Mastering läuft in der [Warteschlange](../queue/). Du kannst das Fenster schließen und weiterarbeiten. Das Fenster zeigt den laufenden Schritt, beim Rechnen des Masters auch den Fortschritt in Prozent. Mit **Abbrechen** im Fenster oder in der Auftragsqueue stoppst du es. Ist es fertig, spielt der Song automatisch den Master. In der Songzeile steht dann **✓ Master** statt **Mastern**. Ein Klick darauf öffnet dasselbe Fenster.

## Live vorhören

Du hörst Änderungen, während der Song läuft, ohne ihn vorher zu mastern. **Live** ist beim Öffnen des Fensters eingeschaltet:

1. Starte den Song im Player des Fensters. Oder klicke auf **Ausschnitt vorhören**, dann laufen die lautesten 20 Sekunden in Schleife.
2. Ändere Preset, Stilrichtung oder Regler. Du hörst es sofort.
3. Wechsle unter **Hörfassung** zwischen **Original** und **Master**. Der Song läuft an derselben Stelle weiter.
4. Klicke auf **Lautheit angleichen**, wenn dich eine Fassung nur durch ihre Lautstärke überzeugt. Die App senkt dann die lautere beim Vorhören ab. Der Export ändert sich dadurch nicht.
5. Gefällt es dir, klicke auf **Mastern** oder **Neu mastern**. Erst dann entsteht der Master.

Die Anzeige **Master** zeigt rechts und links den Pegel, dazu die Lautheit im Moment (**LUFS-M**) und seit der letzten Änderung am Klang (**LUFS-I**).

**Live ist eine Annäherung.** Tiefbass-Kontrolle und Spektralfilter rechnet die App dabei vereinfacht, dynamischen EQ und Exciter genauso wie im Master, und die endgültige Lautheit steht erst nach dem Mastern fest. Für einen genaueren Vergleich schalte **Live** aus und klicke auf **Ausschnitt vorhören**. Die App berechnet die Stelle dann mit denselben Schritten wie den Master, und beide Fassungen klingen gleich laut. Nur Lautheitsziel und Limiter kommen erst im Master dazu.

Mit getrennten Spuren hörst du bis zur ersten Trennung die Stereosumme. Das Vorhören selbst trennt nichts.

## Welches Preset?

| Preset | Richtung |
| --- | --- |
| **Ausgewogen** | Rundet Klang, Breite und Lautheit unauffällig ab |
| **Druckvoll** | Mehr Bass, dichter und lauter, kräftigere Anschläge |
| **Warm** | Mehr tiefe Mitten, weichere Höhen und Anschläge |
| **Klar** | Aufgeräumte Mitten, mehr Details |

Ein Preset ist ein Ziel und kein fester Effekt. Die App korrigiert nur, was davon abweicht, und das nur in Grenzen. Je nach Song fällt der Unterschied deshalb größer oder kleiner aus. Probier ruhig mehrere aus.

## Stilrichtung

Jede Stilrichtung hat eine eigene Zielkurve für die Klangbalance, also dafür, wie viel Bass, Mitten und Höhen ein fertiger Mix dieser Richtung ungefähr hat. Die App misst den Song und vergleicht ihn mit dieser Kurve. Das Preset bleibt der Klangcharakter darüber.

| Stilrichtung | Zielkurve im Vergleich zu Neutral |
| --- | --- |
| **Neutral** | Passt zu jedem Song, die Presets sind darauf abgestimmt |
| **Pop** | Etwas mehr Bass, hellere Präsenz und mehr Luft |
| **Elektronisch/Club** | Deutlich mehr Tiefbass, etwas mehr Luft |
| **Rock** | Weniger Tiefbass, Höhen etwa wie Neutral |
| **Hip-Hop** | Am meisten Bass, dunklere Höhen |
| **Akustisch** | Weniger Tiefbass, natürliche Höhen |

**Automatisch** liest zuerst den Stil des Songs, dann den Prompt, dann die Beschreibung, und nimmt die Stilrichtung, die dort zuerst genannt ist, etwa „Trip-Hop“ oder „Deutschpunk“. Verneinte Angaben wie „ohne Rock“ zählen nicht. Findet die App keine, nimmt sie **Neutral**. In Klammern steht, was sie erkannt hat. Passt das nicht, wähle die Stilrichtung selbst.

Die **Stilstärke** legt fest, wie weit die Stilrichtung über die Grenzen des Presets hinausgehen darf. Bei 0 % wirkt sie nur innerhalb dieser Grenzen: Mit **Ausgewogen** bleibt der Bass der Stereosumme dann unberührt, und Präsenz und Luft werden nie abgesenkt. Je höher die Stärke, desto weiter darf der Stil den Song in seine Richtung ziehen, bei 100 % bis zu 3 dB je Band, aber nie weiter als bis zu seiner Kurve. So bekommt ein Hip-Hop-Song mit zu wenig Bass auch mit **Ausgewogen** mehr Bass, und dunkle Stilrichtungen dürfen Präsenz und Luft zurücknehmen. Ein Song, der schon zur Kurve passt, bleibt bei jeder Stärke unverändert. **Neutral** nutzt die Stilstärke nicht und klingt wie bisher.

Mehr Bass bringen auch **Druckvoll** und **Warm** und, mit getrennten Spuren, der Vorschlag für das Schlagzeug. Die Bassspur behält ihren Klang und wird nur verdichtet.

## Eigene Kurven

Gefällt dir die Klangbalance bestimmter Songs, berechnest du daraus eine eigene Zielkurve:

1. Klicke im Fenster **Mastern** neben **Stilrichtung** auf **+**. Das öffnet **Eigene Kurven**.
2. Gib der Kurve einen Namen.
3. Hake Songs aus der Bibliothek an oder wähle mit **Dateien hinzufügen …** Aufnahmen von deinem Rechner. Beides lässt sich mischen, bis zu 20 Songs.
4. Klicke auf **Kurve berechnen**. **Berechnung abbrechen** stoppt die Messung.

Die neue Kurve steht dann bei der **Stilrichtung** und ist gleich ausgewählt. Mehrere Songs zählen gleich viel, egal wie laut oder lang sie sind. Stilstärke und Grenzen gelten wie bei jeder Stilrichtung: Dein Song nähert sich der Kurve an, wird aber nicht verbogen.

Ab Version 0.6.0 merkt sich eine neue Kurve auch, wie breit ihre Songs klingen. Sie trägt dann den Zusatz **mit Breite**, und der Master zielt auf diese Breite statt auf die des Presets. Die App verbreitert dabei nur: Ist dein Song schon breiter, bleibt er so. Ältere Kurven behalten die Breite des Presets. Berechne sie neu, wenn du die Breite nutzen möchtest.

Gespeichert werden nur Kurve und Breite auf deinem Gerät, nicht die Songs und nicht, woher sie stammen. Im selben Fenster kannst du Kurven umbenennen und löschen. Fertige und wartende Master behalten ihre Kurve auch danach. Für einen neuen Master mit einer gelöschten Kurve wählst du eine andere.

Möglich sind WAV, MP3, FLAC, M4A und Ogg Vorbis bis 250 MB und 30 Minuten. FLAC, M4A und Ogg gehen bis etwa 11 Minuten.

Nimm vollständige Songs in guter Qualität, mit vollen Höhen und in normaler Lautstärke. Endet auch nur einer davon unter 17 kHz, wie viele MP3s mit 128 kbit/s, lässt der Master Präsenz und Luft deines Songs unverändert. Dasselbe gilt für sehr leise Aufnahmen, deren Höhen im Rauschen liegen.

## Tiefbass-Kontrolle

Dröhnt der Bass oder sind einzelne tiefe Töne viel lauter als andere, gleicht die **Tiefbass-Kontrolle** das aus. Sie vergleicht alles unter etwa 120 Hz mit der Zielkurve der Stilrichtung oder deiner eigenen Kurve und senkt nur, was deutlich darüber liegt, bei 100 % um höchstens 6 dB. Einen Song mit passendem oder wenig Tiefbass lässt sie, wie er ist. Der Anschlag der Kick bleibt erhalten.

- Mit **Getrennte Spuren** wirkt sie nur auf den Bass, mit **Stereosumme** auf Bass und Kick zusammen.
- Bei 0 % ist sie aus.
- Fehlen deiner eigenen Kurve tiefe Töne, die dein Song hat, greift sie nicht ein.
- Hattest du den Song schon vor dieser Funktion gemastert, steht sie auf 0 %, denn dein Master entstand ohne sie. Stell sie höher, wenn du sie beim nächsten Mal nutzen möchtest.

Den Unterschied hörst du am besten mit Kopfhörern oder großen Lautsprechern. Kleine Lautsprecher geben so tiefe Töne kaum wieder.

## Stereosumme oder getrennte Spuren?

- **Stereosumme** bearbeitet den Song als Ganzes. Das geht schneller und braucht kein weiteres Modell.
- **Getrennte Spuren** zerlegt den Song vorher und bearbeitet Gesang, Schlagzeug, Bass und übrige Begleitung einzeln. Der erste Durchlauf dauert länger. Für weitere Versuche am selben Song verwendet die App die Spuren wieder.

Für getrennte Spuren brauchst du das Trennmodell **HTDemucs** mit vier Spuren. Ist es installiert, sind getrennte Spuren beim ersten Mal vorausgewählt. Fehlt es, führt **Trennmodelle verwalten** direkt zur Installation. Auf einem Mac mit Apple-Chip genügt dafür ab Version 0.6.0 die Engine **audio.cpp**, ohne PyTorch. Wie du es einrichtest, steht unter [Song in Spuren trennen](../../stems/separate/#einmal-einrichten).

Hast du die Aufnahme schon mit HTDemucs in vier Spuren getrennt, verwendet die App diese Spuren. Eine Trenn-Engine muss dafür nicht mehr installiert sein.

Scheitert die Trennung, mastert die App den Song in Stereo und weist im Ergebnis darauf hin.

Die Spuren belegen etwa 85 MB pro Songminute. Die App behält sie nur für den zuletzt so gemasterten Song und löscht sie auch, wenn du den Master entfernst oder den Song endgültig löschst.

### Mix anpassen

Unter **Mix anpassen** hat jede Spur einen eigenen Kanal: Gesang, Schlagzeug, Bass und übrige Begleitung. Bei Instrumentals fehlt der Gesang. Mit **Stereosumme** sind die Kanäle inaktiv.

- **Lautstärke:** Der Fader macht die Spur um bis zu 3 dB leiser oder lauter. Für größere Änderungen nimm den [Mixer](../../stems/mixer/).
- **Kompression**, **Tiefen**, **Mitten** und **Höhen:** Die App misst die Spuren und schlägt Werte passend zu Preset und Stilrichtung vor. Sehr dynamische Spuren werden etwas verdichtet, dumpfe oder dröhnende etwas entzerrt. Was schon passt, bleibt unverändert.
- **Details:** Hier findest du Schwelle, Attack, Release und die Frequenzen.

Beim Schlagzeug stellst du außerdem **Anschlag** und **Ausklang** ein, jeweils um bis zu 4 dB lauter oder 6 dB leiser. Mehr Anschlag lässt Kick und Snare härter einsetzen, weniger macht sie weicher. Weniger Ausklang macht die Schläge kürzer und trockener, mehr lässt sie länger nachklingen. Das wirkt gleich, ob ein Schlag laut oder leise ist. Mit **Druckvoll** schlägt die App bei Schlagzeug, das wenig heraussticht, etwas mehr Anschlag und etwas weniger Ausklang vor, mit **Warm** bei sehr spitzem Schlagzeug das Gegenteil. Den ganzen Song formt die App mit diesen beiden Presets ebenfalls ein wenig, dafür gibt es keinen eigenen Regler.

**Vorschlag wiederherstellen** setzt eine Spur zurück. Der Master merkt sich deine Werte, beim nächsten Öffnen stehen sie wieder da.

Vorschläge gibt es, sobald der Song getrennte Spuren hat. Ein fertiges Spurprojekt derselben Aufnahme reicht, wenn es mit HTDemucs in vier Spuren getrennt ist. Sonst mastere den Song zuerst einmal mit getrennten Spuren. Der erste Master verwendet die Vorschläge, danach kannst du feinjustieren.

Die Regler sind bewusst begrenzt. In jeder getrennten Spur klingt ein wenig von den anderen Spuren mit, und kräftige Eingriffe würden das hörbar machen.

## Spektralfilter

Der Filter senkt dröhnende Töne, schmale Resonanzen und scharfe Höhen nur dort ab, wo sie hervorstechen. Zur Wahl stehen **Aus**, **Sanft** und **Stark**. Kick und Tiefbass fasst er nicht gezielt an.

Mit getrennten Spuren dämpft **Stark** außerdem scharfe S- und Zischlaute im Gesang. Eine Stimme ohne solche Zischlaute bleibt dabei praktisch unverändert.

## Exciter

Klingt ein Song dumpf, gibt ihm der **Exciter** neue Obertöne. Ein EQ kann nur Höhen anheben, die schon da sind. Der Exciter erzeugt sie aus dem Bereich von 2,5 bis 8 kHz.

Bei 0 % ist er aus, das ist die Voreinstellung. Bei 50 % werden die Höhen von 9 bis 16 kHz etwa 4 dB lauter, bei 100 % etwa 8 dB. Zu viel klingt scharf oder metallisch. Er passt nicht zu jedem Song, deshalb schlägt die App ihn nicht vor. Beginne mit wenig und vergleiche mit dem Original.

## Dynamischer EQ

Der **dynamische EQ** senkt einen Bereich nur, solange er zu laut wird, etwa scharfen Gesang an lauten Stellen. Er hebt nie an und ist aus, solange kein Band gesetzt ist. Du findest ihn unter **Erweitert**.

1. Wähle mit getrennten Spuren unter **Wirkt auf** den ganzen Song oder eine Spur. Mit der Stereosumme gilt er immer für den ganzen Song.
2. Klicke auf **Band hinzufügen**. Je Auswahl sind bis zu drei Bänder möglich.
3. Stelle die Frequenz und die **Güte (Breite)** ein. Ein niedriger Wert erfasst einen breiten Bereich, ein hoher einen schmalen.
4. Senke die **Schwelle zur Lautheit**, bis das Band an den störenden Stellen eingreift.
5. Begrenze mit **Höchste Absenkung**, wie viel es wegnimmt, höchstens 6 dB.

Vorschläge macht die App dafür nicht. Höre live mit, während du einstellst.

## Maximizer

Der Maximizer macht den Master bis zu 3 dB lauter. Voreingestellt ist **Aus**, dann bleibt es bei der Lautheit des Presets. Mit einem [Lautheitsziel](#lautheit) entscheidet er nur noch, wie die Spitzen behandelt werden. Die drei Verfahren gehen unterschiedlich mit lauten Spitzen um:

| Verfahren | Was mit Spitzen passiert |
| --- | --- |
| **Adaptiv** | Senkt den Pegel kurz ab und gibt nach einer einzelnen Spitze sofort wieder nach |
| **Soft-Clip** | Rundet kurze Spitzen ab, statt alles darum herum abzusenken. Dabei kommen Obertöne hinzu. Mit dem Ziel **Laut** klingt das hörbar gesättigt, was als Stilmittel dienen kann |
| **Mehrband** | Senkt nur den Bereich ab, der die Spitze verursacht, etwa die Kick |

Lauter ist nicht automatisch besser. Beim fertigen Master klingen Original und Master in der App gleich laut. Den Lautheitsgewinn hörst du deshalb in der exportierten Datei und annähernd auch live, solange **Lautheit angleichen** aus ist.

## Lautheit

Voreingestellt ist **Preset**: Der Master bekommt die Lautheit des Presets, mit Maximizer bis zu 3 dB mehr. Müsste der Limiter dafür zu stark arbeiten, bleibt er leiser. Die übrigen Ziele trifft die App auf 0,5 LU genau, solange die Begrenzung dafür nicht über 12 dB steigt:

| Ziel | Lautheit | Spitzen höchstens | Wofür |
| --- | --- | --- | --- |
| **Streaming** | −14 LUFS | −1 dBTP | Spotify und ähnliche Dienste |
| **Apple Music** | −16 LUFS | −1 dBTP | Apple Music mit Sound Check. Ein Richtwert, Apple nennt für Musik keine offizielle Zahl |
| **Laut** | −9 LUFS | −2 dBTP | Ein dichter, lauter Master, etwa für Club und Pop |

Dafür darf der Limiter deutlich arbeiten. Das Ergebnis nennt die erreichte Lautheit, die höchste Spitze und die geschätzte **Begrenzung**: um wie viele dB die lautesten Stellen und einzelne Spitzen abgesenkt wurden. Liegt sie über 8 dB, bei einzelnen Spitzen über 15 dB, warnt die App, dass man das als Verzerrung oder Pumpen hören kann. Schafft sie das Ziel auch mit 12 dB Begrenzung nicht, bleibt der Master leiser, und das Ergebnis sagt es dir. Wähle dann ein leiseres Ziel oder probier **Soft-Clip**, das bei gleicher Lautheit meist weniger begrenzen muss.

## TikTok-Optimierung

TikTok komprimiert hochgeladene Videos noch einmal. Dabei können Becken, Hall und breite Höhen metallisch klingen, auch wenn dein eigenes Video sauber klingt. Die **TikTok-Optimierung** lässt weg, was darunter am meisten leidet. Sie ist zunächst aus.

Beim Einschalten ist **Höhen in Mono** gewählt, und die **Lautheit** wechselt auf **Streaming**. Beides kannst du danach ändern.

| Stufe | Was passiert | Was es kostet |
| --- | --- | --- |
| **Volles Stereo** | Die App verbreitert den Song nicht und lässt Höhen über 16 kHz weg | Am wenigsten, hilft aber auch am wenigsten |
| **Höhen in Mono** | Zusätzlich liegt alles über etwa 5 kHz in der Mitte. Empfohlen | Becken und Hall klingen schmaler |
| **Ganz mono** | Der ganze Song ist mono | Das ganze Stereobild, hilft dafür am meisten |

Das kann den metallischen Klang mildern, versprechen lässt es sich nicht. Die Werte sind Richtwerte der App und keine Vorgabe von TikTok. Nimm den Master nur für TikTok und mastere den Song für andere Dienste ohne die Optimierung.

Ein Song hat je Qualitätsstufe nur einen Master. Brauchst du beide Fassungen, [exportiere](../export/) die erste, bevor du neu masterst.

## Eigener VST3-Effekt (Labs)

Auf Macs mit Apple-Chip und unter Windows x64 kannst du einen eigenen VST3-Effekt in den Master einbauen. **Das ist experimentell:** Geprüft ist es bisher nur mit Beispiel-Plug-ins, noch mit keinem gekauften, und unter Windows nur in automatischen Tests.

1. Schalte unter **Einstellungen → Labs** die **VST3-Effekte in Mastering und Mixer** ein und speichere.
2. Klicke im Fenster **Mastern** beim **VST3-Effekt** auf **Nach Effekten suchen**. Die App durchsucht die üblichen Plug-in-Ordner und lädt dabei jedes VST3-Plug-in kurz.
3. Wähle einen Effekt und klicke auf **Fenster öffnen**.
4. Spiel den Song oder den Ausschnitt ab und stell den Effekt ein. Du hörst ihn live.
5. Klicke auf **Mastern**.

Hat der Song schon einen Effekt aus einem früheren Master, lädt die App ihn erst, wenn du auf **Live aktivieren** klickst. Steht dort **VST3 zu langsam · Bypass**, kommt das Plug-in beim Vorhören nicht hinterher und du hörst den Mix kurz ohne den Effekt.

Der Effekt arbeitet nach der Klangformung und vor Lautheit und Limiter. Der Master ist damit immer stereo, und Nachklang über das Songende hinaus fällt weg. Fehlt das Plug-in später oder stürzt es ab, bricht das Mastering mit einer Meldung ab und der alte Master bleibt.

Einzelnen Spuren gibst du einen Effekt [im Mixer](../../stems/mixer/#eigener-vst3-effekt-je-spur-labs). Möglich ist ein Effekt pro Master, mit Stereo-Eingang und Stereo-Ausgang. Instrumente gehen nicht. Was die App nicht laden konnte, steht unter **Nicht nutzbare Plug-ins**. Mit **Erneut prüfen** versucht sie es noch einmal, etwa wenn das Plug-in auf eine Lizenz wartet.

:::caution
Plug-ins sind fremder Code und laufen ohne Sandbox in einem eigenen Prozess. Nutze nur Plug-ins, denen du vertraust.
:::

## Mit dem Original vergleichen

Ist der Master fertig, wechselst du in den Songdetails unter **Hörfassung** zwischen **Original** und **Master**. Der Player spielt ohne Pause an derselben Stelle weiter.

In der App klingen beide gleich laut. So vergleichst du den Klang und nicht die Lautstärke.

Die gewählte Fassung gilt auch für den [Export](../export/), das ZIP und den [Handy-Zugriff](../../settings/phone/), dort in voller Lautheit. Das betrifft auch **Ohne Umwandlung** im Downloadmenü. Möchtest du das unbearbeitete Original speichern, stell vorher in den Songdetails die **Hörfassung** auf **Original**. Die Wahl im Fenster **Mastern** gilt nur fürs Vorhören und ändert den Export nicht.

Spurtrennung, Remix, Verlängern und Audioanalyse arbeiten immer mit dem Original.

## Spektralfilter und Maximizer im Mixer

Beides gibt es auch im [Mixer](../../stems/mixer/), wenn du einen Song lieber Spur für Spur bearbeitest.

### Eine einzelne Spur filtern

1. Wähle im Menü **⋯** der Spur **Spektralfilter**.
2. Wähle die **Stärke**: **Sanft** oder **Stark**.
3. Klicke auf **Auswahl probehören** und vergleiche **Vorher** und **Nachher**.
4. Klicke auf **Ganze Spur bearbeiten**.

Soll der Filter nur an einer Stelle wirken, wähle unter **Anwenden auf** den **Ausschnitt** und markiere ihn. Die App legt eine Ersatzspur an. Mit **⋯ → Rohspur wiederherstellen** kommst du zum Original zurück.

Auf einzelnen Spuren senkt der Filter nur schmale Resonanzen und scharfe Höhen ab, keine dröhnenden Töne. Dröhnt der Bass, nimm den [dynamischen EQ](../../stems/repair/).

### Den ganzen Mix lauter machen

Wähle am **Master** ein Verfahren: **Adaptiv**, **Soft-Clip** oder **Mehrband**. Mit **MAX** hebst du den Mix um bis zu 12 dB an. Ein zweiter Klick auf das Verfahren schaltet den Maximizer wieder aus.

Er arbeitet hinter dem Masterfader, gilt für Wiedergabe und Mixexport und wird mit der Mischung gespeichert. Anders als beim Mastern hörst du den Lautheitsgewinn hier sofort. Beginne deshalb mit wenig.

## Per MCP mastern

Auch ein KI-Assistent kann deine Songs [per MCP](../../settings/mcp/) mastern, mit denselben Einstellungen wie im Fenster. Er kann außerdem zwischen Original und Master wechseln. Bevor er einen Master entfernt, ist eine Bestätigung nötig. Einen VST3-Effekt kannst nur du in der App wählen, ein Master per MCP entsteht immer ohne.

Nenne ihm am besten Preset und Grundlage, zum Beispiel: *Mastere den Song mit getrennten Spuren und dem Preset Warm.* Die Stilrichtung erkennt die App auch hier selbst, du kannst sie aber nennen, ebenso Stilstärke und Tiefbass-Kontrolle. Sag dazu, wenn der Song für TikTok ist, dann kann er die **TikTok-Optimierung** nutzen. Auch Exciter, dynamischen EQ, Kompressor und EQ einzelner Spuren und Anschlag und Ausklang des Schlagzeugs kann er einstellen, mit denselben Grenzen wie im Fenster. Liegen schon getrennte Spuren vor, kann er mit den Vorschlägen der App beginnen und nur ändern, was du möchtest. Eigene Kurven berechnet er aus Songs deiner Bibliothek, benennt sie um und löscht sie, wenn du zustimmst. Soll ein Flash-Song auch eine höhere Qualität bekommen, lass ihn zuerst hochrechnen und danach mastern. [Ablauf und Werkzeuge stehen in der technischen Anleitung](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.5.2/docs/mcp.md#song-hochrechnen-und-mastern).

## Neu mastern oder entfernen

Mit **Neu mastern** probierst du andere Einstellungen. Der neue Master ersetzt den alten, sobald er fertig ist. Brichst du ab oder geht etwas schief, bleibt der alte erhalten.

**Master entfernen** unten im Fenster löscht den Master. Der Song spielt dann wieder das Original.

Hat ein Flash-Song mehrere [Qualitätsstufen](../../music/flash/#qualität-nachträglich-erhöhen), gehört ein Master immer nur zu einer davon. Wechselst du die Stufe, masterst du sie bei Bedarf eigens.
