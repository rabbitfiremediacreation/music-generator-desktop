# Mastering fertiger Songs

**Mastern** in der Bibliothekszeile oder in den Songdetails öffnet den Dialog für einen fertigen Song. Liegt ein Master vor, steht in der Zeile stattdessen ein gefülltes Feld **✓ Master**. Das geht bei jeder Engine mit Audioausgabe. Nichts wird ungefragt gerechnet. Das Original bleibt immer erhalten.

| Einstellung | Wirkung |
| --- | --- |
| Preset | Zielwerte für Klangbalance, Dichte, Breite und Lautheit |
| Stilrichtung | Zielkurve der Klangbalance: Automatisch, Neutral, Pop, Elektronisch/Club, Rock, Hip-Hop oder Akustisch, siehe [Zielkurven](#zielkurven) |
| Grundlage | Stereosumme oder getrennte Spuren |
| Mix anpassen | Gesang, Drums, Bass und übrige Begleitung um je −3 bis +3 dB. Nur mit getrennten Spuren, bei Instrumentals ohne Gesang |
| Spuren bearbeiten | Kompressor und EQ je Spur, vorgeschlagen und vorhörbar, sobald getrennte Spuren vorliegen, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur) |
| Spektralfilter | Aus, Sanft oder Stark |
| Maximizer | Aus, Adaptiv, Soft-Clip oder Mehrband. Macht den Master lauter |
| Lautheit | Preset, Streaming, Apple Music oder Laut, siehe [Lautheitsziele](#lautheitsziele) |

Während der Arbeit zeigt der Dialog den laufenden Schritt, beim Rechnen des Masters auch den Fortschritt in Prozent.

Danach wechselt **Original / Master** die Fassung an derselben Stelle, ohne Pause und ohne Neustart. In der App klingen beide gleich laut, damit der Klang entscheidet und nicht die Lautheit. Export, ZIP und Telefonzugriff liefern die gewählte Fassung in voller Lautheit. Stems, Remix, Verlängern und Analyse verwenden immer das Original.

Ein neuer Versuch ersetzt den vorherigen Master, sobald er fertig ist. Schlägt er fehl oder wird er abgebrochen, bleibt der alte Master in Gebrauch. Ein geladener Song spielt immer die Fassung weiter, die auch der Export liefert. **Master entfernen** löscht ihn. Jede Qualitätsstufe eines Songs hat ihre eigene Originaldatei und damit ihren eigenen Master.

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

Die Zielwerte der Klangbalance gelten für die neutrale Zielkurve. Eine andere Stilrichtung verschiebt sie, siehe [Zielkurven](#zielkurven).

## Zielkurven

Eine Zielkurve beschreibt die Klangbalance, der ein Master folgt: den Pegel jedes Terzbands von 31 Hz bis 16 kHz relativ zur Songmitte (500 bis 2500 Hz). Gezählt wird die Leistung je Oktave, rosa Rauschen liegt also überall bei 0 dB. Das geglättete Langzeitspektrum eines Songs hat dieselbe Form (`Curve` in `curve.rs`). Jede gemessene Kurve kann deshalb ebenso als Ziel dienen wie die gerechneten Kurven der Stilrichtungen.

**Herkunft und Lizenz:** Alle Kurven sind eigene Rechnungen dieses Projekts aus drei Parametern je Stilrichtung und stehen unter der Lizenz des Projekts. Sie übernehmen keine Kurven oder Daten aus kommerziellen Produkten und keine fremden Datensätze. Die Parameter stehen in `src-tauri/src/mastering/style.rs`, die Begründung in der Tabelle unten. Messungen an Songs der Bibliothek dienten nur der Prüfung auf Plausibilität, siehe unten. Abgeleitet ist keine Kurve daraus.

```text
Pegel(f) = Neigung × max(0, log2(f / 2 kHz)) + Bass / (1 + (f / 120 Hz)²) + Luft / (1 + (8 kHz / f)²)
```

Danach verschiebt die App die Kurve, bis die Songmitte bei 0 dB liegt. Bis 2 kHz folgt sie rosa Rauschen, darüber fällt sie um die Neigung je Oktave, denn viele fertige Mixe fallen zu den Höhen hin steiler ab als rosa Rauschen, wie stark, hängt vom Stil ab. Bass und Luft sind sanfte Kuhschwänze, die bei 120 Hz und 8 kHz halb wirken.

| Stilrichtung | Neigung | Bass | Luft | Bass, Tiefmitten, Präsenz, Luft | Begründung |
| --- | --- | --- | --- | --- | --- |
| Neutral | −2,5 dB/Okt. | +2 dB | – | +1,4 / +0,2 / −3,7 / −6,7 dB | Ausgangspunkt, auf den die Presets abgestimmt sind. So gewählt, dass ein Song genau auf der Kurve mit „Ausgewogen“ unverändert bleibt |
| Pop | −2 dB/Okt. | +3 dB | +1 dB | +2,1 / +0,4 / −2,7 / −4,7 dB | Stimme und Glanz stehen vorn: hellere Präsenz, mehr Luft, etwas mehr Fundament |
| Elektronisch/Club | −2,5 dB/Okt. | +5 dB | +1 dB | +3,6 / +0,6 / −3,5 / −6,0 dB | Kick und Sub tragen den Track, Hi-Hats brauchen etwas Luft |
| Rock | −2 dB/Okt. | +1 dB | −2 dB | +0,8 / +0,2 / −3,6 / −6,7 dB | Gitarren und Stimme tragen die Präsenz, deshalb fällt die Kurve flacher. Weniger Luft gleicht das in den obersten Höhen aus, damit verzerrte Becken nicht zischeln. Weniger Tiefbass als Pop und Club |
| Hip-Hop | −3 dB/Okt. | +6 dB | −0,5 dB | +4,3 / +0,8 / −4,6 / −8,4 dB | Bass und Kick bestimmen den Beat, die Höhen bleiben dunkler und wärmer |
| Akustisch | −2,5 dB/Okt. | – | +0,5 dB | 0,0 / 0,0 / −3,5 / −6,3 dB | Natürliche Instrumente ohne Sub-Bass, leicht offene Höhen |

Die vier Werte sind der Pegel der Kurve in den Bereichen, die die App korrigiert (40 bis 120 Hz, 160 bis 500 Hz, 4 bis 8 kHz, 9 bis 16 kHz), gemittelt als Leistung über die Terzbänder, deren Mitte darin liegt (`Curve::level`).

**Plausibilität:** Gemessen mit `target_curves_of_real_songs` an 41 Songs der Bibliothek, länger als eine Minute, je Beschreibung einer, Stil automatisch erkannt. Ein fast stiller Ambient-Song blieb außen vor. Median der vier Bereiche, in Klammern die Kurve:

| Erkannt | Songs | Bass | Tiefmitten | Präsenz | Luft |
| --- | --- | --- | --- | --- | --- |
| Pop | 3 | +4,7 (+2,1) | +0,1 (+0,4) | −5,3 (−2,7) | −5,9 (−4,7) |
| Elektronisch/Club | 4 | +5,3 (+3,6) | +1,8 (+0,6) | −5,1 (−3,5) | −7,0 (−6,0) |
| Rock | 11 | +1,2 (+0,8) | +0,8 (+0,2) | −6,2 (−3,6) | −10,1 (−6,7) |
| Hip-Hop | 16 | +7,2 (+4,3) | +3,6 (+0,8) | −6,2 (−4,6) | −7,2 (−8,4) |
| Akustisch | 2 | +3,0 (0,0) | +5,1 (0,0) | −5,3 (−3,5) | −9,7 (−6,3) |
| Neutral | 4 | +3,6 (+1,4) | +2,5 (+0,2) | −9,8 (−3,7) | −13,0 (−6,7) |

Die Reihenfolge im Bass stimmt: Hip-Hop vor Club und Pop, Rock am wenigsten. Die erzeugten Songs sind meist dumpfer und in den Tiefmitten voller als die Kurven, die Master heben deshalb eher Präsenz und Luft an und senken die Tiefmitten, wie „Ausgewogen“ es schon bisher tut. Die Streuung innerhalb eines Stils ist groß, Trip-Hop reicht im Bass von +2,5 bis +14 dB. Für Akustisch gab es nur zwei Songs, einer davon Country mit Techno.

**Stilrichtung und Preset:** Die Zielwerte der Presets sind auf die neutrale Kurve abgestimmt. In jedem Bereich verschiebt eine andere Kurve das Ziel um ihren Abstand zur neutralen Kurve (`preset::offset`). Das Ziel ist also die Stilkurve plus der Charakter des Presets. Die Grenzen bleiben die des Presets: Eine Stilrichtung ändert, wohin die App korrigiert, nie wie weit. Ein Song, der zum Ziel passt, bleibt unverändert. Mit „Ausgewogen“ hat der Bass der Summe keinen Spielraum, die Stilrichtung wirkt dort auf Tiefmitten, Präsenz und Luft.

| Stilrichtung | Bass | Tiefmitten | Präsenz | Luft |
| --- | --- | --- | --- | --- |
| Neutral | – | – | – | – |
| Pop | +0,7 dB | +0,1 dB | +1,0 dB | +2,0 dB |
| Elektronisch/Club | +2,1 dB | +0,4 dB | +0,2 dB | +0,6 dB |
| Rock | −0,7 dB | −0,1 dB | +0,1 dB | – |
| Hip-Hop | +2,9 dB | +0,5 dB | −0,9 dB | −1,7 dB |
| Akustisch | −1,4 dB | −0,3 dB | +0,2 dB | +0,4 dB |

Dieselbe Verschiebung bekommen die Ziele der getrennten Spuren, jedes Band nach seinem Messwert (`Preset::track(Role, &Curve)`). Die Vorschläge für die Regler unter [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur) beginnen also auf der Kurve der Stilrichtung und bleiben in ihren Grenzen. Den Zielpegel des Bassbereichs liefert `curve.level(Measure::Bass.range())`.

**Messung** (`profile/tone.rs`): Die App summiert die Leistung aller FFT-Frames des ganzen Songs (2048 Samples, Hann-Fenster) und fasst sie in Terzbänder zusammen. Jeder Bin zählt mit dem Anteil seiner Breite, der im Band liegt, so bekommen auch die schmalen Bänder im Bass ihren Anteil. Bänder ohne Signal oder oberhalb der halben Abtastrate fehlen. Das Ergebnis ist `Profile::spectrum`, `Curve::deviation` gibt die Abweichung von einem Ziel je Band. Die vier Bereiche selbst misst die App wie bisher direkt aus den Bins, damit die abgestimmten Ziele der Presets und Spuren gültig bleiben.

**Erkennung** (`style/detection.rs`): „Automatisch“ liest Stil, Prompt und Caption des Songs in dieser Reihenfolge, in Kleinbuchstaben und mit Leerzeichen statt Satz- und Bindezeichen, „Hip-Hop“ und „hip hop“ lesen sich also gleich. Es gewinnt die Stilrichtung, deren Genre zuerst genannt ist, an derselben Stelle das längere („electro pop“ ist Pop, „hardcore techno“ Elektronisch). Genres zählen nur als ganze Wörter, „rapped“ ist kein Rap. In Chinesisch und Japanisch, die keine Leerzeichen zwischen Wörtern kennen, zählt jede Fundstelle. Findet die App kein Genre, nimmt sie Neutral, zum Beispiel für „ambient“.

| Stilrichtung | Genres, Auswahl |
| --- | --- |
| Pop | pop, synthpop, electro pop, dance pop, k-pop, Schlager, поп, ポップ, 流行 |
| Elektronisch/Club | electronic, electro, edm, techno, house, trance, dubstep, drum and bass, hardtekk, gabber, club, dance, rave, synthwave, elektronisch, electrónica, электроника, テクノ, 电子 |
| Rock | rock, punk, Deutschpunk, metal, grunge, hardcore, ska, emo, рок, панк, ロック, 摇滚 |
| Hip-Hop | hip hop, rap, trap, boom bap, trip hop, drill, grime, lo-fi, хип-хоп, рэп, ヒップホップ, 嘻哈, 说唱 |
| Akustisch | acoustic, unplugged, folk, singer-songwriter, country, classical, orchestral, chamber, akustisch, Volksmusik, Klassik, Kammermusik, Liedermacher, Streichmusik, acústico, акустика, アコースティック, 民谣 |

Die vollständige Liste steht in `style/detection.rs`. Sie deckt die zwölf Sprachen der App ab. Meist bleiben Genres auch dort englisch, eigene Wörter gibt es vor allem für „elektronisch“ und „akustisch“.

**Speichern:** `options.style` fehlt für „Automatisch“. Der Auftrag setzt den erkannten Stil ein (`Options::for_song`), `result.options.style` nennt also immer die verwendete Stilrichtung. Der Dialog öffnet die Wahl des letzten Masters wieder, „Automatisch“ zeigt den erkannten Stil in Klammern (Befehl `master_style`). Gespeicherte Master und Aufträge ohne `style` laden als „Automatisch“.

## Ablauf

1. **Messen** (`profile.rs`): integrierte Lautheit nach ITU-R BS.1770 (Mono zählt als ein Kanal), True Peak mit achtfachem Oversampling, Pegel der Klangbereiche relativ zur Songmitte (500 bis 2500 Hz), das geglättete Langzeitspektrum in Terzbändern und Anteil des Seitensignals.
2. **Spuren behandeln** (`tracks.rs`, `decision.rs`, nur mit getrennten Spuren): Jede Spur bekommt einen EQ und einen Kompressor, danach Mono-Bass, Raum für die Begleitung und den Spektralfilter, bei „Stark“ auf dem Gesang zusätzlich einen De-Esser. Die Werte schlägt die App vor oder der Hörer stellt sie ein, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur).
3. **Gesamtklang** (`plan.rs`): Entzerrung zur [Zielkurve](#zielkurven) mit dem Charakter des Presets, Breite oberhalb von 250 Hz, Spektralfilter, langsame Verdichtung.
4. **Lautheit und Limiter** (`level.rs`, `reach.rs`, `maximizer.rs`, `limiter.rs`): Verstärkung bis zum Ziel, danach ein stereogekoppelter Limiter 0,2 dB unter der Spitzengrenze, also bei −1,2 dBTP oder mit dem Ziel Laut bei −2,2 dBTP. Musik bleibt damit unter −1 bzw. −2 dBTP, siehe [Spitzengrenze](#spitzengrenze).

Der Master ist eine 24-Bit-WAV mit Abtastrate, Kanalzahl und Länge des Originals. Verzögerungen der Filter gleicht `chain.rs` aus, Anfang und Länge stimmen auf das Sample. Eine Änderung der Breite wirkt nur auf das Seitensignal, die Monosumme bleibt dabei gleich.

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

Nur der dritte Fall braucht die GPU. Die App lädt kein Modell ungefragt.

- **Vor dem Start:** Fehlt die Trenn-Engine oder das Modell, lehnt die App einen Master mit getrennten Spuren ab. Mit der Stereosumme geht es weiterhin.
- **Während des Auftrags:** Scheitert die Trennung, rechnet der Auftrag mit der Stereosumme weiter. Das Ergebnis nennt diesen Ausweichweg, „Mix anpassen“ wirkt dann nicht.

**Speicherplatz:** Die Rohspuren liegen in `stems/masters/<Master-ID>` und belegen etwa 85 MB pro Songminute. Verknüpfte Spuren eines Projekts belegen keinen zusätzlichen Platz, halten ihn nach dem Löschen des Projekts aber belegt. Die App behält die Spuren nur für den zuletzt so gemasterten Song. Sie verschwinden, sobald ein anderer Song mit getrennten Spuren gemastert wird, der Master entfernt oder der Song gelöscht wird. Spurprojekte des Stem-Mixers gehören nicht dazu.

### Kompressor und EQ je Spur

Jede Spur durchläuft einen EQ mit drei Bändern (Tiefen als Kuhschwanz, Mitten als Glocke mit Q 0,7, Höhen als Kuhschwanz) und dahinter einen Kompressor ohne Vorausschau mit weichem Knie von 6 dB. Die Schwelle zählt in dB über der integrierten Lautheit der Spur, so passt derselbe Wert zu leisen und lauten Spuren. Ein zusätzlicher Lesedurchgang (`makeup.rs`) misst die Lautheit vor und nach dem Kompressor und gleicht den Unterschied aus. Der Kompressor verändert also die Dynamik, aber nicht den Anteil der Spur am Mix. Den Pegel regelt weiterhin „Mix anpassen“. Spuren unter −45 LUFS gelten als still. Sie bekommen weder EQ noch Kompressor, auch keine eigenen Werte, „Mix anpassen“ wirkt aber weiterhin.

**Vorschlag** (`proposal.rs`, `track_target.rs`): Die App misst jede Spur mit `profile.rs` und vergleicht sie mit einem Ziel je Spur. Die Tabelle gilt für die neutrale Zielkurve, andere Stilrichtungen verschieben Tiefen, Mitten und Höhen wie unter [Zielkurven](#zielkurven).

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

**Vorhören** (`preview.rs`, `excerpt.rs`): Der Dialog rechnet die lauteste Stelle von 20 Sekunden mit den aktuellen Werten, ohne Auftrag und ohne die Bibliothek zu berühren. Hörbar sind die Behandlung der Spuren und die Stufen des Gesamtklangs (EQ, Breite, Spektralfilter), deren Werte die App am ganzen Song misst. Lautheitsziel und Limiter fehlen. Die Stufen beginnen mindestens 4 Sekunden vor der Stelle, damit Detektoren und Kompressoren eingeschwungen sind wie im Master. Bei langsamen Kompressoren sind es 16 Release-Zeiten des langsamsten, bei 1000 ms also 16 Sekunden (`warm_up`). Die Spuren reichen eine Sekunde über die Stelle hinaus, für den Spektralfilter, der vorausschaut, und für die Umrechnung der Abtastrate. Die Spuren beginnen außerdem auf einem Frame des Spektralfilters, wie ihn der ganze Song hätte. Ein Test vergleicht so einen Ausschnitt Sample für Sample mit derselben Stelle des ganzen Masters vor Lautheit und Limiter. Beide Fassungen klingen gleich laut, weil die lautere abgesenkt wird. Läge danach eine True-Peak-Spitze über −1,2 dBTP, der Grenze des Masters, senkt die App beide gleich weit ab. Das Vorhören folgt der Lautstärke des Players, hält ihn an und weicht, sobald er wieder spielt, sich die Werte ändern oder ein Master beginnt. Die Antwort enthält die Abtastrate als `u32` und danach je Frame Original und Vorschau als vier `f32`, alles Little-Endian. Messungen von Song und Spuren hält `memo.rs` für die letzten 32 Dateien im Speicher, solange Größe, Änderungszeit und Anfang der Datei gleich bleiben. Bei einem Song von 4,7 Minuten dauerte das erste Rechnen eines Ausschnitts 11 Sekunden, jedes weitere 1,6 Sekunden, jeweils ohne die Prüfung der vorhandenen Spuren. Die Spuren misst schon der Vorschlag beim Öffnen von „Spuren bearbeiten“, das erste Vorhören misst danach nur noch den Song. Ein neues Vorhören bricht das vorige im Backend ab, ebenso „Vorhören beenden“. Jede Anfrage trägt dafür eine stetig wachsende Nummer, die mit der Uhrzeit beginnt (`preview_requests.rs`). Das Backend merkt sich die höchste gesehene Nummer und lehnt kleinere ab. Tauri startet den Befehl erst später, ein Abbruch kann also vor ihm ankommen. So rechnet ein bereits abgebrochenes Vorhören nicht doch noch, und ein verspätetes älteres bricht kein neueres ab. Vorschlag und Vorhören setzen vorhandene Spuren voraus (erster und zweiter Weg unter [Getrennte Spuren](#getrennte-spuren)) und starten nie eine Trennung. Der Dialog fragt den Vorschlag bei jedem Öffnen von „Spuren bearbeiten“ neu ab, außerdem sobald ein Master endet oder entfernt wird oder sich die Spurprojekte des Songs ändern, denn Spuren kommen und gehen. Weil ein Master eines anderen Songs die aufbewahrten Spuren verdrängen kann, meldet das Backend jede Änderung daran mit dem Ereignis `master-tracks-changed`: wenn ein Master-Auftrag von der Trennung zum Rechnen wechselt, wenn er endet, scheitert oder abgebrochen wird, und wenn ein Master entfernt wird. Der Dialog fragt dann den Vorschlag neu ab, unabhängig von der Aktualisierung der Bibliothek. Das Vorhören besteht nur, solange „Spuren bearbeiten“ offen ist. Spuren, die der Vorschlag als still auslässt, zeigt er als still an. Gespeicherte Werte für sie bleiben erhalten, wirken aber nicht.

**Speichern:** `options.treatment` des Masters enthält nur die Spuren, die der Hörer verstellt hat, die übrigen folgen dem Vorschlag. `result.treatment` nennt, was jede Spur tatsächlich bekam, auch die Vorschläge. Stille Spuren fehlen darin. Der Dialog öffnet die Werte des letzten Masters wieder. Mit dem Entfernen des Masters verschwinden sie. Ein Auftrag, dessen gespeicherte Werte außerhalb der Grenzen liegen, etwa nach einem Neustart mit einer von Hand geänderten Bibliothek, scheitert, statt sie zu verwenden.

### Spektralfilter

`resonance.rs` senkt schmale Resonanzen und scharfe Höhen nur dort, wo sie aus ihrer Umgebung herausragen. Der Filter hebt nie an, behandelt beide Kanäle gleich und glättet seine Bewegungen über Zeit und Frequenz. Unterhalb von 3 kHz steigt die Schwelle, damit Stimme und Melodie unberührt bleiben. Mit getrennten Spuren arbeitet er auf Gesang und Begleitung, bei den Drums mit halber Stärke.

`booming.rs` ergänzt ihn zwischen 80 und 500 Hz. Die Stufe senkt Töne, die ihre Umgebung anhaltend überragen, also dröhnen. Sie vergleicht neun Bänder im Terzabstand mit der lauteren Seite ihrer Umgebung. Die Oktave darüber zählt dazu, Töne mit kräftigen Obertönen bleiben deshalb unberührt. Unter 200 Hz steigt die Schwelle um 3 dB je Oktave, unterhalb von etwa 80 Hz greift die Stufe nicht ein. So behalten Kick und Bass ihr Fundament. Sie arbeitet nur auf dem Gesamtklang, denn ob ein Ton dröhnt, entscheidet erst der ganze Mix, und der Grundton einer einzelnen Stimme ragt immer heraus.

`deesser.rs` ergänzt „Stark“ auf der getrennten Gesangsspur und dämpft Zischlaute. Der Detektor trennt mit einem Hochpass bei 4,5 kHz die Höhen vom Körper der Stimme. Kommen die Höhen dem Pegel der ganzen Stimme näher als 8 dB, senkt die Stufe um zwei Drittel des Überschusses, höchstens um 6 dB, mit 10 ms Attack und 60 ms Release. Dafür blendet sie stufenlos zu einem festen Höhenregal bei 6 kHz über, das bei voller Absenkung um 6 dB senkt (bei 4 kHz um 0,9 dB, bei 3 kHz um 0,3 dB). Bei jeder festen Mischung aus unbearbeitetem Signal und Regal liegt der Frequenzgang nirgends über 0 dB, die Stufe hebt also keine Frequenz an. Während sich die Mischung bewegt, entstehen nur leise Modulationsprodukte, laut Review um −55 dBc. Ohne Absenkung gibt sie das Signal unverändert aus. Beide Kanäle teilen einen Detektor, die Stufe hat keine Verzögerung. Sie läuft hinter dem Spektralfilter der Spur und nur, wenn der Gesang nicht still ist und der Song nicht als Instrumental gilt (`Song::is_instrumental()`, wie `isInstrumental` im Frontend). In einem Instrumental enthält die Gesangsspur nur Übersprechen der übrigen Instrumente, das der Detektor sonst für Zischlaute halten könnte. Ob ein Song gesungen ist, setzt die App aus dem Song in `Options.instrumental`, Menschen und Agenten setzen es nicht. Bei gesungenen Songs kann helles Übersprechen in der Gesangsspur die Stufe ebenfalls auslösen. Der Detektor unterscheidet Zischlaute nur am Verhältnis der Höhen zur ganzen Spur. „Sanft“, die Stereosumme und der Spektralfilter im Mixer haben keinen De-Esser. Master und Vorhören bauen die Stufen beide über `decision.rs`. Das Ergebnis nennt den De-Esser nicht eigens, wie es auch den Spektralfilter nur als Einstellung führt.

Gemessen mit `deesser_on_real_vocals` an den ganzen Gesangsspuren von vier YuE2-Songs (HTDemucs 6s). „Zischlaute“ ist das 95. Perzentil des Verhältnisses von 5 bis 10 kHz zu 200 Hz bis 4 kHz über alle Frames, in denen die Stimme klingt. Der Median zeigt, ob die Stimme im Ganzen dumpfer wird. Übersprechen ist der Abstand zu „Mix anpassen“ mit +3 dB wie unter [Grenzen](#kompressor-und-eq-je-spur), negativ heißt schwächer:

| Song | Zischlaute vorher → nachher | Frames um > 1 dB gesenkt | Median je Frame | Zischlaute gesamt | Übersprechen |
| --- | --- | --- | --- | --- | --- |
| Echoes of the Night | +6,7 → +4,0 dB | 31 % | 0,0 dB | −1,7 dB | −13,6 dB |
| Würfelwild | −18,6 → −18,6 dB | 0,1 % | 0,0 dB | −0,1 dB | −40,6 dB |
| lo-fi chillout | −10,1 → −10,6 dB | 3,5 % | 0,0 dB | −0,8 dB | −31,3 dB |
| Lo-fi beats in the night | +2,0 → +0,9 dB | 12 % | 0,0 dB | −1,6 dB | −20,3 dB |

Der De-Esser greift also vor allem bei deutlichen Zischlauten ein, ganz ohne Wirkung bleibt er aber auch bei Songs mit wenig Zischlauten nicht. Im Hörtest zu #528 klang „Echoes of the Night“ mit der ersten Fassung klar besser, die Zischlaute um 2,2 statt 2,7 dB senkte. Zwei Instrumentals blieben außen vor, ihre Gesangsspur ist still. Ein Song von vier Minuten braucht im Debug-Build etwa eine Sekunde.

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

## Hörvergleich

Für Songs mit Master hält `frontend/mastering/deck.ts` beide Fassungen dekodiert im Speicher, je Songminute und Fassung etwa 20 MB. Ein Wechsel startet die andere Fassung auf derselben Zeitachse genau an dem Sample, das die bisherige erreicht, und blendet 12 ms über. Songs ohne Master spielt weiterhin das Audioelement des Systems. Erhält ein laufender Song seinen ersten Master, lädt der Player ihn deshalb einmal neu und setzt an derselben Stelle fort. Eine Abschnittsschleife und das Ende eines vorgehörten Ausschnitts bleiben dabei erhalten.

Player, Bibliothek und Export verwenden dieselbe Fassung. Es gilt immer der letzte Wunsch: Eine neue Auswahl, das Entfernen des Masters und ein Songwechsel verwerfen, was noch dekodiert wird. Die Bibliothek speichert eine Auswahl erst, wenn sie im Player zu hören ist. Scheitert das Abspielen oder das Speichern, kehrt der Player zur Fassung der Bibliothek zurück, und eine Meldung nennt den Grund. Lässt sich die Fassung der Bibliothek selbst nicht abspielen, hält der Player mit einer Meldung an.

## Daten und Aufträge

`song_masters` hält einen Eintrag je Song und Originaldatei, `songs.master_active` die gehörte Fassung. `Song::listening_path()` liefert die gehörte Datei, `Song::audio_path()` immer das Original. Neue Funktionen, die aus einem Song etwas berechnen, müssen `audio_path()` verwenden.

Der Auftrag `master` läuft in der gemeinsamen Warteschlange und lässt sich dort oder im Dialog abbrechen. Nach einem Neustart beginnt ein unterbrochener Auftrag von vorn. `work.rs` zählt die gelesenen Samples und meldet daraus den Fortschritt beim Rechnen. Die erwartete Menge folgt aus den Längen der Dateien. Spuren, an denen nichts zu ändern ist, zieht sie nach der Messung ab. Für den Pegel rechnet sie mit allen möglichen Versuchen der Suche und dem Korrekturdurchlauf. Was davon nicht gebraucht wurde, zieht sie am Ende ab, der Balken springt dann auf 100 %. Die Trennung meldet keinen, der Balken läuft dann ohne Prozentangabe.

Die Dateien heißen abwechselnd `<Master-ID>.master.wav` und `<Master-ID>.remaster.wav`. Reste eines Absturzes überschreibt deshalb der nächste Versuch, und das Entfernen des Masters oder Songs löscht sie mit. Die App sucht nicht nach fremden Dateien im Songordner. Beim Import und Umzug verliert ein Song nur den Verweis auf Masterdateien, die nicht mitgekommen sind. Ein Export darf keine Datei der Bibliothek überschreiben.

## Prüfen

Die normalen Tests verwenden synthetische Signale und keine Modelle. `track_tests.rs` prüft EQ, Kompressor, Ausrichtung auf das Sample, auch für Gesang mit De-Esser, Grenzen und Vorschläge je Spur. `deesser/tests.rs` prüft, dass Zischlaute sinken, helle Stimmen bei 220 und 660 Hz ohne Zischlaute unberührt bleiben, die Stufe zwischen 3 und 10 kHz bei 44,1 und 48 kHz nie anhebt und nur „Stark“ einen De-Esser hat. `track_tests.rs` prüft außerdem, dass Übersprechen in der Gesangsspur eines Instrumentals unberührt bleibt. `preview_tests.rs` vergleicht einen Ausschnitt aus der Mitte eines Songs mit derselben Stelle des ganzen Masters, auch mit einem Kompressor mit 1000 ms Release nach einem lauten Vokal und einer Pause. Der Hardwaretest trennt mit echtem HTDemucs, mastert zweimal und prüft, dass der zweite Versuch dieselben Spuren nutzt. Die Variablen erklärt [Lokale Stem-Separation](stem-separation.md#prüfen).

Zu den [Zielkurven](#zielkurven) prüft `style/tests.rs` Form und Verschiebung der Kurven und die Erkennung, auch in Kyrillisch, Japanisch und Chinesisch und mit Teilwörtern wie „rapped“. `balance_tests.rs` misst weißes Rauschen (3 dB mehr je Oktave, alle Bänder vorhanden), prüft, dass ein Song genau auf der Kurve seiner Stilrichtung mit „Ausgewogen“ unverändert bleibt und dass keine Stilrichtung über die Grenzen eines Presets hinaus korrigiert. `jobs/master/tests.rs` prüft, dass das Ergebnis den erkannten Stil nennt, während die gespeicherte Wahl „Automatisch“ bleibt.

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

Messungen und Hörproben zu den Zielkurven liefern die ignorierten Tests in `curve_listening.rs`. `MUSIC_MASTER_SONGS_QA` nennt einen Ordner mit WAV-Dateien, daneben je Song optional eine Textdatei gleichen Namens mit Stil und Prompt. `target_curves_of_real_songs` gibt je Song den erkannten Stil, die vier Bereiche gemessen und auf der Kurve, die Korrekturen von „Ausgewogen“ mit neutraler und mit erkannter Kurve und die Abweichung je Terzband aus. `masters_for_listening` schreibt nach `MUSIC_MASTER_SONGS_OUT` je Song das Original (`A`), den Master mit „Ausgewogen“ und neutraler Kurve wie auf `main` (`B`) und mit der Kurve des erkannten Stils (`C`), dazu dasselbe mit „Druckvoll“ (`D`, `E`), alle aus der Stereosumme. An sechs Songs (Punk, Boom Bap, Electro Pop, Hardtekk, Streichmusik, Trip-Hop) waren B und C bei drei Songs bitgleich, bei den übrigen lag ihr Unterschied 30 bis 46 dB unter dem Signal. D und E unterschieden sich nur bei Hardtekk (21 dB unter dem Signal) und Trip-Hop (15 dB) deutlicher. Die Grenzen der Presets bestimmen also meist das Ergebnis: Mit „Ausgewogen“ hat der Bass keinen Spielraum, und wo Präsenz, Luft oder der Bass von „Druckvoll“ weit vom Ziel liegen, korrigiert jede Kurve bis an dieselbe Grenze. Die Kurve entscheidet bei Songs nahe am Ziel und in den Vorschlägen für die Spuren. Ein Hörvergleich steht noch aus.

```sh
MUSIC_MASTER_SONGS_QA=/path/to/songs MUSIC_MASTER_SONGS_OUT=/path/to/masters \
  cargo test --manifest-path src-tauri/Cargo.toml --lib mastering::curve_listening \
  -- --ignored --nocapture --test-threads 1
```
