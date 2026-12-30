# Mastering fertiger Songs

**Mastern** in der Bibliothekszeile oder in den Songdetails öffnet den Dialog für einen fertigen Song. Liegt ein Master vor, steht in der Zeile stattdessen ein gefülltes Feld **✓ Master**. Das geht bei jeder Engine mit Audioausgabe. Nichts wird ungefragt gerechnet. Das Original bleibt immer erhalten.

| Einstellung | Wirkung |
| --- | --- |
| [Live](#live-vorhören) | Regler und Original/Master wirken direkt im Player und in der Schleife |
| Preset | Zielwerte für Klangbalance, Dichte, Breite und Lautheit |
| Stilrichtung | Zielkurve der Klangbalance: Automatisch, Neutral, Pop, Elektronisch/Club, Rock, Hip-Hop, Akustisch oder eine [eigene Kurve](#eigene-kurven), die auch die Breite ihrer Songs mitbringt, siehe [Zielkurven](#zielkurven) |
| Stilstärke | Wie weit die Stilrichtung über die Grenzen des Presets hinausgehen darf, 0 bis 100 %, Vorgabe 50 %. Neutral nutzt sie nicht |
| Grundlage | Stereosumme oder getrennte Spuren |
| Mix anpassen | Gesang, Drums, Bass und übrige Begleitung um je −3 bis +3 dB. Nur mit getrennten Spuren, bei Instrumentals ohne Gesang |
| Spuren bearbeiten | Kompressor und EQ je Spur, beim Schlagzeug auch Anschlag und Ausklang, vorgeschlagen und vorhörbar, sobald getrennte Spuren vorliegen, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur) und [Transienten](#transienten) |
| Tiefbass-Kontrolle | Wie stark Töne unter etwa 120 Hz sinken, die über die Zielkurve hinausragen, 0 bis 100 %, Vorgabe 50 %, siehe [Tiefbass](#tiefbass) |
| Spektralfilter | Aus, Sanft oder Stark |
| Erweitert: Dynamischer EQ | Senkt einzelne Bereiche nur, solange sie zu laut werden, bis zu drei Bänder für den Song und je Spur, Vorgabe aus, siehe [Dynamischer EQ](#dynamischer-eq) |
| Erweitert: Transienten | Anschlag und Ausklang aller Schläge im Song um je −6 bis +4 dB, Vorgabe neutral, siehe [Transienten](#transienten) |
| Exciter | Ergänzt neue Obertöne in den Höhen, 0 bis 100 %, Vorgabe aus, siehe [Exciter](#exciter) |
| Maximizer | Aus, Adaptiv, Soft-Clip oder Mehrband. Macht den Master lauter |
| TikTok-Optimierung | Aus, Volles Stereo, Höhen in Mono oder Ganz mono, Vorgabe Aus. Lässt weg, was eine zweite Kodierung metallisch macht, siehe [TikTok-Optimierung](#tiktok-optimierung) |
| Lautheit | Preset, Streaming, Apple Music oder Laut, siehe [Lautheitsziele](#lautheitsziele) |
| Fade-out | Lässt das Ende über 0,5 bis 15 Sekunden verklingen, Vorgabe aus, siehe [Fade-out](#fade-out) |
| VST3-Effekt | Ein eigenes Plug-in, nur auf Macs mit Apple Silicon und unter Windows x64, mit dem Schalter unter **Einstellungen → Labs**, siehe [VST3-Effekt](#vst3-effekt) |

Während der Arbeit zeigt der Dialog den laufenden Schritt, beim Rechnen des Masters auch den Fortschritt in Prozent.

In der Bibliothek wechselt **Original / Master** die Fassung an derselben Stelle, ohne Pause und ohne Neustart. In der App klingen beide gleich laut, damit der Klang entscheidet und nicht die Lautheit. Export, ZIP und Telefonzugriff liefern die gewählte Fassung in voller Lautheit. Stems, Remix, Verlängern und Analyse verwenden immer das Original.

Ein neuer Versuch ersetzt den vorherigen Master, sobald er fertig ist. Schlägt er fehl oder wird er abgebrochen, bleibt der alte Master in Gebrauch. Nach dem Vorhören spielt der Player wieder die in der Bibliothek gewählte Fassung. **Master entfernen** löscht ihn. Jede Qualitätsstufe eines Songs hat ihre eigene Originaldatei und damit ihren eigenen Master.

Agenten mastern mit denselben Einstellungen und Prüfungen [über MCP](mcp.md#song-hochrechnen-und-mastern).

## Presets

Ein Preset beschreibt ein Ziel. Die App misst den Song und korrigiert nur, was davon abweicht, und nur bis zur angegebenen Grenze. Ein Song, der schon passt, bleibt unverändert.

| Preset | Bass | Tiefmitten | Präsenz | Luft | Breite | Verdichtung | Lautheit |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Ausgewogen | – | bis −1,5 dB | bis +3 dB | bis +2 dB | bis +5 dB | 1,8:1 | −14 LUFS |
| Druckvoll | bis +3,5 dB | bis −2 dB | bis +3 dB | bis +2 dB | bis +5 dB | 2,5:1 | −11,5 LUFS |
| Warm | bis +1,5 dB | bis +2,5 dB | bis −3 dB | bis −3 dB | bis +5 dB | 1,5:1 | −14 LUFS |
| Klar | – | bis −3 dB | bis +4 dB | bis +3 dB | bis +5 dB | 1,5:1 | −14 LUFS |

Mit der Lautheit **Preset** ist dieser Wert eine Obergrenze. Würde der Limiter die Spitzen zu stark drücken, bleibt der Master leiser. Die übrigen [Lautheitsziele](#lautheitsziele) trifft die App auf 0,5 LU, solange die Begrenzung dafür nicht über 12 dB steigt. Alle Werte stehen in `src-tauri/src/mastering/preset.rs`.

Ein fünftes Preset „Club“ gab es nur im Entwurf. Bei gleicher Lautheit war es auf basslastigen Songs kaum von Druckvoll zu unterscheiden, deshalb ging es darin auf.

Die Zielwerte der Klangbalance gelten für die neutrale Zielkurve. Eine andere Stilrichtung verschiebt sie, siehe [Zielkurven](#zielkurven). Die Breite zielt auf ein Seitensignal 7,5 dB unter der Mitte, mit einer [eigenen Kurve](#eigene-kurven) auf die Breite ihrer Songs.

## Zielkurven

Eine Zielkurve beschreibt die Klangbalance, der ein Master folgt: den Pegel jedes Terzbands von 31 Hz bis 16 kHz relativ zur Songmitte (500 bis 2500 Hz). Gezählt wird die Leistung je Oktave, rosa Rauschen liegt also überall bei 0 dB. Das geglättete Langzeitspektrum eines Songs hat dieselbe Form (`Curve` in `curve.rs`). Jede gemessene Kurve kann deshalb ebenso als Ziel dienen wie die gerechneten Kurven der Stilrichtungen.

**Herkunft und Lizenz:** Alle Kurven sind eigene Rechnungen dieses Projekts aus drei Parametern je Stilrichtung und stehen unter der Lizenz des Projekts. Sie übernehmen keine Kurven oder Daten aus kommerziellen Produkten und keine fremden Datensätze. Die Parameter stehen in `src-tauri/src/mastering/style.rs`, die Begründung in der Tabelle unten. Messungen an Songs der Bibliothek dienten nur der Prüfung auf Plausibilität, siehe unten. Abgeleitet ist keine Kurve daraus.

```text
Pegel(f) = Neigung × max(0, log2(f / 2 kHz)) + Bass / (1 + (f / 120 Hz)²) + Luft / (1 + (8 kHz / f)²)
```

Danach verschiebt die App die Kurve, bis die Songmitte bei 0 dB liegt. Bis 2 kHz folgt sie rosa Rauschen, darüber fällt sie um die Neigung je Oktave, denn viele fertige Mixe fallen zu den Höhen hin steiler ab als rosa Rauschen, wie stark, hängt vom Stil ab. Bass und Luft sind sanfte Kuhschwänze, die bei 120 Hz und 8 kHz halb wirken.

| Stilrichtung | Neigung | Bass | Luft | Bass, Tiefmitten, Präsenz, Luft | Begründung |
| --- | --- | --- | --- | --- | --- |
| Neutral | −2,5 dB/Okt. | +2 dB | – | +1,4 / +0,2 / −3,7 / −6,7 dB | Ausgangspunkt, auf den die Presets abgestimmt sind. So gewählt, dass die Ziele von „Ausgewogen“ zu ihr passen: Ein Song genau auf der Kurve seiner Stilrichtung bleibt damit unverändert |
| Pop | −2 dB/Okt. | +3 dB | +1 dB | +2,1 / +0,4 / −2,7 / −4,7 dB | Stimme und Glanz stehen vorn: hellere Präsenz, mehr Luft, etwas mehr Fundament |
| Elektronisch/Club | −2,5 dB/Okt. | +5 dB | +1 dB | +3,6 / +0,6 / −3,5 / −6,0 dB | Kick und Sub tragen den Track, Hi-Hats brauchen etwas Luft |
| Rock | −2 dB/Okt. | +1 dB | −2 dB | +0,8 / +0,2 / −3,6 / −6,7 dB | Gitarren und Stimme tragen die Präsenz, deshalb fällt die Kurve flacher. Weniger Luft gleicht das in den obersten Höhen aus, damit verzerrte Becken nicht zischeln. Weniger Tiefbass als Pop und Club |
| Hip-Hop | −3 dB/Okt. | +6 dB | −0,5 dB | +4,3 / +0,8 / −4,6 / −8,4 dB | Bass und Kick bestimmen den Beat, die Höhen bleiben dunkler und wärmer |
| Akustisch | −2,5 dB/Okt. | – | +0,5 dB | 0,0 / 0,0 / −3,5 / −6,3 dB | Natürliche Instrumente ohne Sub-Bass, leicht offene Höhen |

Die vier Werte sind der Pegel der Kurve in den Bereichen, die die App korrigiert (40 bis 120 Hz, 160 bis 500 Hz, 4 bis 8 kHz, 9 bis 16 kHz), gemittelt als Leistung über die Terzbänder, deren Mitte darin liegt (`Curve::level`).

**Plausibilität:** Gemessen mit `target_curves_of_real_songs` an 41 Songs der Bibliothek, länger als eine Minute, je Beschreibung einer, Stil automatisch erkannt. Ein fast stiller Ambient-Song blieb außen vor. Median der vier Bereiche in der bisherigen Messung, in Klammern die Kurve:

| Erkannt | Songs | Bass | Tiefmitten | Präsenz | Luft |
| --- | --- | --- | --- | --- | --- |
| Pop | 3 | +4,7 (+2,1) | +0,1 (+0,4) | −5,3 (−2,7) | −5,9 (−4,7) |
| Elektronisch/Club | 4 | +5,3 (+3,6) | +1,8 (+0,6) | −5,1 (−3,5) | −7,0 (−6,0) |
| Rock | 11 | +1,2 (+0,8) | +0,8 (+0,2) | −6,2 (−3,6) | −10,1 (−6,7) |
| Hip-Hop | 16 | +7,2 (+4,3) | +3,6 (+0,8) | −6,2 (−4,6) | −7,2 (−8,4) |
| Akustisch | 2 | +3,0 (0,0) | +5,1 (0,0) | −5,3 (−3,5) | −9,7 (−6,3) |
| Neutral | 4 | +3,6 (+1,4) | +2,5 (+0,2) | −9,8 (−3,7) | −13,0 (−6,7) |

Die Reihenfolge im Bass stimmt: Hip-Hop vor Club und Pop, Rock am wenigsten. Die erzeugten Songs sind meist dumpfer und in den Tiefmitten voller als die Kurven, die Master heben deshalb eher Präsenz und Luft an und senken die Tiefmitten, wie „Ausgewogen“ es schon bisher tut. Die Streuung innerhalb eines Stils ist groß, Trip-Hop reicht im Bass von +2,5 bis +14 dB. Für Akustisch gab es nur zwei Songs, einer davon Country mit Techno.

**Stilrichtung und Preset** (`goal.rs`): **Neutral** bleibt genau wie vor den Zielkurven, mit derselben Messung, denselben Zielen und denselben Grenzen. Master mit Neutral sind bei jeder Stilstärke bitgleich zu denen ohne Zielkurven. Jede andere Stilrichtung misst die vier Bereiche auf dem geglätteten Spektrum, genauso wie ihre Kurve, und verschiebt das Ziel des Presets um den Abstand ihrer Kurve zur neutralen (Tabelle). Innerhalb der Grenzen des Presets korrigiert die App wie bisher zu diesem Ziel. Das Ziel ist also die Stilkurve plus der Charakter des Presets.

| Stilrichtung | Bass | Tiefmitten | Präsenz | Luft |
| --- | --- | --- | --- | --- |
| Neutral | – | – | – | – |
| Pop | +0,7 dB | +0,1 dB | +1,0 dB | +2,0 dB |
| Elektronisch/Club | +2,1 dB | +0,4 dB | +0,2 dB | +0,6 dB |
| Rock | −0,7 dB | −0,1 dB | +0,1 dB | – |
| Hip-Hop | +2,9 dB | +0,5 dB | −0,9 dB | −1,7 dB |
| Akustisch | −1,4 dB | −0,3 dB | +0,2 dB | +0,4 dB |

**Stilstärke** (`style_amount`, 0 bis 100 %, Vorgabe 50 %): Darüber hinaus bekommt die Stilrichtung einen eigenen Spielraum jenseits der Grenzen des Presets. Er geht nur in die Richtung ihrer Verschiebung, höchstens so weit wie die Verschiebung selbst und wie 3 dB mal Stilstärke, und nie über die Kurve hinaus. Was die Filter schon in diese Richtung tun, zählt mit: der Schritt des Presets und bei der Luft auch der Kuhschwanz der Präsenz. Ein Song auf seiner Kurve bleibt so bei jeder Stärke unverändert, mit „Ausgewogen“ bekommt er gar keine Korrektur. Die Luft ergänzt nur, was der Kuhschwanz der Präsenz schon gibt. Mit einer Stilrichtung behält sie deshalb auch einen Rest unter 0,3 dB. Sonst würden die Höhen insgesamt springen, sobald die Präsenz ab 0,3 dB korrigiert wird, und eine dunklere Stilrichtung könnte sie bei höherer Stärke heller machen. An einem gemessenen Song sind das höchstens Zehntel Dezibel, weil die Messung bis 0,2 dB genau ist. Bei 0 % wirkt die Stilrichtung nur innerhalb der Grenzen des Presets. Beispiel: Ein Song mit dem Bass der neutralen Kurve bekommt als Hip-Hop mit „Ausgewogen“ bei 0 % keinen Bass dazu, bei 50 % 1,5 dB und bei 100 % 2,9 dB, und seine Präsenz sinkt um 0,9 dB. Bei 100 % begrenzt meist die Verschiebung selbst, die höchstens 2,9 dB beträgt (Hip-Hop im Bass). Ein Maximum über 3 dB würde also nichts ändern.

Dieselbe Regel gilt für die getrennten Spuren (`Goal::track`), jedes Band nach seinem Messwert. Eine einzelne Spur hat keine eigene Stilkurve, deshalb endet der Schritt dort am verschobenen Ziel der Spur. Bänder, die das Preset bewusst ausschaltet, bleiben aus, etwa alle Bänder der Bassspur und die Tiefen von Gesang und Begleitung, denn sie würden vor allem anheben, was aus anderen Spuren hineinklingt. Mit einer Stilrichtung rundet die App die Vorschläge zur Null hin auf Zehntel, damit sie den Spielraum nie überschreiten. Die Vorschläge bleiben in den Grenzen der Regler (−6 bis +3 dB) und beginnen auf der Kurve der Stilrichtung, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur). Vorhören und Master nutzen denselben Weg. Den Zielpegel des Bassbereichs liefert `curve.level(Measure::Bass.range())`.

**Messung** (`profile/tone.rs`): Die App summiert die Leistung aller FFT-Frames des ganzen Songs (2048 Samples, Hann-Fenster) und fasst sie in Terzbänder zusammen. Jeder Bin zählt mit dem Anteil seiner Breite, der im Band liegt, so bekommen auch die schmalen Bänder im Bass ihren Anteil. Bänder ohne Signal oder oberhalb der halben Abtastrate fehlen. Das Ergebnis ist `Profile::spectrum`, `Curve::deviation` gibt die Abweichung von einem Ziel je Band. Ziel- und Neutralkurve zählen nur die Bänder, die die Messung hat (`Curve::within`). Bei 22,05 kHz Abtastrate reicht die Luft deshalb nur bis zum 10-kHz-Band, bei 16 kHz fehlt sie ganz, dann verschiebt die Stilrichtung dort nichts.

Ein synthetisches Signal genau auf einer Stilkurve misst die App in den vier Bereichen auf 0,2 dB genau, bei 44,1 und bei 48 kHz. Die beiden untersten Bänder (31 und 40 Hz) liest sie 1,5 bis 4 dB zu niedrig, weil 2048 Samples dort zu grob auflösen. Im Bassbereich mittelt sich das weitgehend heraus.

**Warum Neutral anders misst:** Bisher misst die App die vier Bereiche direkt aus ganzen Bins in festen Grenzen, die Kurve aus Terzbändern mit anteiligen Bins. Beide Messungen weichen voneinander ab, je nach Song und Abtastrate. An den 41 Songs (siehe Plausibilität) las die Kurve die Tiefmitten im Median 1,1 dB niedriger (−3,0 bis +0,3 dB), die Luft 0,7 dB niedriger, Bass und Präsenz im Median gleich, im Einzelfall bis 1,6 dB anders. Mit der alten Messung bekäme ein Song genau auf seiner Kurve Korrekturen, mit Pop und „Ausgewogen“ etwa −0,8 dB in den Tiefmitten. Für Neutral bleibt sie trotzdem, damit Master ohne Stilrichtung bleiben, wie sie sind. Wer von Neutral zu einer Stilrichtung wechselt, hört deshalb auch diesen Messunterschied, meist etwas weniger Absenkung der Tiefmitten. Neutral auf die Kurvenmessung umzustellen, wäre ein eigener Schritt mit eigenem Hörvergleich.

**Erkennung** (`style/detection.rs`): „Automatisch“ liest Stil, Prompt und Caption des Songs einzeln in dieser Reihenfolge und nimmt das erste Feld, das ein Genre nennt. Felder werden nie zusammengesetzt, Stil „dance“ und Prompt „pop vocals“ ergeben also Elektronisch und nicht „dance pop“. Die App liest in Kleinbuchstaben und mit Leerzeichen statt Satz- und Bindezeichen, „Hip-Hop“ und „hip hop“ lesen sich also gleich. Es gewinnt die Stilrichtung, deren Genre im Feld zuerst genannt ist, an derselben Stelle das längere („electro pop“ ist Pop, „hardcore techno“ Elektronisch). Genres zählen nur als ganze Wörter, „rapped“ ist kein Rap. In Chinesisch und Japanisch, die keine Leerzeichen zwischen Wörtern kennen, zählt jede Fundstelle. Komma, Semikolon, Punkt, Doppelpunkt, Ausrufe- und Fragezeichen, Zeilenumbruch und ihre chinesischen und japanischen Formen (，、。；：！？) trennen Satzteile. Eine Verneinung reicht nie über ihren Satzteil hinaus, „no dance, pop“ ist also Pop. Bindestriche trennen nicht, „Elektro-Pop“ bleibt ein Genre. Genres, die direkt aufeinander folgen, bilden ein zusammengesetztes Genre. Eine Verneinung davor oder dahinter hebt es ganz auf, „no electro pop“ und „no rap rock“ zählen also gar nicht, ebenso „没有电子流行“ und „エレクトロポップなし“. Verneinungen davor sind no, not, non, without, ohne, kein, keine, keinen, nicht, sans, pas de, sin, senza, sem, bez, без, не, нет, немає, 没有, 不要, 无, 非. Dahinter stehen free, yok, olmadan, なし, 無し, 抜き. „no rock, acoustic folk“ ist also Akustisch, „ohne Rock, nur Pop“ ist Pop, „no rock“ allein Neutral. Findet die App kein Genre, nimmt sie Neutral, zum Beispiel für „ambient“.

| Stilrichtung | Genres, Auswahl |
| --- | --- |
| Pop | pop, synthpop, electro pop, dance pop, k-pop, Schlager, поп, ポップ, 流行 |
| Elektronisch/Club | electronic, electro, edm, techno, house, trance, dubstep, drum and bass, hardtekk, gabber, club, dance, rave, synthwave, elektronisch, electrónica, электроника, テクノ, 电子 |
| Rock | rock, punk, Deutschpunk, metal, grunge, hardcore, ska, emo, рок, панк, ロック, 摇滚 |
| Hip-Hop | hip hop, rap, trap, boom bap, trip hop, drill, grime, lo-fi, хип-хоп, рэп, ヒップホップ, 嘻哈, 说唱 |
| Akustisch | acoustic, unplugged, folk, singer-songwriter, country, classical, orchestral, chamber, akustisch, Volksmusik, Klassik, Kammermusik, Liedermacher, Streichmusik, acústico, акустика, アコースティック, 民谣 |

Die vollständige Liste steht in `style/detection.rs`. Sie deckt die zwölf Sprachen der App ab. Meist bleiben Genres auch dort englisch, eigene Wörter gibt es vor allem für „elektronisch“ und „akustisch“.

**Speichern:** `options.style_amount` hält die Stilstärke, gespeicherte Master und Aufträge ohne sie laden mit 50 %. `options.style` fehlt für „Automatisch“. Der Auftrag setzt den erkannten Stil ein (`Options::for_song`), `result.options.style` nennt also immer die verwendete Stilrichtung. Der Dialog öffnet die Wahl des letzten Masters wieder, „Automatisch“ zeigt den erkannten Stil in Klammern (Befehl `master_style`). Gespeicherte Master und Aufträge ohne `style` laden als „Automatisch“.

### Eigene Kurven

Statt einer Stilrichtung kann ein Master einer Kurve folgen, die aus 1 bis 20 Songs berechnet ist, aus der Bibliothek, aus eigenen Dateien oder gemischt (`own_curves/`). Preset, Stilstärke und Grenzen wirken wie bei einer Stilrichtung.

- **Messung:** `render::measure`, dieselbe Funktion, die auch einen Song vor dem Mastern misst. Bibliothekssongs zählen mit ihrem Original, nicht mit dem Master. Anders als bei den Stilrichtungen überlappen sich die Fenster zu 75 % (`Even` in `profile/tone.rs`), für die Kurve und für den Song, der ihr folgt. Ohne Überlappung zählt ein kurzer Schlag je nach Lage mehr oder weniger: Dieselbe Aufnahme lag 20 ms später bis zu 6,5 dB neben ihrer eigenen Kurve, mit überlappenden Fenstern sind es unter 0,2 dB. Eine Überlappung von 50 % genügt nicht, dort blieben bis zu 0,8 dB. Die Fenster liegen ganz im Song, denn Stille am Rand ergäbe eine harte Kante, die wie Höhen aussieht. Bei 14 Sekunden Signal und gleicher Abtastrate macht die Lage der Schläge in allen vier Bereichen weniger als 0,4 dB aus. Zwischen 44,1 und 48 kHz bleibt es dabei, gegen 96 kHz im Bass bis 1,5 dB und in den Tiefmitten bis 1,2 dB, weil 2048 Samples dort gröber auflösen. Der Test in `low_end/own_curve.rs` nutzt 8 Sekunden. Dort sind es bei gleicher Abtastrate bis 0,37 dB, zwischen 44,1 und 48 kHz bis 0,47 dB und gegen 96 kHz bis 0,89 dB im Tiefbass und 1,60 dB im Bass des EQ. Stilrichtungen und Neutral behalten die bisherige Messung, auf die sie abgestimmt sind.
- **Mittelung** (`Curve::mean`): Jede Songkurve liegt mit ihrer Songmitte bei 0 dB und ist über die Songlänge gemittelt. Der Mittelwert in Dezibel je Terzband gibt deshalb jedem Song dasselbe Gewicht, egal wie laut oder lang er ist. Ein Mittel der Leistung würde dagegen dem Song mit dem stärksten Band folgen.
- **Breite** (`Options::side`): Die Kurve merkt sich auch, wie laut das Seitensignal ihrer Songs gegenüber der Mitte ist. Dieser Wert ersetzt das Ziel des Presets, alle Grenzen bleiben: höchstens +5 dB, nur oberhalb von 250 Hz, und auch die breitesten Stellen behalten mehr Mitte als Seite. Die App verbreitert nur. Ist die Referenz schmaler als der Song, etwa in Mono, bleibt die Breite des Songs. Die Stilstärke wirkt nicht darauf, und die [TikTok-Optimierung](#tiktok-optimierung) schaltet das Verbreitern wie sonst ab.
  - **Mehrere Songs:** Es zählt der Median, bei gerader Anzahl die Mitte der beiden mittleren Werte. Das Seitensignal einer Monoaufnahme liegt beliebig weit unter der Mitte, ein Mittelwert würde deshalb schon durch einen solchen Song unbrauchbar. Mono zählt als −60 dB.
  - **Getrennte Spuren:** Mit einem Preset verbreitert die App die Begleitung zusätzlich, um der Stimme Raum zu geben. Folgt der Master der Breite einer Referenz, entfällt dieser Schritt. Das Ziel gilt für den ganzen Song, und beides zusammen ginge darüber hinaus.
  - **Mono-Verträglichkeit:** Die Stufe ändert nur das Seitensignal, die Klangbalance in Mono bleibt gleich. Weil breitere Songs bei gleicher Lautheit weniger Mitte enthalten, wird der Master in Mono etwas leiser, bei vier gemessenen Songs um höchstens 0,5 dB.
  - **Ältere Kurven** kennen keine Breite und behalten das Ziel des Presets. Der Dialog zeigt „mit Breite“ nur bei Kurven, die sie mitbringen. Weil die App die Songs nicht aufbewahrt, muss man eine ältere Kurve dafür neu berechnen.
- **Fehlende Bänder:** Ein Band zählt nur, wenn alle Songs es enthalten. Aus den übrigen Songs allein gemittelt, könnte es gegenüber den Nachbarbändern springen. Als fehlend gilt auch, was mehr als 60 dB unter der Songmitte liegt, etwa oberhalb der Grenze eines MP3 oder nach einem Hochrechnen der Abtastrate. `Goal::own` vergleicht Ziel, neutrale Kurve und Song nur in gemeinsamen Bändern und bezieht alle drei auf dieselben Bänder der Songmitte. Die Entzerrung lässt einen Song deshalb mit seiner eigenen Kurve und „Ausgewogen“ unverändert. Fehlt der Kurve ein ganzer Bereich, bleibt er im Master unverändert. Ein Filter wirkt dabei nur, wenn die Kurve alle Bänder des Songs kennt, die er verändert (`FILTERED`), denn beide Filter für die Höhen heben alles bis nach oben an. Auf ein unbekanntes Band wirken die übrigen Filter dadurch mit höchstens 0,5 dB, in den Höhen unter 0,1 dB. Oberhalb der Songmitte zählt ein Band nur, wenn der Song bis zu seinem oberen Rand reicht. Wo ein Song endet, erkennt `profile/cutoff.rs` ab 10 kHz an der Kante selbst: Der Pegel fällt dort steil um mehr als 12 dB unter das Achtel einer Oktave davor und unter den Median der ganzen Oktave davor und kommt darüber nicht wieder. Unterhalb von 10 kHz ist ein steiler Abfall Musik, etwa das Ende eines lauten Instruments. Als Ende zählt die Kante, auch wenn darüber noch ein leiser Ton liegt. Endet eine Referenz unter 17 kHz, etwa ein MP3 mit 128 kbit/s oder eine Datei mit 32 kHz, bleiben Präsenz und Luft des Songs deshalb unverändert, auch wenn nur einer von mehreren Songs so früh endet. Ab 17 kHz (`FULL_RANGE`) gilt sie als vollständig, damit MP3s ab 160 kbit/s nutzbar bleiben. Ihr oberstes Band und alles darüber hebt der Master dann mit an.
- **Rauschen:** Das Rauschen einer 16-Bit-Datei hat einen festen Pegel. Bezogen auf die Songmitte einer leisen Aufnahme sieht es wie laute Höhen aus. Ein Band, das weniger als 10 dB darüber liegt (`CLEARANCE_DB`), gilt deshalb als fehlend. Den Rauschpegel je Band berechnet `profile/tone.rs` aus der Theorie des üblichen Dithers. Verglichen wird der absolute Pegel, für jeden Song einzeln und vor der Mittelung. Sehr leise Referenzen verlieren dadurch ihre Höhenkorrektur, auch wenn sie echte Höhen haben. Besteht die ganze Songmitte aus Rauschen, scheitert die Berechnung mit `master_curve_silent`.
- **Grenzen der Erkennung:** Sehr leise oder ungewöhnliche Referenzen können falsch erkannt werden, etwa eine, die knapp unter 17 kHz endet. Die Korrektur bleibt innerhalb der Grenzen von Preset und Stilstärke, die auch für jede Stilrichtung gelten. Empfohlen sind vollständige Songs in guter Qualität.
- **Keine gemeinsame Mitte:** Haben die Songs keine gemeinsamen Bänder in der Songmitte, scheitert die Berechnung mit `master_curve_disjoint`.
- **Speicherung:** Tabelle `master_curves` mit Kennung, Name, Pegeln, Breite (`side`, leer bei älteren Kurven) und Zeitpunkt. Songs, Dateinamen und Pfade stehen nirgends. Namen vergleicht die App Zeichen für Zeichen, in jeder Schrift gleich. Alle Arbeitskopien, auch dekodierte Bibliothekssongs, liegen in einem Arbeitsordner, der nach jedem Song verschwindet.
- **Wiederholbarkeit:** Der Auftrag bekommt beim Einreihen eine Kopie von Pegeln und Breite (`resolve_curve`) und behält sie auch im Ergebnis. Umbenennen und Löschen ändern deshalb weder wartende noch fertige Master. Ein neuer Master, eine Vorschau oder ein Vorschlag mit einer gelöschten Kurve scheitert mit `master_curve_unknown`, eine andere Stilrichtung springt nie ein. Pegel, die Oberfläche oder Agenten mitschicken, ersetzt die App durch die gespeicherten.
- **Grenzen:** 250 MB je Datei, 30 Minuten je Song, WAV, MP3, FLAC, M4A und Ogg Vorbis. FLAC, M4A und Ogg dürfen dekodiert höchstens 128 MB belegen, das sind rund 11 Minuten bei 48 kHz.
- **Dateien** wählt nur der Systemdialog. Die Oberfläche bekommt einen Schlüssel und den Dateinamen, der Pfad bleibt im Arbeitsspeicher, bis die Kurve berechnet, die Datei entfernt oder der Dialog geschlossen ist. Über MCP gibt es nur Bibliothekssongs. Umbenennen und Löschen können auch Agenten, das Löschen nur nach Bestätigung.

Jede Berechnung im Dialog trägt eine wachsende Nummer (`latest_request.rs`, wie beim Vorhören). Ein Abbruch trifft nur seine eigene Berechnung, auch wenn er vor ihr ankommt. Solange die App rechnet, lässt sich kein Master starten, weil die neue Kurve danach ausgewählt ist.

Ein Import der Bibliothek übernimmt die Kurven, soweit ihr Name noch frei ist. Kennung, Name, Anzahl der Bänder, Wertebereich, Songmitte und Breite prüft er vorher. Eine beschädigte Kurve oder eine, deren Name oder Kennung schon vergeben ist, bleibt zurück, die Songs kommen trotzdem. Das Ergebnis nennt die Anzahl (`skipped_curves`). Trägt ein übernommener Master die Kennung einer hiesigen Kurve mit anderen Pegeln, bekommt er eine neue Kennung und gilt als Master mit gelöschter Kurve (`own_curves/transfer.rs`). Der nächste Durchlauf nimmt so nie die fremde Kurve.

## Ablauf

1. **Messen** (`profile.rs`): integrierte Lautheit nach ITU-R BS.1770 (Mono zählt als ein Kanal), True Peak mit achtfachem Oversampling, Pegel der Klangbereiche relativ zur Songmitte (500 bis 2500 Hz), das geglättete Langzeitspektrum in Terzbändern und Anteil des Seitensignals.
2. **Spuren behandeln** (`tracks.rs`, `decision.rs`, nur mit getrennten Spuren): Die Bassspur durchläuft zuerst die Kontrolle des [Tiefbasses](#tiefbass). Danach folgen die Bänder des [dynamischen EQ](#dynamischer-eq), falls gesetzt. Jede Spur bekommt einen EQ und einen Kompressor, das Schlagzeug dahinter die Formung seiner Anschläge, danach Mono-Bass, Raum für die Begleitung (nicht mit der [Breite einer eigenen Kurve](#eigene-kurven)) und den Spektralfilter, bei „Stark“ auf dem Gesang zusätzlich einen De-Esser. Die Werte schlägt die App vor oder der Hörer stellt sie ein, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur).
3. **Gesamtklang** (`plan.rs`): Kontrolle des [Tiefbasses](#tiefbass), sofern nicht schon auf der Bassspur, [dynamischer EQ](#dynamischer-eq) und [Exciter](#exciter), falls gesetzt, Entzerrung zur [Zielkurve](#zielkurven) mit dem Charakter des Presets, Breite oberhalb von 250 Hz bis zum Ziel des Presets oder der [eigenen Kurve](#eigene-kurven), Spektralfilter, langsame Verdichtung, bei Druckvoll und Warm oder mit eigenen Werten die Formung der Schläge ([Transienten](#transienten)). Mit der [TikTok-Optimierung](#tiktok-optimierung) entfällt die Breite, zuletzt folgen ihre Filter.
4. **VST3-Effekt** (`effect.rs`, nur wenn gewählt): Das Plug-in bekommt den ganzen Song, danach misst die App das Ergebnis neu.
5. **Lautheit und Limiter** (`level.rs`, `reach.rs`, `maximizer.rs`, `limiter.rs`): Verstärkung bis zum Ziel, danach ein stereogekoppelter Limiter 0,2 dB unter der Spitzengrenze, also bei −1,2 dBTP oder mit dem Ziel Laut bei −2,2 dBTP. Musik bleibt damit unter −1 bzw. −2 dBTP, siehe [Spitzengrenze](#spitzengrenze).
6. **Fade-out** (`ending.rs`, nur wenn gewählt): Ein weiterer Lesedurchgang blendet das Ende aus, siehe [Fade-out](#fade-out).

Der Master ist eine 24-Bit-WAV mit Abtastrate, Kanalzahl und Länge des Originals, mit VST3-Effekt immer stereo. Verzögerungen der Filter gleicht `chain.rs` aus, Anfang und Länge stimmen auf das Sample. Eine Änderung der Breite wirkt nur auf das Seitensignal, die Monosumme bleibt dabei gleich.

### Getrennte Spuren

Die App summiert nicht die getrennten Spuren, sondern addiert deren Änderungen zum Original:

```text
Ergebnis = Original + Σ (Pegel × bearbeitete Spur − Rohspur)
```

Artefakte der Trennung heben sich so weitgehend auf, und alles oberhalb des Trennbereichs bleibt erhalten. HTDemucs arbeitet mit 44,1 kHz. Die Änderungen werden auf die Abtastrate des Songs umgerechnet, ein Test prüft die Ausrichtung auf das Sample.

`separation.rs` beschafft die Spuren in dieser Reihenfolge:

1. Spuren eines früheren Versuchs an derselben Originaldatei
2. ein vollständiges Spurprojekt mit HTDemucs, dessen Quelle denselben SHA-256-Digest hat
3. eine neue Trennung über die gemeinsame Warteschlange

Vorhandene Spuren prüft die App vorher vollständig auf Format, Länge und Lesbarkeit. Was nicht passt, trennt sie neu. Spuren aus einem Projekt übernimmt sie als feste Verknüpfung oder Kopie, das Projekt darf also jederzeit verschwinden.

Nur der dritte Fall braucht eine Trenn-Engine und das Modell HTDemucs. Als Engine genügt audio.cpp, auf Apple Silicon mit Metal, unter Windows und Linux auf der CPU. Die App lädt kein Modell ungefragt.

- **Vor dem Start:** Fehlt die Trenn-Engine oder das Modell, sucht die App mit denselben Prüfungen wie der Auftrag nach vorhandenen Spuren (`song_tracks::exist`). Gibt es keine vollständigen zur aktuellen Datei, ist die Auswahl im Dialog gesperrt, und das Backend lehnt einen Master mit getrennten Spuren ab. Mit der Stereosumme geht es weiterhin.
- **Während des Auftrags:** Scheitert die Trennung, rechnet der Auftrag mit der Stereosumme weiter. Das Ergebnis nennt diesen Ausweichweg und in `result.fallback` den Grund, etwa wenn die Spuren in der Warteschlange verschwunden sind und die Trenn-Engine fehlt. „Mix anpassen“ wirkt dann nicht. Lässt sich nicht neu trennen, bleiben die aufbewahrten Spuren eines anderen Songs liegen.

**Speicherplatz:** Die Rohspuren liegen in `stems/masters/<Master-ID>` und belegen etwa 85 MB pro Songminute. Verknüpfte Spuren eines Projekts belegen keinen zusätzlichen Platz, halten ihn nach dem Löschen des Projekts aber belegt. Die App behält die Spuren nur für den zuletzt so gemasterten Song. Sie verschwinden, sobald ein anderer Song mit getrennten Spuren gemastert wird, der Master entfernt oder der Song endgültig gelöscht wird. Spurprojekte des Stem-Mixers gehören nicht dazu.

### Kompressor und EQ je Spur

Jede Spur durchläuft einen EQ mit drei Bändern (Tiefen als Kuhschwanz, Mitten als Glocke mit Q 0,7, Höhen als Kuhschwanz) und dahinter einen Kompressor ohne Vorausschau mit weichem Knie von 6 dB. Die Schwelle zählt in dB über der integrierten Lautheit der Spur, so passt derselbe Wert zu leisen und lauten Spuren. Ein zusätzlicher Lesedurchgang (`makeup.rs`) misst die Lautheit vor und nach dem Kompressor und gleicht den Unterschied aus. Der Kompressor verändert also die Dynamik, aber nicht den Anteil der Spur am Mix. Den Pegel regelt weiterhin „Mix anpassen“. Spuren unter −45 LUFS gelten als still. Sie bekommen weder EQ noch Kompressor, auch keine eigenen Werte, „Mix anpassen“ wirkt aber weiterhin.

**Vorschlag** (`proposal.rs`, `track_target.rs`): Die App misst jede Spur mit `profile.rs` und vergleicht sie mit einem Ziel je Spur. Die Tabelle gilt für die neutrale Zielkurve, andere Stilrichtungen verschieben Tiefen, Mitten und Höhen und reichen mit ihrer Stilstärke darüber hinaus, wie unter [Zielkurven](#zielkurven). Jeder Vorschlag misst alle getrennten Spuren neu. Der Dialog fragt ihn deshalb erst ab, wenn der Regler der Stilstärke 300 ms ruht. Bis dahin gilt der Vorschlag als in Messung, und Mastern übernimmt die Stärke sofort. Während einer Messung bleibt der letzte Vorschlag hörbar. Seine Regler sind gesperrt, eigene Werte bleiben einstellbar. Scheitert die Messung, ist die Stereosumme live hörbar. Agenten fragen denselben Vorschlag mit `propose_master` ab, siehe [MCP](mcp.md#song-hochrechnen-und-mastern).

- **EQ:** Jedes Band folgt einem Messwert relativ zur Spurmitte (500 bis 2500 Hz) und korrigiert nur, was vom Ziel abweicht, höchstens um 1,5 dB.
- **Kompressor:** Der Crestfaktor ist der Abstand zwischen üblicher Spitze (99. Perzentil der Spitzen in 10-ms-Fenstern) und Lautheit. Liegt er über dem Ziel, setzt die App die Schwelle um die Tiefe unter den Crestfaktor und wählt das Verhältnis so, dass die übliche Spitze um den Überschuss sinkt, höchstens um die maximale Absenkung. Dichte Spuren bekommen keinen Kompressor (Verhältnis 1:1).

| Spur | Tiefen | Mitten | Höhen | Ziel Crest | Tiefe | Max. Absenkung | Attack / Release |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Gesang | 100 Hz, aus | 300 Hz, Wärme über +2 dB senken | 5 kHz, Präsenz unter −7 dB anheben | 10 dB | 6 dB | 2 dB | 10 / 150 ms |
| Drums | 80 Hz, Bass unter +10 dB anheben | 400 Hz, Wärme über +12 dB senken | 8 kHz, Luft über +8 dB senken | 12 dB | 6 dB | 2 dB | 30 / 120 ms |
| Bass | 60 Hz, aus | 700 Hz, aus | 3 kHz, aus | 8 dB | 4 dB | 2 dB | 15 / 200 ms |
| Übrige | 100 Hz, aus | 300 Hz, aus | 5 kHz, Präsenz unter −14 dB anheben | 12 dB | 6 dB | 1,5 dB | 20 / 250 ms |

Die Ziele stammen aus Messungen an vier getrennten Songs der Bibliothek (`01` bis `04` in den Hörproben):

| Song | Engine | Spuren |
| --- | --- | --- |
| 01 | Flash | HTDemucs aus einem früheren Master |
| 02 und 03 | YuE2 | Stem-Projekt mit HTDemucs 6s, Gitarre, Klavier und Übriges zu „Übrige“ zusammengelegt |
| 04, 30 s | ACE-Step über acestep.cpp | Stem-Projekt mit HTDemucs |

Gesang hatte Crestfaktoren von 10 bis 11,5 dB, Drums 12,5 bis 16 dB, Bass 9,5 bis 12,5 dB, die übrige Begleitung 11,5 bis 14,5 dB. Der EQ greift nur bei deutlichen Ausreißern ein, etwa bei dumpfem Gesang (Präsenz −10 dB) oder dröhnenden Drums. Beim Bass bleibt der Klang unangetastet, denn dort entscheidet der Song über das Fundament.

Die Presets verschieben die Ziele aller Spuren:

| Preset | Tiefen | Mitten | Höhen | Ziel Crest |
| --- | --- | --- | --- | --- |
| Ausgewogen | – | – | – | – |
| Druckvoll | +1 dB | −0,5 dB | – | −2 dB |
| Warm | +0,5 dB | +1 dB | −1 dB | +1 dB |
| Klar | – | −1 dB | +1 dB | – |

`Preset::track(Role, &Curve)` liefert das Ziel einer Spur mit der Zielkurve der Stilrichtung.

**Grenzen** (`track_settings.rs`): Die App rechnet nur die Änderung einer Spur zum Original hinzu. Was aus anderen Spuren in eine Spur hineinklingt, ändert sich deshalb mit. `bleed.rs` misst das: Jeder Frequenzanteil gehört der lautesten Rohspur, und gezählt wird, wie stark die Behandlung einer Spur die Anteile der anderen Spuren verändert, relativ zum Mix. Als Maßstab dient „Mix anpassen“ mit +3 dB, die bisher größte erlaubte Änderung einer Spur. Gemessen an den Songs 01 bis 03, ungünstigster Fall über alle Spuren, positiv heißt stärker als der Maßstab:

| Eingriff | Abstand zum Maßstab |
| --- | --- |
| Vorschläge aller Presets | −11,2 bis −10,5 dB |
| EQ +3 dB in Tiefen / Mitten / Höhen | −3,3 / −2,6 / −7,2 dB |
| EQ +4,5 dB in Tiefen / Mitten / Höhen | +0,8 / +1,6 / −3,1 dB |
| EQ −6 dB in Tiefen / Mitten / Höhen | +0,1 / +0,2 / −4,3 dB |
| Schwelle 0 dB, 2:1 / 4:1 / 8:1 | −3,2 / −0,1 / +1,1 dB |
| Schwelle −6 dB, 4:1 | +4,1 dB |
| „Mix anpassen“ −3 dB | −3,0 dB |

Daraus folgen die Grenzen der Regler: EQ von −6 bis +3 dB, Schwelle 0 bis 20 dB über der Spurlautheit, Verhältnis 1:1 bis 4:1, Attack 1 bis 100 ms, Release 20 bis 1000 ms. Die Frequenzen bleiben in ihrem Bereich (Tiefen 30 bis 500 Hz, Mitten 150 Hz bis 8 kHz, Höhen 1,5 bis 16 kHz). Der Auftrag lehnt Werte außerhalb ab, in der App wie über MCP. Song 04 blieb außen vor, weil darin praktisch nur eine Spur klang und es nichts hineinzuhören gab.

Beim **berechneten Vorhören** mit ausgeschaltetem Live-Modus (`preview.rs`, `excerpt.rs`) berechnet der Dialog die lauteste Stelle von 20 Sekunden mit den aktuellen Werten, ohne Auftrag und ohne die Bibliothek zu berühren. Hörbar sind die Behandlung der Spuren und die Stufen des Gesamtklangs (EQ, Breite, Spektralfilter), deren Werte die App am ganzen Song misst. Lautheitsziel und Limiter fehlen. Die Stufen beginnen mindestens 4 Sekunden vor der Stelle, damit Detektoren und Kompressoren eingeschwungen sind wie im Master. Bei langsamen Kompressoren sind es 16 Release-Zeiten des langsamsten, bei 1000 ms also 16 Sekunden (`warm_up`). Die 150 ms der [Transientenformung](#transienten) zählen dabei mit. Song und Spuren reichen eine Sekunde über die Stelle hinaus, für Spektralfilter und [Exciter](#exciter), die vorausschauen, und für die Umrechnung der Abtastrate. Die Spuren beginnen außerdem auf einem Frame des Spektralfilters, wie ihn der ganze Song hätte. Ein Test vergleicht so einen Ausschnitt Sample für Sample mit derselben Stelle des ganzen Masters vor Lautheit und Limiter. Beide Fassungen klingen gleich laut, weil die lautere abgesenkt wird. Läge danach eine True-Peak-Spitze über −1,2 dBTP, der Grenze des Masters, senkt die App beide gleich weit ab. Das Vorhören folgt der Lautstärke des Players, hält ihn an und weicht, sobald er wieder spielt, sich die Werte ändern oder ein Master beginnt. Die Antwort enthält die Abtastrate als `u32` und danach je Frame Original und Vorschau als vier `f32`, alles Little-Endian. Messungen von Song und Spuren hält `memo.rs` für bis zu 32 Dateien im Speicher. Welche Datei es ist, entscheidet allein der ganze Inhalt: Getrennte Spuren sind oft gleich lang, beginnen gleich still und entstehen fast gleichzeitig. Bei einem Song von 4,7 Minuten dauerte das erste Rechnen eines Ausschnitts 11 Sekunden, jedes weitere 1,6 Sekunden, jeweils ohne die Prüfung der vorhandenen Spuren. Die Spuren misst schon der Vorschlag beim Öffnen von „Spuren bearbeiten“, das erste Vorhören misst danach nur noch den Song. Ein neues Vorhören bricht das vorige im Backend ab, ebenso „Vorhören beenden“. Jede Anfrage trägt dafür eine stetig wachsende Nummer, die mit der Uhrzeit beginnt (`preview_requests.rs`). Das Backend merkt sich die höchste gesehene Nummer und lehnt kleinere ab. Tauri startet den Befehl erst später, ein Abbruch kann also vor ihm ankommen. So rechnet ein bereits abgebrochenes Vorhören nicht doch noch, und ein verspätetes älteres bricht kein neueres ab. Vorschlag und Vorhören setzen vorhandene Spuren voraus (erster und zweiter Weg unter [Getrennte Spuren](#getrennte-spuren)) und starten nie eine Trennung. Der Dialog fragt den Vorschlag bei jedem Öffnen von „Spuren bearbeiten“ neu ab, außerdem sobald ein Master endet oder entfernt wird oder sich die Spurprojekte des Songs ändern, denn Spuren kommen und gehen. Weil ein Master eines anderen Songs die aufbewahrten Spuren verdrängen kann, meldet das Backend jede Änderung daran mit dem Ereignis `master-tracks-changed`: wenn ein Master-Auftrag von der Trennung zum Rechnen wechselt, wenn er endet, scheitert oder abgebrochen wird, und wenn ein Master entfernt wird. Der Dialog fragt dann den Vorschlag neu ab, unabhängig von der Aktualisierung der Bibliothek. Mit der Stereosumme als Grundlage läuft das Vorhören auch ohne getrennte Spuren. Spuren, die der Vorschlag als still auslässt, zeigt er als still an. Gespeicherte Werte für sie bleiben erhalten, wirken aber nicht.

**Speichern:** `options.treatment` des Masters enthält nur die Spuren, die der Hörer verstellt hat, die übrigen folgen dem Vorschlag. `result.treatment` nennt, was jede Spur tatsächlich bekam, auch die Vorschläge. Stille Spuren fehlen darin. Der Dialog öffnet die Werte des letzten Masters wieder. Mit dem Entfernen des Masters verschwinden sie. Ein Auftrag, dessen gespeicherte Werte außerhalb der Grenzen liegen, etwa nach einem Neustart mit einer von Hand geänderten Bibliothek, scheitert, statt sie zu verwenden.

### Spektralfilter

`resonance.rs` senkt schmale Resonanzen und scharfe Höhen nur dort, wo sie aus ihrer Umgebung herausragen. Der Filter hebt nie an, behandelt beide Kanäle gleich und glättet seine Bewegungen über Zeit und Frequenz. Unterhalb von 3 kHz steigt die Schwelle, damit Stimme und Melodie unberührt bleiben. Mit getrennten Spuren arbeitet er auf Gesang und Begleitung, bei den Drums mit halber Stärke.

`booming.rs` ergänzt ihn zwischen 80 und 500 Hz. Die Stufe senkt Töne, die ihre Umgebung anhaltend überragen, also dröhnen. Sie vergleicht neun Bänder im Terzabstand mit der lauteren Seite ihrer Umgebung. Die Oktave darüber zählt dazu, Töne mit kräftigen Obertönen bleiben deshalb unberührt. Unter 200 Hz steigt die Schwelle um 3 dB je Oktave, unterhalb von etwa 80 Hz greift die Stufe nicht ein, das übernimmt die Kontrolle des [Tiefbasses](#tiefbass). So behalten Kick und Bass ihr Fundament. Sie arbeitet nur auf dem Gesamtklang, denn ob ein Ton dröhnt, entscheidet erst der ganze Mix, und der Grundton einer einzelnen Stimme ragt immer heraus.

`deesser.rs` ergänzt „Stark“ auf der getrennten Gesangsspur und dämpft Zischlaute. Der Detektor trennt mit einem Hochpass bei 4,5 kHz die Höhen vom Körper der Stimme. Kommen die Höhen dem Pegel der ganzen Stimme näher als 8 dB, senkt die Stufe um zwei Drittel des Überschusses, höchstens um 6 dB, mit 10 ms Attack und 60 ms Release. Dafür blendet sie stufenlos zu einem festen Höhenregal bei 6 kHz über, das bei voller Absenkung um 6 dB senkt (bei 4 kHz um 0,9 dB, bei 3 kHz um 0,3 dB). Bei jeder festen Mischung aus unbearbeitetem Signal und Regal liegt der Frequenzgang nirgends über 0 dB, die Stufe hebt also keine Frequenz an. Während sich die Mischung bewegt, entstehen nur leise Modulationsprodukte, laut Review um −55 dBc. Ohne Absenkung gibt sie das Signal unverändert aus. Beide Kanäle teilen einen Detektor, die Stufe hat keine Verzögerung. Sie läuft hinter dem Spektralfilter der Spur und nur, wenn der Gesang nicht still ist und der Song nicht als Instrumental gilt (`Song::is_instrumental()`, wie `isInstrumental` im Frontend). In einem Instrumental enthält die Gesangsspur nur Übersprechen der übrigen Instrumente, das der Detektor sonst für Zischlaute halten könnte. Ob ein Song gesungen ist, setzt die App aus dem Song in `Options.instrumental`, Menschen und Agenten setzen es nicht. Bei gesungenen Songs kann helles Übersprechen in der Gesangsspur die Stufe ebenfalls auslösen. Der Detektor unterscheidet Zischlaute nur am Verhältnis der Höhen zur ganzen Spur. „Sanft“, die Stereosumme und der Spektralfilter im Mixer haben keinen De-Esser. Master und Vorhören bauen die Stufen beide über `decision.rs`. Das Ergebnis nennt den De-Esser nicht eigens, wie es auch den Spektralfilter nur als Einstellung führt.

Gemessen mit `deesser_on_real_vocals` an den ganzen Gesangsspuren von vier YuE2-Songs (HTDemucs 6s). „Zischlaute“ ist das 95. Perzentil des Verhältnisses von 5 bis 10 kHz zu 200 Hz bis 4 kHz über alle Frames, in denen die Stimme klingt. Der Median zeigt, ob die Stimme im Ganzen dumpfer wird. Übersprechen ist der Abstand zu „Mix anpassen“ mit +3 dB wie unter [Grenzen](#kompressor-und-eq-je-spur), negativ heißt schwächer:

| Song | Zischlaute vorher → nachher | Frames um > 1 dB gesenkt | Median je Frame | Zischlaute gesamt | Übersprechen |
| --- | --- | --- | --- | --- | --- |
| Echoes of the Night | +6,7 → +4,0 dB | 31 % | 0,0 dB | −1,7 dB | −13,6 dB |
| Würfelwild | −18,6 → −18,6 dB | 0,1 % | 0,0 dB | −0,1 dB | −40,6 dB |
| lo-fi chillout | −10,1 → −10,6 dB | 3,5 % | 0,0 dB | −0,8 dB | −31,3 dB |
| Lo-fi beats in the night | +2,0 → +0,9 dB | 12 % | 0,0 dB | −1,6 dB | −20,3 dB |

Der De-Esser greift also vor allem bei deutlichen Zischlauten ein, ganz ohne Wirkung bleibt er aber auch bei Songs mit wenig Zischlauten nicht. Im Hörtest zu #528 klang „Echoes of the Night“ mit der ersten Fassung klar besser, die Zischlaute um 2,2 statt 2,7 dB senkte. Zwei Instrumentals blieben außen vor, ihre Gesangsspur ist still. Ein Song von vier Minuten braucht im Debug-Build etwa eine Sekunde.

### Dynamischer EQ

`dynamic_eq.rs` senkt einen Bereich nur, solange er lauter ist als seine Schwelle, etwa scharfen Gesang an lauten Stellen oder einzelne dröhnende Töne. Er hebt nie an. Der Dialog zeigt ihn unter **Erweitert**. Ohne Bänder ist er aus, dann baut die App die Stufe gar nicht ein.

**Regler:** Je Kanal gibt es bis zu drei Bänder, für den ganzen Song und mit getrennten Spuren auch für Gesang, Schlagzeug, Bass und Begleitung.

| Regler | Bereich | Bedeutung |
| --- | --- | --- |
| Frequenz | 100 Hz bis 12 kHz | Mitte des Bereichs |
| Güte (Breite) | 0,5 bis 4 | 1 umfasst etwa 1,4 Oktaven, 4 etwa ein Drittel einer Oktave |
| Schwelle zur Lautheit | −40 bis +12 dB | Spitzenpegel des Bereichs, ab dem das Band senkt, bezogen auf die Lautheit des Songs oder der Spur |
| Höchste Absenkung | 0 bis 6 dB | Mehr nimmt das Band nie weg. 6 dB ist auch die Grenze des EQ je Spur |

**Verfahren:** Die Stufe nutzt das dynamische Band des Stem-Mixers (`stems/dsp/dynamic_eq.rs`). Ein Bandpass hört den Bereich, 65 % des Überschusses über der Schwelle zieht die Stufe vom Signal ab, mit 8 ms Attack und 100 ms Release. Beide Kanäle teilen einen Detektor, das Stereobild bleibt also stehen. Die Stufe hat keine Verzögerung und lässt das Signal unter der Schwelle bitgleich. Bei einem stehenden Ton pendelt sich der Detektor etwa 1 dB unter dessen Spitze ein.

Einen automatischen Vorschlag gibt es nicht: Im Versuch mit drei Songs senkte er scharfen Gesang im Mittel um höchstens 0,4 dB, ein Band von Hand um bis zu 2,4 dB.

**Abgrenzung:** Die Stufen teilen sich die Arbeit so:

- Der [Spektralfilter](#spektralfilter) vergleicht einen Ton mit seinen Nachbarfrequenzen. Der dynamische EQ vergleicht einen Bereich mit seinem eigenen üblichen Pegel über die Zeit. Er läuft davor, der Filter sieht also schon das abgesenkte Signal.
- Zischlaute über 4,5 kHz gehören dem De-Esser auf der Gesangsspur. Ein Band darüber auf dem Gesang senkt sie zusätzlich.
- Unter 100 Hz arbeitet nur die Kontrolle des [Tiefbasses](#tiefbass).
- [Transienten](#transienten) und [Maximizer](#maximizer) ändern Anschläge und Spitzen des ganzen Signals, nicht einzelne Bereiche.

**Speichern:** `options.dynamic_eq` enthält die Bänder und fehlt, solange keines gesetzt ist. Bestehende Master und wartende Aufträge laden ohne ihn und klingen wie zuvor.

### Exciter

`exciter.rs` erzeugt aus dem Bereich von 2,5 bis 8 kHz neue Obertöne und mischt sie über 5 kHz dazu. Ein EQ kann nur Höhen anheben, die der Song schon hat. Der Exciter füllt auch Stellen, an denen dort wenig ist. Der Dialog zeigt ihn als eigene Karte unter dem Spektralfilter. Bei 0 % steht dort **Aus**, dann baut die App die Stufe gar nicht ein.

**Regler:** Es gibt nur die Stärke. Sie gibt an, um wie viel die Luft von 9 bis 16 kHz steigt: etwa 4 dB bei 50 %, etwa 8 dB bei 100 %. Wie viel Oberton dafür nötig ist, rechnet die App aus dem gemessenen Spektrum des Songs aus. In 21 Songs traf diese Rechnung 4 dB auf etwa 1 dB genau. Liegt die Luft mehr als 20 dB unter der Quelle oder fehlt sie ganz, rechnet die App mit 20 dB. Der Song bekommt dann mehr als die genannten Werte, sonst bliebe die Stufe dort unhörbar.

**Verfahren:**

1. Ein Bandpass nimmt den Bereich von 2,5 bis 8 kHz heraus, je Kanal für sich.
2. Die Stufe teilt ihn durch seinen Pegel über etwa 50 ms. Leise und laute Stellen bekommen so denselben Anteil Obertöne.
3. Eine sanfte, leicht unsymmetrische Kennlinie (`tanh`) verzerrt das Signal bei achtfacher Abtastrate. Ohne Überabtastung lägen Spiegelfrequenzen bis −21 dB neben den Obertönen.
4. Der Anteil, der noch dem Eingang entspricht, wird abgezogen. Der Rest bekommt den ursprünglichen Pegel zurück und geht durch einen Bandpass von etwa 5,5 bis 19 kHz.

Der Song selbst läuft unverändert durch, nur verzögert um etwa 32 ms, die die App im Master wieder abzieht.

**Reihenfolge:** Der Exciter läuft nach dem [dynamischen EQ](#dynamischer-eq) und vor der Entzerrung.

- Hinter dem dynamischen EQ entstehen aus gerade abgesenkter Schärfe keine neuen Obertöne.
- Vor der Entzerrung gilt die Messung des Songs, aus der die App die Stärke rechnet. EQ, Breite, Verdichtung, TikTok-Optimierung und Limiter behandeln die Obertöne wie den übrigen Song. „Höhen in Mono“ macht sie also mono, und der True Peak bleibt eingehalten.
- Der [Spektralfilter](#spektralfilter) kommt danach, nimmt die Obertöne aber nicht wieder weg: Bei vier Songs, zwei einzelnen Gesangsspuren und stehenden Tönen lag die Anhebung mit „Stark“ höchstens 0,2 dB unter der ohne Filter. Mit getrennten Spuren arbeitet er ohnehin vorher, auf den einzelnen Spuren.

**Grenzen:** Klingen mehrere Töne zugleich, entstehen auch Mischtöne, die zu keinem der Töne gehören. In synthetischen Akkorden waren es 49 bis 82 % der erzeugten Energie, bei einer einzelnen Stimme keine. Bei hoher Stärke kann das metallisch klingen. Die Stufe ist deshalb nie Teil eines Presets, und die App schlägt sie nicht vor. Im Hörtest gefiel sie, aber nicht bei jedem Song.

**Speichern:** `options.exciter` enthält die Stärke und fehlt, solange der Exciter aus ist. Bestehende Master und wartende Aufträge laden ohne ihn und klingen wie zuvor.

### Tiefbass

`low_end.rs` gleicht Töne unter etwa 120 Hz aus, die über die [Zielkurve](#zielkurven) der Stilrichtung hinausragen. Die Stufe senkt nur, sie hebt nie an. Fehlenden Tiefbass ergänzt sie nicht.

**Messung** (`profile/low.rs`): 2048 Samples lösen den Tiefbass zu grob auf. Die App rechnet ihn deshalb auf etwa 3 kHz Abtastrate herunter, dieselbe FFT hat dort Bins von 1,5 Hz. Einzeltöne bei 31, 40, 50, 80 und 120 Hz liest sie so auf 0,5 dB genau. Die Fenster überlappen sich zu 75 %, auch am Anfang und Ende. Jedes Sample zählt damit gleich viel, egal wo ein Schlag liegt: Bei 70, 88 und 128 BPM, vier Versätzen und 44,1, 48 und 96 kHz weichen die Werte um weniger als 0,4 dB voneinander ab. Die Songmitte dazu misst die App ebenso überlappend. Verglichen werden die sieben Terzbänder von 31 bis 125 Hz, bei Song und Kurve gleich. Das ist etwas weiter als der Bassbereich der Entzerrung (40 bis 120 Hz), damit auch ein Sub um 40 Hz zählt. Neutral nutzt hier ebenfalls seine Zielkurve. Die Messungen für Presets und Stilrichtungen bleiben unverändert.

**Eigene Kurven** (`excess` in `low_end.rs`): Eine [eigene Kurve](#eigene-kurven) stammt aus einer Messung mit 2048 Samples, die Bänder bei 31 und 40 Hz zu niedrig liest. Den Abstand zu ihr nimmt die App deshalb aus derselben Messung des Songs, der Fehler hebt sich damit auf. Ein Song mit viel Sub liegt so nicht scheinbar über seiner eigenen Kurve. Detektor und Pegel der Schwelle bleiben fein gemessen. Je nach Lage der Schläge und Abtastrate (44,1, 48 und 96 kHz) schwankt der Abstand im Test um weniger als 1 dB, die Toleranz von 3 dB fängt das auf. Einzelne laute Noten darf die Stufe auch dann senken, wenn der Song selbst die Kurve liefert. Unverändert bleibt er nur bei gleichmäßigem Bass. Kennt die Kurve zwischen 31 und 125 Hz nicht jedes Band, das der Song enthält, greift die Stufe nicht ein.

**Schwelle:** Sie liegt 3 dB über dem Pegel, den die Zielkurve für den ganzen Song vorgibt. So viel ragen einzelne Töne und Schläge auch in einem ausgewogenen Song heraus. Was darüber liegt, sinkt um den Überschuss mal Regler, höchstens um 6 dB mal Regler. Klingt die Songmitte (500 bis 2500 Hz) in einem Abschnitt lauter als sonst, steigt die Schwelle um denselben Betrag. Ein Refrain mit gleicher Balance behält deshalb seinen Bass. Ist die Mitte leiser, sinkt die Schwelle nicht: Bass oder Kick allein dürfen so laut bleiben wie im übrigen Song. Umgekehrt entgeht der Stufe ein dröhnender Ton in einer leisen Strophe, solange er absolut nicht lauter ist als das Ziel. Den Verlauf der Songmitte misst die App vorab am ganzen Original, in Schritten von 100 ms. Daraus bildet sie die mittlere Leistung über gleitende Fenster von vier Sekunden, deren Ränder weich ausblenden (Hann). Regelmäßige Schläge mitteln sich darin weg, sonst würde ein gehaltener Bass im Takt oder langsam gegen das Raster pumpen. Für jeden Schritt zählt das lauteste Fenster, das ihn enthält. Ein lauter Abschnitt ab vier Sekunden hebt die Schwelle deshalb bis an seine Ränder voll an. Die Folge: In den Sekunden vor und nach einem lauten Abschnitt und rund um einen einzelnen sehr lauten Schlag greift die Stufe seltener ein, im Zweifel senkt sie also zu wenig. Kürzere Abschnitte heben die Schwelle nicht um ihren vollen Betrag, bei zwei Sekunden fehlt knapp 1 dB, bei einer etwa 3 dB. Die Bassspur bekommt ihn also aus dem ganzen Mix, und Vorhören und Master lesen dieselben Werte.

**Detektor:** Er misst die Leistung unterhalb von 120 Hz über 25 ms, also eine Periode bei 40 Hz. Von dort steigt sein Pegel langsam (300 ms) und fällt schnell (3 ms). Daraus folgt:

- Der Anschlag einer Kick ist vorbei, bevor die Absenkung greift. Im Test mit sehr lauten Schlägen verlor er 1,1 dB, der Ausklang 3,9 dB.
- Nach einem lauten Ton erholt sich die Stufe in etwa 50 ms. Im Test verliert ein passender gehaltener Ton nach einem 8 dB zu lauten in den ersten 100 ms höchstens 1,2 dB bei 100 %, danach nichts mehr. Eine passende Kick nach 50 ms Lücke behält ihren Pegel auf 1 dB. Bekannte Grenze: Schließt eine ausklingende Kick lückenlos an den lauten Ton an, kann der Detektor beide nicht unterscheiden. Sie verlor im Review bis zu 2 dB.
- Stehende Töne von 31 bis 80 Hz verzerrt sie nicht, ihre dritte Harmonische bleibt mehr als 52 dB unter dem Ton.
- Kein gehaltener Ton landet unter der Zielkurve, auch nicht bei 100 %. Songs mit wenig Tiefbass bleiben, wie sie sind.
- Passt der Tiefbass, gibt die Stufe das Signal bitgleich weiter. Bei 0 % wird sie gar nicht eingebaut.

**Filter:** Wie der De-Esser blendet die Stufe zu einem festen Kuhschwanz über (−6 dB, Mitte bei 110 Hz). Bei keiner festen Mischung hebt er eine Frequenz an, ab 300 Hz ändert er bei halber Mischung weniger als 0,5 dB. Beide Kanäle teilen eine Verstärkung, das Verhältnis von Mitte und Seite und damit die Mono-Kompatibilität bleibt gleich. Die Stufe hat keine Verzögerung.

**Wo sie wirkt:** Mit getrennten Spuren nur auf der Bassspur, vor deren EQ und Kompressor, sonst als erste Stufe der Summe, nie an beiden Stellen. Schwelle und Songmitte stammen in beiden Fällen vom ganzen Song. Ist vor allem die Kick zu laut, bleibt die Bassspur deshalb unberührt und wird nicht für die Kick ausgedünnt. Dafür greift die Stufe mit getrennten Spuren seltener. `makeup.rs` misst den Kompressor hinter ihr, hebt die Absenkung also nicht wieder auf. Senkt die Entzerrung der Summe den Bass ohnehin, steigt die Schwelle um denselben Betrag, damit nicht beide dasselbe korrigieren. `booming.rs` arbeitet danach ab 80 Hz auf dem schon ausgeglichenen Signal.

**Gemessen** mit `low_end_of_real_songs` an elf Songs, Preset Ausgewogen, Regler 100 %. „Pegel“ ist der Tiefbass relativ zur Songmitte. Die Absenkung nennt den Wert, den 5 % der Zeit überschreiten, und den höchsten. Der Median liegt bei allen Songs bei 0 dB, die Stufe greift also nur an einzelnen Stellen. Bei 50 % halbiert sie sich:

| Song | Stilrichtung | Pegel (Kurve) | Absenkung der Summe | Absenkung der Bassspur |
| --- | --- | --- | --- | --- |
| Regen malt die Scheiben blau | Elektronisch | +2,9 (+3,7) dB | 0 / 0 dB |  |
| Fenster auf | Neutral | −0,9 (+1,5) dB | 0 / 1,3 dB |  |
| Raus aus den Federn | Neutral | +2,2 (+1,5) dB | 0 / 2,5 dB |  |
| Aprikosenhimmel | Neutral | +5,3 (+1,5) dB | 1,2 / 5,6 dB |  |
| Dreamy Echoes (Remix), Lo-Fi | Hip-Hop | +7,2 (+4,5) dB | 0,5 / 6,0 dB |  |
| lo-fi dream bap | Hip-Hop | +8,1 (+4,5) dB | 1,3 / 5,6 dB | 0 / 2,2 dB |
| Dreamy Echoes | Akustisch | +7,7 (0,0) dB | 3,6 / 6,0 dB | 2,5 / 4,5 dB |
| Dreamy Echoes, zweite Fassung | Akustisch | +4,2 (0,0) dB | 1,7 / 6,0 dB |  |
| Jazzin' Up | Pop | +8,2 (+2,2) dB | 3,0 / 6,0 dB |  |
| Dreamy Echoes (Remix), Hardtekk | Elektronisch | +8,3 (+3,7) dB | 2,7 / 6,0 dB |  |
| Loopin' in the dark | Elektronisch | +10,9 (+3,7) dB | 3,9 / 6,0 dB |  |

Weil die Lautheit nach der Stufe eingestellt wird, wird der übrige Song dabei etwas lauter.

**Speichern:** `options.low_end` hält den Regler. Gespeicherte Master und Aufträge ohne ihn laden mit 0 %, denn sie entstanden ohne diese Stufe. Ein alter Master behauptet so keine Behandlung, die er nie hatte, und ein wartender Auftrag klingt, wie er bestellt wurde. Der Dialog öffnet wie bei allen Werten die des letzten Masters, bei einem alten also 0 %. Neue Master beginnen bei 50 %, ebenso `master_song` über MCP ohne Angabe. Der Regler ändert die Vorschläge je Spur nicht, er löst deshalb keine neue Messung aus.

### Transienten

`transients.rs` betont oder glättet die Anschläge von Schlagzeug und Instrumenten und den Ausklang danach, unabhängig vom Pegel. Vorbild sind Transient Emphasis und Impact in iZotope Ozone.

**Verfahren:** Der Detektor hört je Sample das lauteste Sample beider Kanäle aus den letzten 20 ms. So bleibt sein Pegel bei stehenden Tönen bis hinab zu 50 Hz ruhig, statt mit der Schwingung zu schwanken. Zwei Bezugspegel folgen ihm. Der erste folgt mit 15 ms in beide Richtungen. Liegt der Pegel über ihm, beginnt ein Schlag, das ist der **Anschlag**. Der zweite steigt sofort und fällt mit 150 ms. Liegt er über dem Pegel, verklingt ein Klang schneller als er, das ist der **Ausklang**. Ein neuer Schlag zieht ihn zum Pegel hinunter, je deutlicher der Schlag über den ersten Bezugspegel steigt, desto weiter: ab 1 dB ein Teil, ab 6 dB ganz. Stille setzt ihn ganz zurück. Die abgetasteten Spitzen stehender Töne und leichtes Tremolo bleiben unter 1 dB, ihr Ausklang endet deshalb nicht plötzlich. Tremolo ab etwa ±2,5 dB bei 6 Hz zählt dagegen als neuer Schlag. Ein leiser Schlag kurz nach einem lauten, etwa eine Ghost Note, bekommt deshalb seinen eigenen Anschlag, statt im Ausklang des lauten zu liegen, und nach Stille beginnt ein Schlag ohne Verstärkung. Ab 6 dB Abstand gilt die volle Stärke, darunter ein Anteil davon. Die Verstärkung ist mit 1 ms geglättet, damit sie nicht knackt. Weil nur Verhältnisse zählen, wirkt die Stufe auf leise und laute Klänge gleich. Unter −120 dBFS zählt nichts als Schlag oder Ausklang, und nach langer Stille ruhen die Detektoren auf null, statt in subnormale Zahlen zu fallen. Beide Kanäle teilen eine Verstärkung. Die Stufe hat keine Verzögerung und lässt die Spuren deshalb auf dem Sample. Der Anschlag wirkt auf die ersten 10 bis 40 ms eines Schlags. Ohne Vorausschau erreicht ihn die Verstärkung erst nach 1 bis 3 ms, der allererste Knack eines Schlags bleibt also fast unverändert.

**Ganzer Song, Preset:** Die Formung ist die letzte Stufe von `plan.rs` vor Lautheit und Limiter, nur die [TikTok-Optimierung](#tiktok-optimierung) kommt noch dazwischen. So glättet kein Kompressor die Schläge wieder. Bei Druckvoll und Warm folgt ihre Stärke dem Crestfaktor des Originals, also der üblichen Spitze über der Lautheit wie unter [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur). Druckvoll hebt den Anschlag eines Songs unter 14 dB um den Abstand an, höchstens um 1,5 dB. Warm senkt ihn über 13 dB um den Abstand, ebenfalls höchstens um 1,5 dB. Ausgewogen und Klar lassen ihn unverändert, ebenso Songs, die ihr Ziel schon erreichen. Den Ausklang des ganzen Songs ändert kein Preset, denn das würde Hall und gehaltene Töne der ganzen Mischung mit verkürzen oder verlängern. Die sechs Songs der Hörprobe hatten Crestfaktoren von 11,9 bis 15,4 dB. Druckvoll hob den Anschlag bei vier von ihnen um 0,8 bis 1,5 dB an, Warm senkte ihn bei zweien um 0,8 und 1,5 dB.

**Ganzer Song, eigene Werte:** Unter **Erweitert** stehen Anschlag und Ausklang für den ganzen Song, je −6 bis +4 dB in Schritten von 0,5 dB. Ab Werk sind beide neutral, dann klingt der Master bitgleich wie ohne die Regler. Eigene Werte addieren sich zu denen des Presets: Anschlag +4 dB ergibt mit Druckvoll bis zu +5,5 dB. Ist das Schlagzeug einer Spurtrennung schon geformt, kommt die Formung des ganzen Songs obendrauf. Ein Hörtest mit fünf Songs verwendete diese Werte. Welcher passt, hing vom Song ab:

| Musik | Anschlag / Ausklang |
| --- | --- |
| Hip-Hop | +3 / 0 dB |
| Trip-Hop | +4 / −0,5 dB |
| Skapunk | +4 / −1 dB |
| Song mit schon flachen Spitzen | +4 / −3 dB |
| Hardtekk | +4 / −6 dB |

Deshalb schlägt die App keinen Wert vor. Ein kürzerer Ausklang macht auch Hall und Pausen leiser und kann abgehackt klingen. Abgeschnittene Spitzen stellt die Formung nicht wieder her. Der [Spektralfilter](#spektralfilter), der [dynamische EQ](#dynamischer-eq) und der De-Esser ändern dagegen einzelne Frequenzbereiche, der [Maximizer](#maximizer) die Lautheit.

**Speichern:** `options.transients` enthält die eigenen Werte für den ganzen Song und fehlt, solange beide neutral sind. Bestehende Master und wartende Aufträge laden ohne sie und klingen wie zuvor.

**Schlagzeug:** Die Formung sitzt hinter dem Kompressor der Drum-Spur. Anschlag und Ausklang reichen je von −6 bis +4 dB. Der Vorschlag folgt dem Crestfaktor der Spur: Druckvoll hebt den Anschlag unter 15 dB, Warm senkt ihn über 13 dB, beide um höchstens 2 dB. Der Ausklang bewegt sich um die Hälfte davon in die Gegenrichtung, denn ein härterer Schlag mit kürzerem Ausklang sticht weiter heraus. Ausgewogen und Klar lassen das Schlagzeug unverändert. Die Drums der sechs Songs hatten Crestfaktoren von 12,7 bis 15,9 dB, Druckvoll schlug dafür 0 bis +2 dB Anschlag vor. Andere Spuren formen keine Transienten. Ein Auftrag mit Werten ungleich 0 für sie scheitert, in der App wie über MCP. Anders als beim Kompressor gleicht `makeup.rs` die Formung nicht aus, mehr Anschlag macht die Drums also etwas lauter.

**Grenzen:** gemessen wie unter [Grenzen](#kompressor-und-eq-je-spur) mit `transients_change_the_other_tracks` an den Drums der sechs Songs, ungünstigster Fall, positiv heißt stärker als „Mix anpassen“ mit +3 dB:

| Formung | Abstand zum Maßstab |
| --- | --- |
| Anschlag +3 / +4 / +5 / +6 dB | −2,6 / +0,4 / +2,9 / +5,0 dB |
| Anschlag −6 dB | −0,9 dB |
| Ausklang +2 / +3 / +4 / +6 dB | −7,0 / −3,0 / ±0,0 / +4,5 dB |
| Ausklang −6 dB | −0,9 dB |
| Anschlag +4 und Ausklang −6 dB | +2,7 dB |

Daraus folgen die Grenzen −6 bis +4 dB. Wie beim EQ gelten sie je Regler. Beide zugleich am Rand liegen darüber, so wie alle Bänder des EQ zugleich an ihren Grenzen.

**Zusammenspiel mit Maximizer und Limiter:** Gemessen mit `masters_for_listening` an ganzen Mastern der sechs Songs, Preset Druckvoll, getrennte Spuren. `B` stammt aus einem Build von `main` ohne Formung, `C` hat den Vorschlag, `D` zusätzlich +4 dB Anschlag auf den Drums mit sonst neutraler Drum-Spur. „Abstand der Schläge“ ist der mittlere Abstand zwischen der Spitze eines Schlags und dem Pegel 100 bis 200 ms danach, über die 10-ms-Fenster der lautesten 20 Sekunden, in denen das Original mehr als 6 dB über die 50 ms davor springt.

Je Zelle Lautheit in LUFS / Abstand der Schläge in dB:

| Song | Original | B | C | D | Laut, Adaptiv: B · C | Laut, Soft-Clip: B · C |
| --- | --- | --- | --- | --- | --- | --- |
| 01 | −18,1 / 21,6 | −15,7 / 20,3 | −15,7 / 20,3 | −17,3 / 24,0 | −12,1 / 13,3 · −12,1 / 13,3 | −11,5 / 12,3 · −11,5 / 12,3 |
| 02 | −17,7 / 15,3 | −12,7 / 12,2 | −12,9 / 12,6 | −14,3 / 14,2 | −9,3 / 7,6 · −9,5 / 7,8 | −9,0 / 6,8 · −9,0 / 6,8 |
| 03 | −15,8 / 11,1 | −12,1 / 11,6 | −12,3 / 11,9 | −12,5 / 12,2 | −9,2 / 7,7 · −9,2 / 7,8 | −9,0 / 7,3 · −9,0 / 7,3 |
| 04 | −15,6 / 14,6 | −12,6 / 13,5 | −12,7 / 13,8 | −14,8 / 16,4 | −9,2 / 9,3 · −9,3 / 9,4 | −9,0 / 8,4 · −9,0 / 8,4 |
| 05 | −14,8 / 11,3 | −12,2 / 11,9 | −13,0 / 13,6 | −13,8 / 14,7 | −9,2 / 9,0 · −9,3 / 9,2 | −9,0 / 8,7 · −8,8 / 8,9 |
| 06 | −16,0 / 13,5 | −12,0 / 12,8 | −12,4 / 13,4 | −12,7 / 13,6 | −9,3 / 10,6 · −9,4 / 10,8 | −8,8 / 9,3 · −8,8 / 9,3 |

Song 01 hat schon spitze Drums und einen hohen Crestfaktor, Druckvoll formt ihn nicht, B und C sind gleich.

Keine Spitze lag über der Grenze: alle Master mit der Lautheit des Presets bei −1,2 dBTP, mit Laut bei −2,2 dBTP oder darunter, auch mit +4 dB Anschlag auf den Drums und Mehrband. `shaped_hits_stay_below_the_peak_limit_of_every_target` prüft das mit +4 dB Anschlag auf übersteuerten Schlägen für jedes Verfahren. Zwei Wechselwirkungen bleiben:

- Mit der Lautheit des Presets hebt die App nur so weit an, wie der Limiter die lautesten Stellen um höchstens das Budget des Presets senken muss. Betonte Anschläge heben diese Stellen an, der Master wird deshalb leiser: mit dem Vorschlag um bis zu 0,8 LU, mit +4 dB auf den Drums um bis zu 2,2 LU. Der Abstand der Schläge wuchs dabei um bis zu 1,7 dB (C) und 3,7 dB (D). In der App klingen Original und Master trotzdem gleich laut.
- Mit Laut nimmt der Limiter die Betonung fast ganz zurück, der Abstand der Schläge wuchs durch den Vorschlag nur noch um höchstens 0,2 dB. Mit +4 dB auf den Drums verfehlte Mehrband das Ziel bei allen sechs Songs (−16,0 bis −9,7 LUFS), ohne Formung wurde Mehrband hier nicht gemessen. Ozone setzt seine Transient Emphasis deshalb in den Maximizer selbst.

Einen Unlimiter wie in Ozone gibt es nicht. Ein Versuch dazu (#522) machte die Schläge steiler, stellte die abgeschnittenen Spitzen aber nicht wieder her. Dieselbe Steilheit erreichen Anschlag und Ausklang für den ganzen Song mit weniger Verlust an Lautheit.

### Spitzengrenze

Der Limiter schätzt Spitzen zwischen den Samples aus den 64 umliegenden Werten. Für Musik genügt das, jede Grenze hat dafür 0,2 dB Reserve (`RESERVE_DB` in `maximizer.rs`). Ein Test prüft sie mit der exakten Interpolationsformel an kurzen Wechselfolgen, die zwischen den Samples weit überschwingen.

Misst die App am fertigen Master trotzdem eine höhere Spitze, senkt ein weiterer Durchlauf den ganzen Master um den Überschuss und 0,05 dB ab (`level.rs`). Das Ergebnis nennt die Werte nach dieser Korrektur, und die Suche nach einem Lautheitsziel bewertet jeden Versuch mit der Lautheit, die ihm nach der Korrektur bliebe. Das kommt bei Musik kaum vor, aber etwa bei Wechselfolgen in Dateien mit 8 kHz.

Künstliche Signale können die Grenze trotzdem überschreiten, denn auch die Messung schätzt die Spitzen. Wechselt das Vorzeichen mit voller Höhe bei jedem Sample, wächst die Spitze mit der Länge der Folge immer weiter, und kein endlicher Filter erfasst sie ganz. Nach 4096 solchen Samples liegt sie rechnerisch bei bis zu +3,2 dBTP. Auch volles Rauschen bis zur höchsten darstellbaren Frequenz kann die Grenze überschreiten.

### Maximizer

Ohne Maximizer bleibt der Master bei der Lautheit seines Presets. Eingeschaltet steigt das Ziel um 3 LU, höchstens bis −9 LUFS, und der Limiter darf 3 dB mehr arbeiten. Mit einem [Lautheitsziel](#lautheitsziele) entfällt diese Anhebung, das Verfahren bestimmt dann nur, wie die Spitzen behandelt werden. Die Verfahren unterscheiden sich darin, was mit den Spitzen geschieht. Dahinter arbeitet immer der True-Peak-Limiter, die [Spitzengrenze](#spitzengrenze) gilt also für alle.

| Verfahren | Umgang mit Spitzen |
| --- | --- |
| Adaptiv (`gain.rs`) | Nach einer einzelnen Spitze steigt der Pegel in 25 ms wieder an. Folgt Spitze auf Spitze, bleibt er ruhig und pumpt nicht. |
| Soft-Clip (`maximizer/clipper.rs`) | Rundet kurze Spitzen mit vierfachem Oversampling um höchstens 4 dB ab. Alles unterhalb des Knicks bleibt unverändert. |
| Mehrband (`maximizer/bands.rs`) | Teilt bei 150 Hz und 3,5 kHz. Jeder Bereich wird nach seinem Anteil an der Spitze gesenkt, die Kick drückt also kaum auf Stimme und Becken. Ohne Absenkung ergeben die Bereiche wieder genau das Signal. |

Gemessen an Ausschnitten aus drei Songs mit dem Preset Ausgewogen, verglichen mit einem gewöhnlichen Limiter bei gleicher Anhebung. Die Werte zeigen, wie stark der Pegel gegenüber seinem üblichen Verlauf schwankt. Weniger ist besser:

| Verfahren | Absenkung der Anschläge | Absenkung 30 bis 80 ms danach | Schwankung |
| --- | --- | --- | --- |
| Gewöhnlicher Limiter | 0,15 bis 0,32 dB | 0,22 bis 0,35 dB | 0,26 bis 0,46 dB |
| Adaptiv | 0,11 bis 0,28 dB | 0,08 bis 0,16 dB | 0,15 bis 0,28 dB |
| Soft-Clip | 0,02 bis 0,07 dB | 0,01 bis 0,02 dB | 0,02 bis 0,06 dB |
| Mehrband | 0,13 bis 0,28 dB | 0,11 bis 0,27 dB | 0,17 bis 0,36 dB |

Die Messung erfasst nicht, dass Soft-Clip Obertöne hinzufügt. Wie das klingt, entscheidet das Ohr.

### Lautheitsziele

Die Einstellung **Lautheit** wählt, wie laut der Master wird. **Preset** ist der Weg von oben: Lautheit des Presets, mit Maximizer 3 LU mehr, als Obergrenze. Die übrigen Ziele trifft `level.rs` auf 0,5 LU und darf dafür deutlich begrenzen, höchstens aber 12 dB. Ohne Maximizer arbeitet dabei der Limiter mit fester Rückkehrzeit allein.

| Ziel | Lautheit | True Peak | Grundlage |
| --- | --- | --- | --- |
| Streaming | −14 LUFS | −1 dBTP | Spotify regelt standardmäßig auf −14 LUFS und empfiehlt höchstens −1 dBTP.[^spotify] |
| Apple Music | −16 LUFS | −1 dBTP | Richtwert der App. Sound Check in der Musik-App spielt Inhalte mit Lautheitsdaten bei −16 dB ab.[^podcasts] Apple empfiehlt mindestens 1 dB Abstand zur Vollaussteuerung.[^adm] |
| Laut | −9 LUFS | −2 dBTP | Für Master über −14 LUFS empfiehlt Spotify höchstens −2 dBTP, weil die Kodierung sonst zusätzlich verzerren kann.[^spotify] |

Apple nennt die −16 dB nur auf der Seite für Podcasts und ohne Einheit. Eine offizielle Angabe für Musik gibt es nicht, die App wählt den Wert als Richtwert. Für YouTube fand sich keine offizielle Zahl.

[^spotify]: [Spotify for Artists: Loudness normalization](https://support.spotify.com/us/artists/article/loudness-normalization/), abgerufen am 21.12.2026
[^podcasts]: [Apple Podcasts for Creators: Audio requirements](https://podcasters.apple.com/support/893-audio-requirements), Abschnitt zu Lautheitsdaten, abgerufen am 21.12.2026
[^adm]: [Apple Digital Masters, Technology Brief](https://www.apple.com/apple-music/apple-digital-masters/docs/apple-digital-masters.pdf), abgerufen am 21.12.2026

**Suche** (`reach.rs`): Mit der Verstärkung wächst die Lautheit immer langsamer, weil der Limiter mehr wegnimmt. Bei Soft-Clip kann sie lange fast stillstehen und dann steil ansteigen, bei Mehrband sogar wieder fallen. Die Suche rechnet deshalb mehrmals:

1. Der erste Versuch nimmt an, dass nichts begrenzt wird.
2. Solange alle Versuche zu leise oder alle zu laut sind, folgt der nächste der Steigung der beiden nächstliegenden Versuche, nach oben höchstens bis 12 dB Begrenzung.
3. Sobald ein Versuch zu leise und einer zu laut ist, schließen sie das Ziel ein. Der nächste Versuch liegt immer dazwischen und wird nach dem Illinois-Verfahren interpoliert. Bewegt sich zweimal nacheinander dasselbe Ende, zählt das andere halb, damit die Suche nicht an einer Seite hängen bleibt. Ist keine Interpolation möglich, halbiert sie den Bereich.

Ein Treffer liegt innerhalb von 0,25 LU. Versuche ohne messbare Lautheit gelten als zu leise und werden nie gewählt. Nach höchstens sieben Versuchen bleibt der Versuch geschrieben, der dem Ziel am nächsten kam, notfalls in einem weiteren Durchlauf. Ist das Ziel schon eingeschlossen, darf die Suche bis zu zehn Versuche machen. Ein leiser Ton mit einem lauten Abschnitt von 10 ms braucht für Streaming acht, weil die Rückkehr des Limiters den Ton in der Mitte des Bereichs leiser macht. Streaming und Apple Music brauchten in der Messreihe meist einen Durchlauf, Laut meist zwei bis drei, höchstens vier.

**Bericht:** Das Ergebnis nennt die erreichte Lautheit, den True Peak und zwei Schätzungen der Begrenzung aus den Spitzen des bearbeiteten Songs und der Verstärkung:

- `limiting`: wie weit die lautesten 1 % der 10-ms-Fenster über die Grenze gehoben und damit von Soft-Clip, Mehrband und Limiter zusammen abgesenkt werden. Dasselbe Maß begrenzt schon die Presets, Ausgewogen erlaubt 2,5 dB, mit Maximizer 5,5 dB.
- `deepest`: dasselbe für die höchste Spitze. Einzelne Spitzen fallen beim ersten Maß nicht auf, auch wenn sie um 30 dB und mehr fallen.

`audible` warnt vor hörbarer Verzerrung oder hörbarem Pumpen, wenn `limiting` über 8 dB oder `deepest` über 15 dB liegt. Beide Schwellen sind Vorschläge aus der Messreihe. Im Hörtest waren die lauten Fassungen deutlich hörbar bearbeitet. Soft-Clip clippt dabei leicht, was als Stilmittel taugen kann.

`reach` sagt, wie ein Ziel ausging: `reached` heißt höchstens 0,5 LU daneben. `capped` heißt leiser, weil mehr als 12 dB Begrenzung nötig gewesen wären. `missed` gilt für alles andere, etwa Stille. Stille bleibt unverändert.

Gemessen an je 20 Sekunden aus fünf Songs der Bibliothek (Dance, Boom Bap, Jazz, Hardtekk, Akustik, vorher −16,9 bis −12,5 LUFS), Preset Ausgewogen, Spektralfilter aus, Stereosumme. Streaming und Apple Music trafen ihr Ziel mit jedem Verfahren auf 0,2 LU, mit höchstens 1,6 dB Begrenzung und 4,5 dB an der höchsten Spitze. Für Laut:

| Verfahren | Erreicht | Begrenzung | höchste Spitze | Absenkung im Mittel | an Anschlägen | 30 bis 80 ms danach | Schwankung |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Limiter allein (Aus) | −9,4 bis −9,0 LUFS | 7,0 bis 12,0 dB | 9,5 bis 13,9 dB | 2,7 bis 6,2 dB | 5,2 bis 9,7 dB | 3,9 bis 8,8 dB | 1,8 bis 2,8 dB |
| Adaptiv | −9,2 bis −9,0 LUFS | 5,4 bis 12,0 dB | 7,4 bis 13,9 dB | 1,5 bis 6,1 dB | 3,6 bis 9,7 dB | 1,5 bis 8,0 dB | 1,1 bis 2,3 dB |
| Soft-Clip | −9,1 bis −8,8 LUFS | 3,6 bis 8,3 dB | 5,4 bis 11,3 dB | 0,1 bis 0,5 dB | 0,5 bis 4,2 dB | 0,1 bis 1,9 dB | 0,1 bis 1,2 dB |
| Mehrband | −10,2 bis −9,1 LUFS | 7,3 bis 12,0 dB | 9,2 bis 14,0 dB | 3,0 bis 7,4 dB | 5,9 bis 12,8 dB | 4,2 bis 11,6 dB | 1,9 bis 4,2 dB |

Die Absenkung vergleicht je 10-ms-Fenster den Pegel des bearbeiteten Songs mal Verstärkung mit dem Master. Anschläge sind Fenster, die 6 dB über dem Mittel der 50 ms davor liegen. Die Schwankung ist die Standardabweichung der Absenkung über alle Fenster bis 30 dB unter dem lautesten. Anders als in der Tabelle oben sind die Werte absolut und nicht auf den üblichen Verlauf bezogen. Keine Spitze lag über −2,2 dBTP, eine Korrektur war nie nötig.

`audible` traf 10 der 20 lauten Master, alle vom Akustiksong und keinen von Dance und Hardtekk, Soft-Clip nur beim Akustiksong. Soft-Clip erreicht −9 LUFS mit der geringsten Absenkung, weil es Spitzen abrundet, statt den Pegel zu senken. Die dabei entstehenden Obertöne erfasst die Messung nicht. Mehrband verliert bei dieser Verstärkung am meisten und blieb beim Jazz-Ausschnitt mit −10,2 LUFS als `capped` stehen.

### TikTok-Optimierung

TikTok kodiert hochgeladene Videos neu, der Ton wird also ein zweites Mal komprimiert. Songs klingen dort deutlich metallischer als im eigenen Video. Die Optimierung (`tiktok.rs`) lässt weg, was dabei am stärksten leidet. Sie ist ab Werk aus. Master ohne sie und gespeicherte Master ohne diesen Wert klingen unverändert.

| Stufe | Wirkung | Kosten |
| --- | --- | --- |
| Volles Stereo (`full_stereo`) | Verbreitert weder den Song noch eine Spur und senkt alles über 16 kHz mit 24 dB je Oktave | Etwas Luft und Breite |
| Höhen in Mono (`mono_highs`), empfohlen | Dazu dasselbe Filter bei 5 kHz auf dem Seitensignal | Becken und Hall klingen schmaler |
| Ganz mono (`mono`) | Wie Volles Stereo, dazu entfällt das Seitensignal | Das ganze Stereobild |

Beide Filter liegen an ihrer Grenze 6 dB tiefer. Sie arbeiten vor dem Limiter, deshalb gilt die [Spitzengrenze](#spitzengrenze) auch danach. Liegt eine Grenze über dem 0,45-Fachen der Abtastrate, entfällt das Filter, denn darüber enthält die Datei fast nichts. Beim Vorhören der Summe wirkt dieselbe Kette. Ein Song, der für eine Messung der Lautheit zu leise ist, bekommt nur diese Filter.

Die Filter auf dem Seitensignal drehen auch dessen Phase. Bei „Höhen in Mono“ läuft die Mitte deshalb durch einen Allpass bei 5 kHz, der sie genauso weit dreht und keinen Pegel ändert. Ohne ihn wäre ein Ton, der nur links liegt, bei 4 kHz rechts um 8,5 dB lauter. Mit ihm bleibt er links, dort um 15,8 dB lauter, und die Monosumme behält ihren Pegel.

Die Empfehlung folgt einem Hörvergleich der drei Stufen an fünf Songs. „Höhen in Mono“ lief dabei noch ohne den Allpass. Die Kodierungsfehler beider Fassungen unterscheiden sich im Mittel um höchstens 0,4 dB, bei AAC-LC mit 128 kbit/s zugunsten der heutigen. Der Dialog stellt beim Einschalten die Lautheit auf Streaming, sie bleibt danach frei wählbar. Beim Ausschalten bleibt sie, wie sie ist. Per MCP gilt die übergebene Lautheit.

**Messung:** 25 Sekunden aus fünf Songs einer Engine, Ausgewogen, Streaming, Stereosumme. Jeder Master lief wie beim Export eines Videos durch AAC mit 256 kbit/s und danach durch eine zweite Kodierung. Angegeben ist der Fehler oberhalb von 4 kHz gegen die Verdeckungsschwelle eines einfachen Hörmodells im Mittel der Songs, in dB. Kleiner ist besser, über 0 dB ist der Fehler eher hörbar.

| Master | AAC-LC 128k | AAC-LC 64k | HE-AAC 64k | HE-AACv2 32k |
| --- | --- | --- | --- | --- |
| Aus | −2,5 | 1,9 | 1,7 | 3,1 |
| Aus, Lautheit Laut | −2,6 | 1,8 | 1,7 | 3,1 |
| Volles Stereo | −4,3 | 1,0 | 0,6 | 2,3 |
| Höhen in Mono | −5,8 | 0,5 | 0,3 | 2,2 |
| Ganz mono | −7,2 | −0,7 | −0,2 | 2,0 |

AAC-LC stammt aus FFmpeg, HE-AAC aus dem Encoder von Apple.

- Bei 128 kbit/s bleibt die Mitte fast unversehrt, während der Pegel des Seitensignals über 4 kHz um 9 bis 11 dB schwankt. Deshalb hilft es, die Seite dort zu entlasten. HE-AAC baut auch die Höhen der Mitte künstlich nach, dagegen hilft keine der Stufen.
- Nur nicht zu verbreitern bringt bei 128 kbit/s 0,9 dB, nur das Filter bei 16 kHz ebenfalls.
- Ohne messbaren Nutzen blieben andere Lautheit, mehr Abstand der Spitzen, ein stärkerer Spektralfilter, Mono unter 120 Hz und ein Schnitt bei 30 Hz. Weniger Präsenz und Luft senkt nur den Pegel der Höhen.
- Streaming ist trotzdem empfohlen: Laut brauchte bei diesen Songs 8 bis 10 dB Begrenzung und kam nach dem Dekodieren auf bis zu +3,5 dBTP, Streaming auf höchstens +1,4 dBTP.
- Als Mono abgespielt verlieren die Master mit Streaming im Mittel 0,6 LU, höchstens 1,1 LU.

**Grenzen:** Die Kodierungen sind nachgebildet. Welche TikTok verwendet, ist nicht bekannt, und kein Download von TikTok wurde verglichen. Die Stufen können den metallischen Klang mildern, versprechen lässt sich das nicht. Die fünf Songs stammen von einer Engine.

Alle Werte sind Richtwerte der App. TikTok nennt weder ein Lautheitsziel noch eine Spitzengrenze oder Bitrate für den Ton: Die Vorgaben für hochgeladene Medien enthalten keine Angaben zum Ton[^tiktok-media], die für Werbevideos nur eine Gesamtbitrate ab 516 kbit/s[^tiktok-ads]. SoundOn, der Musikvertrieb von TikTok, erwähnt eine Angleichung der Lautheit ohne Zahlen[^soundon].

[^tiktok-media]: [TikTok for Developers: Media requirements](https://developers.tiktok.com/doc/content-posting-api-media-requirements), abgerufen am 22.12.2026
[^tiktok-ads]: [TikTok Ads: Video ads specifications](https://ads.tiktok.com/help/article/video-ads-specifications), abgerufen am 22.12.2026
[^soundon]: [SoundOn: TikTok music published louder](https://www.soundon.global/forum/tiktok-music-published-louder), abgerufen am 22.12.2026

### VST3-Effekt

Labs: Bisher nur mit Beispiel-Plug-ins geprüft, noch mit keinem gekauften. Unter Windows sind Fenster und Ton noch an keinem echten Rechner geprüft. Der Schalter **VST3-Effekte in Mastering und Mixer** ist standardmäßig aus. Dann startet kein Dienst und keine Suche, und der Dialog zeigt den Bereich nur, wenn der letzte Master des Songs einen Effekt hatte. Derselbe Schalter gilt für den [Effekt je Spur im Stem-Mixer](stem-separation.md#vst3-effekt-je-spur).

1. **Nach Effekten suchen** lädt jedes VST3-Plug-in der üblichen Ordner kurz und merkt sich das Ergebnis in `effects.json` neben der Datenbank. Nutzbar sind Effekte mit Stereo-Eingang und Stereo-Ausgang, keine Instrumente. Was abstürzt oder nach 30 Sekunden noch lädt, steht mit Grund unter **Nicht nutzbare Plug-ins**. **Erneut prüfen** lädt nur dieses eine und wartet beliebig lange, zum Beispiel auf eine Lizenzabfrage.
2. Wähle bei eingeschaltetem **Live** einen Effekt aus. Die Anzeige **Live** am Effekt bestätigt, dass er geladen ist. Bei einem bereits gespeicherten Effekt klickst du zuerst auf **Live aktivieren** oder **Fenster öffnen**. So startet beim Öffnen eines Songs kein Plug-in von selbst.
3. **Fenster öffnen** zeigt die Oberfläche derselben Instanz, die den Player und die 20-Sekunden-Schleife verarbeitet. Während der Wiedergabe kannst du gleichzeitig die Regler des Plug-ins und der App verstellen. **Original** umgeht die gesamte Bearbeitung. Unter **Master** hörst du den Effekt wieder an der laufenden Stelle. Beim Schließen des Plug-in-Fensters bleibt der Effekt aktiv.
4. Bei ausgeschaltetem **Live** spielt das Plug-in-Fenster einen eigenen Ausschnitt vor Lautheit und Limiter. Die übrigen Einstellungen bleiben in dieser Zeit gesperrt. Das berechnete Vorhören enthält den gewählten Effekt.
5. **Mastern** übernimmt auch die letzte Änderung im offenen Plug-in-Fenster. Erst dieser Auftrag schreibt den Master. Die App sichert die Einstellungen auch während des Bearbeitens im Dialog, damit sie nach einem Absturz des Plug-ins verfügbar bleiben.

Der Effekt arbeitet mit dem Tempo des Songs, ohne bekanntes Tempo mit 120 BPM. Nachklang über das Songende hinaus fällt weg. Fehlt das Plug-in, ist Labs aus oder scheitert der Effekt, bricht der Auftrag mit einer Meldung ab und der alte Master bleibt. Die App lässt den Effekt nie still weg, der Nutzer kann ihn im Dialog entfernen.

**Fremder Code** läuft nie im Prozess der App, sondern in einem eigenen Prozess ohne Sandbox, siehe [VST-3-Host](../engines/vst3-host/README.md). Geladen wird nur, was eine Suche auf diesem Computer gefunden hat, auch wenn eine importierte Bibliothek ein anderes Plug-in nennt. Agenten und Telefone können keinen Effekt suchen, wählen oder laden. `get_song` nennt nur seinen Namen.

### Fade-out

Das Fade-out (`ending.rs`) lässt das Ende eines Songs verklingen, der abrupt aufhört. Es ist ab Werk aus, Master ohne diesen Wert klingen unverändert. Der Regler reicht bis 15 Sekunden. So bleibt in den 20 Sekunden von **Ende vorhören** immer etwas vom Song davor zu hören.

- **Kurve:** Die Verstärkung folgt cos² und beginnt und endet ohne Knick. Nach der halben Zeit steht sie bei −6 dB.
- **Hörbares Ende:** Das Ausblenden endet dort, wo das Original zuletzt über −60 dBFS lag, gemessen in Fenstern von 10 ms. Danach ist der Master still. Er bleibt so lang wie das Original, abgeschnitten wird nichts. Ist der Song kürzer als das Fade-out, beginnt es am Anfang. Stille bekommt keins.
- **Reihenfolge:** Es liegt hinter Limiter und VST3-Effekt. Beide hören den Song wie ohne Fade-out, davor bleibt der Master deshalb auf das Bit gleich. Die [TikTok-Optimierung](#tiktok-optimierung) arbeitet ebenfalls davor.
- **Lautheit:** Gemessen wird vor dem Ausblenden, für das Ziel wie für das Ergebnis. Sonst würde ein Fade-out den übrigen Song lauter machen und den Vergleich mit dem Original verschieben. Die Lautheit der fertigen Datei liegt deshalb bei kurzen Songs etwas unter dem angezeigten Wert.

**Hinweis:** Bricht ein Song ab, sagt es der Dialog und bietet mit einem Klick eine Dauer an. Von selbst schaltet die App nichts ein. Ein Song bricht ab, wenn die letzten 100 ms der Datei höchstens 20 dB unter seinen lauten Stellen in den letzten 30 Sekunden liegen. Endet er mit Stille oder ist er schon verklungen, gibt es keinen Hinweis. Das gilt auch für einen harten Schluss mit Stille danach.

Der Vorschlag beträgt 6 Sekunden. Wird der Song vor dem Abbruch schon seit mindestens einer halben Sekunde leiser, beginnt das Ausblenden dort und ist entsprechend kürzer. Mehr als ein Viertel des Songs nimmt der Vorschlag nie ein.

**Messung:** Von 640 Songs einer Bibliothek bekommen 328 den Hinweis, davon 249 mit 6 Sekunden. 269 der 328 sind in den letzten 100 ms weniger als 15 dB unter ihren lauten Stellen, 59 liegen zwischen 15 und 20 dB. Bei 2 Songs war der Pegel vorher schon um mindestens 14 dB gefallen, hier ist der Hinweis am ehesten überflüssig. Von den Songs ohne Hinweis enden 22 zwischen 20 und 25 dB unter ihren lauten Stellen. Bei 6 weiteren reißt der Ton ab, danach folgt aber Stille. Beurteilt wurden die Pegelverläufe, nicht jeder Song nach Gehör. Die Bibliothek besteht zum größten Teil aus Songs einer Engine, der Anteil sagt also nichts über andere Songs.

## Live vorhören

**Live** ist beim Öffnen eingeschaltet. Starte den Song im Player oder wähle **Ausschnitt vorhören** für die lautesten 20 Sekunden. Bei kürzeren Songs wiederholt sich der ganze Song. Presets, Regler und **Original / Master** wirken in beiden Fällen auf die laufende Wiedergabe. Die Wahl im Dialog gilt nur zum Vorhören. Mit **Mastern** oder **Neu mastern** erstellst du die Datei.

**Ende vorhören** spielt die letzten 20 Sekunden bis zum Ende, ohne Schleife. Ein Fade-out ist darin genauso zu hören wie im Master. Ohne **Live** wiederholt sich der berechnete Ausschnitt nach einer Sekunde Stille.

In der Schleife kannst du auf der Wellenform an eine andere Stelle springen. Ein Sprung innerhalb des Ausschnitts behält die Schleife bei. Außerhalb spielt der Song normal weiter. **Vorhören beenden** pausiert den Player und bringt ihn an die Position vor der Schleife zurück.

Der Player nutzt das Original und bereits vorhandene, passende Spuren. Bis zur ersten Trennung hörst du die Stereosumme. Das Öffnen des Dialogs startet keine Trennung. Bei gewählter **Stereosumme** bleiben die Kanalzüge inaktiv. Die Master-Regler und der A/B-Vergleich bleiben verfügbar.

Die App misst das Original einmal pro Sitzung. `mastering/monitor.rs` bestimmt die Klangbalance, Stereobreite und Dynamik mit den Zielwerten des Masters. `frontend/mastering/live` verarbeitet den Ton während der Wiedergabe. Original und bearbeiteter Mix haben dieselbe Verzögerung. Auf dem Master-Meter siehst du vor der Player-Lautstärke die Spitzen links und rechts, LUFS-M über 400 ms und LUFS-I seit der letzten Klangänderung.

Ein aktiver [VST3-Effekt](#vst3-effekt) verarbeitet die Stereosumme nach der Klangformung und vor Maximizer und Limiter. Der Player gleicht die gemeldete Plug-in-Latenz und den Transportpuffer auf beiden Hörwegen aus. Bei 48 kHz kommen für den Transport rund 43 ms hinzu. Wenn der Host nicht rechtzeitig liefert, hörst du an der gleichen Stelle den Mix ohne Plug-in. Die Effektkarte zeigt **Bypass**, bis der Host wieder mitkommt.

Ab macOS 14 läuft die Webview des Hauptfensters auch im Hintergrund ohne Drosselung. Dadurch bekommt der Effekt regelmäßig Audioblöcke, wenn sein Fenster das Studio verdeckt.

Mit **Lautheit angleichen** neben **Original / Master** hörst du den Klangunterschied bei vergleichbarer Lautheit. Die App misst beide Fassungen parallel über die letzten drei Sekunden, beim Master einschließlich VST3-Effekt und Limiter. Sie senkt die lautere Fassung beim Abhören sanft ab. Das funktioniert im Player und in der Schleife. Beim Öffnen ist der Abgleich aus. Die Einstellung hat keinen Einfluss auf die exportierte Datei.

Die Live-Vorschau schätzt die Verstärkung und vereinfacht unter anderem Tiefbass-Kontrolle und Spektralfilter. Der [dynamische EQ](#dynamischer-eq), der [Exciter](#exciter), die Breite, die [Transienten](#transienten) und das [Fade-out](#fade-out) rechnen live genauso wie im Master. Wegen der Vorausschau des Exciters kommt der Ton in der Live-Vorschau immer etwa 32 ms später, auch wenn er aus ist. So bleiben Original und Master beim Umschalten gleichauf. Die endgültige Lautheit und die True Peaks ermittelt die App beim Mastern. Schalte **Live** aus und starte **Ausschnitt vorhören**, um die Lautheit über den gesamten Ausschnitt abzugleichen. Dieser berechnete Vergleich ist immer lautheitsangepasst und endet, wenn du eine Einstellung änderst.

## Hörvergleich

Für Songs mit Master hält `frontend/mastering/deck.ts` beide Fassungen dekodiert im Speicher, je Songminute und Fassung etwa 20 MB. Ein Wechsel startet die andere Fassung auf derselben Zeitachse genau an dem Sample, das die bisherige erreicht, und blendet 12 ms über. Für Songs ohne Master nutzt die App außerhalb des Dialogs zunächst das Audioelement des Systems. Beim ersten Live-Vorhören übernimmt das Deck die Position und den Wiedergabestatus. Erhält ein laufender Song seinen ersten Master, lädt der Player ihn deshalb einmal neu und setzt an derselben Stelle fort. Eine Abschnittsschleife und das Ende eines vorgehörten Ausschnitts bleiben dabei erhalten.

Außerhalb der Vorschau verwenden Player, Bibliothek und Export dieselbe Fassung. Es gilt immer der letzte Wunsch: Eine neue Auswahl, das Entfernen des Masters und ein Songwechsel verwerfen, was noch dekodiert wird. Die Bibliothek speichert eine Auswahl erst, wenn sie im Player zu hören ist. Scheitert das Abspielen oder das Speichern, kehrt der Player zur Fassung der Bibliothek zurück, und eine Meldung nennt den Grund. Lässt sich die Fassung der Bibliothek selbst nicht abspielen, hält der Player mit einer Meldung an.

## Daten und Aufträge

`song_masters` hält einen Eintrag je Song und Originaldatei, `songs.master_active` die gehörte Fassung. `Song::listening_path()` liefert die gehörte Datei, `Song::audio_path()` immer das Original. Neue Funktionen, die aus einem Song etwas berechnen, müssen `audio_path()` verwenden.

Der Auftrag `master` läuft in der gemeinsamen Warteschlange und lässt sich dort oder im Dialog abbrechen. Nach einem Neustart beginnt ein unterbrochener Auftrag von vorn. `work.rs` zählt die gelesenen Samples und meldet daraus den Fortschritt beim Rechnen. Die erwartete Menge folgt aus den Längen der Dateien. Spuren, an denen nichts zu ändern ist, zieht sie nach der Messung ab. Für den Pegel rechnet sie mit allen möglichen Versuchen der Suche und dem Korrekturdurchlauf. Was davon nicht gebraucht wurde, zieht sie am Ende ab, der Balken springt dann auf 100 %. Die Trennung meldet keinen, der Balken läuft dann ohne Prozentangabe.

Die Dateien heißen abwechselnd `<Master-ID>.master.wav` und `<Master-ID>.remaster.wav`. Reste eines Absturzes überschreibt deshalb der nächste Versuch, und das Entfernen des Masters oder das endgültige Löschen des Songs löscht sie mit. Die App sucht nicht nach fremden Dateien im Songordner. Beim Import und Umzug verliert ein Song nur den Verweis auf Masterdateien, die nicht mitgekommen sind. Ein Export darf keine Datei der Bibliothek überschreiben.

## Prüfen

Jeder Mastering-Befehl der Oberfläche braucht ein Werkzeug für Agenten oder einen Grund, warum es keins gibt. Das prüft `mcp/surface/tests/mastering.rs` anhand der Liste in `lib.rs`, ebenso die Namen der Regler in den Beschreibungen. Neue Felder in `Options` erscheinen von selbst in `master_song`. Der VST3-Effekt steht deshalb nicht dort, sondern in `Recipe` (`effect.rs`).

Die normalen Tests verwenden synthetische Signale und keine Modelle. `track_tests.rs` prüft EQ, Kompressor, Ausrichtung auf das Sample, auch für Gesang mit De-Esser, Grenzen und Vorschläge je Spur. `deesser/tests.rs` prüft, dass Zischlaute sinken, helle Stimmen bei 220 und 660 Hz ohne Zischlaute unberührt bleiben, die Stufe zwischen 3 und 10 kHz bei 44,1 und 48 kHz nie anhebt und nur „Stark“ einen De-Esser hat. `track_tests.rs` prüft außerdem, dass Übersprechen in der Gesangsspur eines Instrumentals unberührt bleibt. `transients/tests.rs` prüft an synthetischen Schlägen, dass der Anschlag die Schläge hebt oder senkt und den Ausklang lässt und umgekehrt, dass der Pegel nichts an der Form ändert, dass ein 20 dB leiserer Schlag 125 ms nach einem lauten bei jeder Einstellung des Ausklangs denselben Anschlag bekommt (über Stille und über einem leisen Ton), dass ein Schlag nach Stille ohne Verstärkung beginnt, stehende Töne bei 220 Hz, 1 kHz, einem Achtel und einem Viertel der Abtastrate und ein Ton mit ±0,2 dB Tremolo nach einem Schlag bei 44,1 und 48 kHz ihren Ausklang ohne Sprung verlieren, stehende Töne bei 50 Hz und 1 kHz unberührt bleiben, Stille still bleibt und die Detektoren danach ohne subnormale Zahlen auf null ruhen, und dass die Presets nur Songs und Drums formen, die ihr Ziel verfehlen. `transients/tests/master.rs` prüft Ausrichtung auf das Sample, die Grenzen, dass nur die Drums formen dürfen, dass gespeicherte Werte ohne `transients` laden, und dass keine Spitze über die Grenze eines Lautheitsziels steigt. `transients/tests/song.rs` prüft für den ganzen Song, dass neutrale Werte jedes Preset unverändert lassen, eigene sich zum Preset addieren, Optionen ohne sie unverändert laden und die Spitzengrenze auch mit Exciter, dynamischem EQ, Breite und jedem Maximizer hält. `transients/parity.rs` und `frontend/mastering/live/transients.test.ts` vergleichen Master und Live-Vorschau hinter der Breite auf 10⁻⁷ mit denselben Sollwerten aus einer unabhängigen Rechnung. `preview_tests.rs` vergleicht einen Ausschnitt aus der Mitte eines Songs mit derselben Stelle des ganzen Masters, auch mit einem Kompressor mit 1000 ms Release nach einem lauten Vokal und einer Pause und mit geformten Drums und Druckvoll oder geformtem ganzen Song zusammen mit Exciter, dynamischem EQ und Breite. Der Hardwaretest trennt mit echtem HTDemucs, mastert zweimal und prüft, dass der zweite Versuch dieselben Spuren nutzt. Die Variablen erklärt [Lokale Stem-Separation](stem-separation.md#prüfen).

Zu den [Zielkurven](#zielkurven) prüft `style/tests.rs` Form und Verschiebung der Kurven und die Erkennung, auch in Kyrillisch, Japanisch und Chinesisch, mit Teilwörtern wie „rapped“, mit Verneinungen wie „ohne Rock, nur Pop“ und Feld für Feld. Für jedes Paar von Genres verschiedener Stilrichtungen in lateinischer, chinesischer und japanischer Schrift prüft es, dass eine Verneinung an jedem Satzzeichen endet und ein zusammengesetztes Genre ganz aufhebt, davor wie dahinter. `balance_tests.rs` misst weißes Rauschen (3 dB mehr je Oktave, alle Bänder vorhanden) und prüft, dass ein Song genau auf der Kurve seiner Stilrichtung mit „Ausgewogen“ bei 0, 50 und 100 % unverändert bleibt. Durch die echte Messung bei 44,1 und 48 kHz bleibt eine gemessene Kurve als ihr eigenes Ziel unverändert, und ein synthetischer Song auf seiner Kurve bekommt nur einen Rest der Luft unter 0,1 dB. Außerdem prüft es, dass die Stilstärke einen Song auf seiner Kurve mit keinem Preset ändert, dass Neutral bei jeder Stärke wie bisher misst und korrigiert, dass jede Kombination aus Preset, Stilrichtung und Stärke in 1-%-Schritten in den Grenzen des Presets plus Spielraum bleibt, dass eine höhere Stärke kein Band und auch Präsenz und Luft zusammen nicht weniger bewegt, an zufälligen Spektren und an einem Raster dort, wo die Präsenz zu wirken beginnt, und dass Stilrichtungen nur die Bänder unterhalb der halben Abtastrate verschieben. `track_tests.rs` prüft dasselbe für die Grenzen der Spurvorschläge, auch nach dem Runden, und dass ausgeschaltete Bänder wie die der Bassspur bei jeder Stilrichtung und Stärke aus bleiben. `jobs/master/tests.rs` prüft, dass das Ergebnis den erkannten Stil nennt, während die gespeicherte Wahl „Automatisch“ bleibt.

`npm run test:vst3-mastering` mastert auf Macs mit Apple Silicon und unter Windows x64 durch den echten [VST-3-Host](../engines/vst3-host/README.md), ohne Fenster und Ton. Auf dem Mac laufen die Tests aus einem Bündel mit den Rechten der App. Die normalen Tests in `effect/tests.rs` ersetzen den Host. Den Mixer prüft `npm run test:vst3-mixer`.

```sh
MUSIC_STEM_QA=/path/to/stem-fixtures MUSIC_STEM_QA_RESOURCES=/path/to/resources \
MUSIC_STEM_QA_SUPERVISOR=/path/to/music-engine-supervisor \
  cargo test --manifest-path src-tauri/Cargo.toml --lib \
  separated_tracks_are_made_once -- --ignored
```

Hörproben und Messungen an echten Spuren liefern ignorierte Tests in `listening.rs` und `deesser/listening.rs`. `MUSIC_MASTER_TRACKS_QA` nennt einen Ordner mit einem Unterordner je Song. Darin liegen `original.wav` und die vier Spuren als `vocals.wav`, `drums.wav`, `bass.wav` und `other.wav` mit 44,1 kHz. Die Tests trennen nichts und schreiben nur in `MUSIC_MASTER_TRACKS_OUT`.

```sh
MUSIC_MASTER_TRACKS_QA=/path/to/songs MUSIC_MASTER_TRACKS_OUT=/path/to/passages \
  cargo test --manifest-path src-tauri/Cargo.toml --lib \
  mastering::listening -- --ignored --nocapture --test-threads 1
```

`passages_for_listening` schreibt je Song die lauteste Stelle einmal als Original (`A`) und dann mit dem Vorschlag (`C`), übertrieben (`D`) und an den Grenzen der Regler (`E`), als 32-Bit-Float-WAV ohne Angleichung der Lautheit. Den Vergleich bei gleicher Lautheit übernimmt die Hörseite. `B`, die Behandlung vor den Vorschlägen, stammt aus einem Build von `main`. Ergebnisse eines Hörvergleichs liegen noch nicht vor. `treatments_change_the_other_tracks` gibt die Messwerte der Tabelle unter [Grenzen](#kompressor-und-eq-je-spur) aus, `profiles_of_real_tracks` die Messwerte der Spuren. `strong_passages_for_listening` schreibt dieselben Stellen mit „Stark“ ohne De-Esser (`B-stark`) und mit ihm (`C-stark-deesser`) aus demselben Build. Für B markiert der Test den Song als Instrumental, sonst gleichen sich beide Varianten. Einzeln laufen beide Tests zum De-Esser so, `deesser_on_real_vocals` gibt die Messwerte zum [De-Esser](#spektralfilter) aus:

```sh
MUSIC_MASTER_TRACKS_QA=/path/to/songs MUSIC_MASTER_TRACKS_OUT=/path/to/passages \
  cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture \
  strong_passages_for_listening deesser_on_real_vocals
```

Zum [Fade-out](#fade-out) prüft `ending/tests.rs`, dass nur abbrechende Songs einen Vorschlag bekommen, dass Länge, Lautheit und alles vor dem Ausblenden gleich bleiben, dass es am hörbaren Ende statt am Dateiende aufhört, kurze Songs und Stille gültig bleiben und der berechnete Ausschnitt mit und ohne TikTok-Optimierung wie der Master ausblendet. `frontend/mastering/live/processor.test.ts` prüft dieselbe Kurve live, auch in einer Schleife und nach einem Sprung.

Zum [dynamischen EQ](#dynamischer-eq) prüft `dynamic_eq/tests.rs` mit synthetischen Signalen, dass ein Band nur über seiner Schwelle und höchstens bis zu seiner Grenze senkt, keine Frequenz anhebt, andere Bereiche und das Stereobild lässt, nur den Song oder genau eine Spur trifft und dass Optionen ohne ihn unverändert laden. `dynamic_eq/parity.rs` und `frontend/mastering/live/dynamic-eq.test.ts` rechnen dasselbe Signal in Master und Live-Vorschau und vergleichen beide auf 10⁻⁷ mit denselben Sollwerten aus einer unabhängigen Rechnung.

Zum [Exciter](#exciter) prüft `exciter/tests.rs` mit synthetischen Signalen, dass die Luft bei 50 und 100 % um etwa 4 und 8 dB steigt, der Spektralfilter die Obertöne stehen lässt, nichts zurückfaltet, alles unter den Obertönen Pegel und Phase behält, leise und laute Stellen denselben Anteil bekommen, der True Peak mit jedem Maximizer eingehalten bleibt und Optionen ohne ihn unverändert laden. `preview_tests.rs` vergleicht Ausschnitt und Master auch zusammen mit dynamischem EQ und Breite. `exciter/parity.rs` und `frontend/mastering/live/exciter.test.ts` vergleichen Master und Live-Vorschau auf 3 · 10⁻⁶ mit denselben Sollwerten aus einer unabhängigen Rechnung.

Zum [Tiefbass](#tiefbass) prüft `low_end/tests.rs` mit synthetischen Signalen stehende, schwankende und passende Töne, Kick mit Bass, gehaltene Töne unter Schlägen von 60 bis 180 BPM, lautere Abschnitte von zwei bis acht Sekunden, karge Stellen, die ersten 100 ms nach einem lauten Ton, Verzerrung, Stille, Abtastraten, Grenzen, Reglerstufen, Ausrichtung und Spitzen. `low_end/own_curve.rs` prüft eigene Kurven für Summe und Bassspur: Ein Song mit gleichmäßigem Bass bleibt mit sich selbst als Kurve bitgleich, die Lage der Schläge ändert Tiefbass und Entzerrung kaum, weniger Bass in der Kurve senkt mehr, fehlende Bänder senken nichts. `low_end/baseline.rs` vergleicht Master mit 0 % mit festen Werten aus dem Stand vor dieser Stufe. `low_end_of_real_songs` gibt die Werte der Tabelle aus und schreibt mit `MUSIC_MASTER_TRACKS_OUT` ganze Master mit 0 % (`B`), 50 % (`C`) und 100 % (`D`). Die vier Spuren sind dafür optional, ebenso `song.txt` mit Stil, Prompt und Caption, je eine Zeile.

```sh
MUSIC_MASTER_TRACKS_QA=/path/to/songs MUSIC_MASTER_TRACKS_OUT=/path/to/masters \
  cargo test --manifest-path src-tauri/Cargo.toml --lib low_end_of_real_songs -- --ignored --nocapture
```

Messungen und Hörproben zu den Zielkurven liefern die ignorierten Tests in `curve_listening.rs`. `MUSIC_MASTER_SONGS_QA` nennt einen Ordner mit WAV-Dateien, daneben je Song optional eine Textdatei gleichen Namens mit Stil, Prompt und Caption, je eine Zeile. `target_curves_of_real_songs` gibt je Song den erkannten Stil, die vier Bereiche in der bisherigen Messung und auf der Kurve, die Korrekturen von „Ausgewogen“ mit Neutral, mit erkannter Stilrichtung bei 50 % und bei 100 % und die Abweichung je Terzband aus. `masters_per_style` schreibt nach `MUSIC_MASTER_SONGS_OUT` je Song das Original (`A`), den Master mit „Ausgewogen“ und Neutral wie auf `main` (`B`) und mit der erkannten Stilrichtung bei 50 % (`C`) und 100 % (`D`), alle aus der Stereosumme. An sechs Songs (Punk, Boom Bap, Electro Pop, Hardtekk, Streichmusik, Trip-Hop) lag der Unterschied zwischen B und C 18 (Boom Bap) bis 38 dB (Streichmusik) unter dem Signal. C und D waren bei vier Songs bitgleich, bei Boom Bap und Trip-Hop lag ihr Unterschied 42 und 54 dB unter dem Signal. Über 50 % ändert die Stilstärke an diesen Songs also kaum etwas: Der Schritt endet meist an der Kurve oder an der Verschiebung der Stilrichtung, nicht an den 3 dB. Probeweise ohne die Grenze der Verschiebung hätte Boom Bap bei 100 % Präsenz und Luft um 3 statt 1,5 dB abgesenkt und Streichmusik Präsenz und Luft um 6 und 5 dB angehoben, dazu hätten Electro Pop und Hardtekk die Tiefmitten angehoben, wo Neutral sie absenkt. Die Grenze bleibt deshalb. Ein Hörvergleich mit Stilstärke steht aus.

Zur [TikTok-Optimierung](#tiktok-optimierung) prüft `tiktok/tests.rs` die Wirkung jeder Stufe auf Mitte und Seite bei 8 bis 192 kHz, dass Töne nur links oder nur rechts auf ihrer Seite bleiben und die Monosumme ihren Pegel behält, sehr leise Songs, Lautheit und Spitzen mit allen Presets, jeweils mit einem anderen Maximizer, und dass weder der Song noch eine Spur breiter wird. `tiktok/baseline.rs` vergleicht Master ohne die Optimierung mit festen Werten aus dem Stand davor, `preview_tests.rs` das Vorhören mit dem Master. `masters_for_tiktok` in `tiktok/listening.rs` schreibt je Song den Master mit Streaming ohne Optimierung (`A`), mit Volles Stereo (`B`), Höhen in Mono (`C`) und Ganz mono (`D`). An den fünf gemessenen Ausschnitten waren A und B bytegleich mit den Fassungen des Hörvergleichs. C unterscheidet sich durch den Allpass. D unterschied sich nur im Seitensignal, das dort als Rest mindestens 55 dB unter der Musik lag und jetzt ganz fehlt.

```sh
MUSIC_MASTER_SONGS_QA=/path/to/songs MUSIC_MASTER_SONGS_OUT=/path/to/masters \
  cargo test --manifest-path src-tauri/Cargo.toml --lib masters_for_tiktok -- --ignored
```

`own_curves/tests.rs` prüft zu den [eigenen Kurven](#eigene-kurven), dass Lautstärke und Länge eines Songs nicht zählen, dass fehlende Bänder keine Stufe hinterlassen, dass ein Song mit seiner eigenen Kurve und „Ausgewogen“ bei jeder Stärke unverändert bleibt, dass keine Spuren der Songs bleiben und Fehler keinen Pfad nennen und dass ein wartender Auftrag seine Kurve nach Umbenennen, Löschen und Neustart behält. `own_curves/tests/width.rs` prüft die Breite: Der Master erreicht die der Referenz bis zur Grenze des Presets, mit Stereosumme und getrennten Spuren, wird nie schmaler, behält seine Klangbalance in Mono, und Kurven ohne Breite klingen wie bisher. `masters_with_an_own_curve` in `curve_listening.rs` schreibt Hörproben mit der Kurve aller Songs in `MUSIC_MASTER_REFERENCES_QA`: Original (`A`), Neutral (`B`), eigene Kurve bei 50 % (`C`) und 100 % (`D`).

```sh
MUSIC_MASTER_SONGS_QA=/path/to/songs MUSIC_MASTER_SONGS_OUT=/path/to/masters \
  cargo test --manifest-path src-tauri/Cargo.toml --lib mastering::curve_listening \
  -- --ignored --nocapture --test-threads 1
```

`masters_for_listening` in `transients/listening.rs` rechnet ganze Master und schreibt deren lauteste Stelle als Original (`A`), mit dem Vorschlag (`C`) und mit +4 dB Anschlag auf den Drums (`D`). Es gibt die Werte der Tabelle unter [Transienten](#transienten) aus, `transients_change_the_other_tracks` die Grenzen. Ganze Master brauchen im Debug-Build mehrere Minuten je Song, mit `--config 'profile.dev.opt-level=2'` in einem eigenen `CARGO_TARGET_DIR` geht es deutlich schneller:

```sh
MUSIC_MASTER_TRACKS_QA=/path/to/songs MUSIC_MASTER_TRACKS_OUT=/path/to/passages \
  cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture \
  --test-threads 1 masters_for_listening transients_change_the_other_tracks
```
