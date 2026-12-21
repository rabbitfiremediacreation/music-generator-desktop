# Mastering fertiger Songs

**Mastern** in der Bibliothekszeile oder in den Songdetails öffnet den Dialog für einen fertigen Song. Liegt ein Master vor, steht in der Zeile stattdessen ein gefülltes Feld **✓ Master**. Das geht bei jeder Engine mit Audioausgabe. Nichts wird ungefragt gerechnet. Das Original bleibt immer erhalten.

| Einstellung | Wirkung |
| --- | --- |
| Preset | Zielwerte für Klangbalance, Dichte, Breite und Lautheit |
| Grundlage | Stereosumme oder getrennte Spuren |
| Mix anpassen | Gesang, Drums, Bass und übrige Begleitung um je −3 bis +3 dB. Nur mit getrennten Spuren, bei Instrumentals ohne Gesang |
| Spuren bearbeiten | Kompressor und EQ je Spur, beim Schlagzeug auch Anschlag und Ausklang, vorgeschlagen und vorhörbar, sobald getrennte Spuren vorliegen, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur) und [Transienten](#transienten) |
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

## Ablauf

1. **Messen** (`profile.rs`): integrierte Lautheit nach ITU-R BS.1770 (Mono zählt als ein Kanal), True Peak mit achtfachem Oversampling, Pegel der Klangbereiche relativ zur Songmitte (500 bis 2500 Hz) und Anteil des Seitensignals.
2. **Spuren behandeln** (`tracks.rs`, `decision.rs`, nur mit getrennten Spuren): Jede Spur bekommt einen EQ und einen Kompressor, das Schlagzeug dahinter die Formung seiner Anschläge, danach Mono-Bass, Raum für die Begleitung und den Spektralfilter, bei „Stark“ auf dem Gesang zusätzlich einen De-Esser. Die Werte schlägt die App vor oder der Hörer stellt sie ein, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur).
3. **Gesamtklang** (`plan.rs`): Entzerrung, Breite oberhalb von 250 Hz, Spektralfilter, langsame Verdichtung, bei Druckvoll und Warm zuletzt die Formung der Anschläge.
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

**Vorschlag** (`proposal.rs`, `track_target.rs`): Die App misst jede Spur mit `profile.rs` und vergleicht sie mit einem Ziel je Spur.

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

`Preset::track(Role)` liefert das Ziel einer Spur. Zielkurven je Genre (#520) können dort später ein eigenes `TrackTarget` liefern, ohne Vorschlag, Regler oder Speicherung zu ändern.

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

**Vorhören** (`preview.rs`, `excerpt.rs`): Der Dialog rechnet die lauteste Stelle von 20 Sekunden mit den aktuellen Werten, ohne Auftrag und ohne die Bibliothek zu berühren. Hörbar sind die Behandlung der Spuren und die Stufen des Gesamtklangs (EQ, Breite, Spektralfilter), deren Werte die App am ganzen Song misst. Lautheitsziel und Limiter fehlen. Die Stufen beginnen mindestens 4 Sekunden vor der Stelle, damit Detektoren und Kompressoren eingeschwungen sind wie im Master. Bei langsamen Kompressoren sind es 16 Release-Zeiten des langsamsten, bei 1000 ms also 16 Sekunden (`warm_up`). Die 150 ms der [Transientenformung](#transienten) zählen dabei mit. Die Spuren reichen eine Sekunde über die Stelle hinaus, für den Spektralfilter, der vorausschaut, und für die Umrechnung der Abtastrate. Die Spuren beginnen außerdem auf einem Frame des Spektralfilters, wie ihn der ganze Song hätte. Ein Test vergleicht so einen Ausschnitt Sample für Sample mit derselben Stelle des ganzen Masters vor Lautheit und Limiter. Beide Fassungen klingen gleich laut, weil die lautere abgesenkt wird. Läge danach eine True-Peak-Spitze über −1,2 dBTP, der Grenze des Masters, senkt die App beide gleich weit ab. Das Vorhören folgt der Lautstärke des Players, hält ihn an und weicht, sobald er wieder spielt, sich die Werte ändern oder ein Master beginnt. Die Antwort enthält die Abtastrate als `u32` und danach je Frame Original und Vorschau als vier `f32`, alles Little-Endian. Messungen von Song und Spuren hält `memo.rs` für die letzten 32 Dateien im Speicher, solange Größe, Änderungszeit und Anfang der Datei gleich bleiben. Bei einem Song von 4,7 Minuten dauerte das erste Rechnen eines Ausschnitts 11 Sekunden, jedes weitere 1,6 Sekunden, jeweils ohne die Prüfung der vorhandenen Spuren. Die Spuren misst schon der Vorschlag beim Öffnen von „Spuren bearbeiten“, das erste Vorhören misst danach nur noch den Song. Ein neues Vorhören bricht das vorige im Backend ab, ebenso „Vorhören beenden“. Jede Anfrage trägt dafür eine stetig wachsende Nummer, die mit der Uhrzeit beginnt (`preview_requests.rs`). Das Backend merkt sich die höchste gesehene Nummer und lehnt kleinere ab. Tauri startet den Befehl erst später, ein Abbruch kann also vor ihm ankommen. So rechnet ein bereits abgebrochenes Vorhören nicht doch noch, und ein verspätetes älteres bricht kein neueres ab. Vorschlag und Vorhören setzen vorhandene Spuren voraus (erster und zweiter Weg unter [Getrennte Spuren](#getrennte-spuren)) und starten nie eine Trennung. Der Dialog fragt den Vorschlag bei jedem Öffnen von „Spuren bearbeiten“ neu ab, außerdem sobald ein Master endet oder entfernt wird oder sich die Spurprojekte des Songs ändern, denn Spuren kommen und gehen. Weil ein Master eines anderen Songs die aufbewahrten Spuren verdrängen kann, meldet das Backend jede Änderung daran mit dem Ereignis `master-tracks-changed`: wenn ein Master-Auftrag von der Trennung zum Rechnen wechselt, wenn er endet, scheitert oder abgebrochen wird, und wenn ein Master entfernt wird. Der Dialog fragt dann den Vorschlag neu ab, unabhängig von der Aktualisierung der Bibliothek. Das Vorhören besteht nur, solange „Spuren bearbeiten“ offen ist. Spuren, die der Vorschlag als still auslässt, zeigt er als still an. Gespeicherte Werte für sie bleiben erhalten, wirken aber nicht.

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

### Transienten

`transients.rs` betont oder glättet die Anschläge von Schlagzeug und Instrumenten und den Ausklang danach, unabhängig vom Pegel. Vorbild sind Transient Emphasis und Impact in iZotope Ozone.

**Verfahren:** Der Detektor hört je Sample das lauteste Sample beider Kanäle aus den letzten 20 ms. So bleibt sein Pegel bei stehenden Tönen bis hinab zu 50 Hz ruhig, statt mit der Schwingung zu schwanken. Zwei Bezugspegel folgen ihm. Der erste folgt mit 15 ms in beide Richtungen. Liegt der Pegel über ihm, beginnt ein Schlag, das ist der **Anschlag**. Der zweite steigt sofort und fällt mit 150 ms. Liegt er über dem Pegel, verklingt ein Klang schneller als er, das ist der **Ausklang**. Ein neuer Schlag zieht ihn zum Pegel hinunter, je deutlicher der Schlag über den ersten Bezugspegel steigt, desto weiter: ab 1 dB ein Teil, ab 6 dB ganz. Stille setzt ihn ganz zurück. Die abgetasteten Spitzen stehender Töne und leichtes Tremolo bleiben unter 1 dB, ihr Ausklang endet deshalb nicht plötzlich. Tremolo ab etwa ±2,5 dB bei 6 Hz zählt dagegen als neuer Schlag. Ein leiser Schlag kurz nach einem lauten, etwa eine Ghost Note, bekommt deshalb seinen eigenen Anschlag, statt im Ausklang des lauten zu liegen, und nach Stille beginnt ein Schlag ohne Verstärkung. Ab 6 dB Abstand gilt die volle Stärke, darunter ein Anteil davon. Die Verstärkung ist mit 1 ms geglättet, damit sie nicht knackt. Weil nur Verhältnisse zählen, wirkt die Stufe auf leise und laute Klänge gleich. Unter −120 dBFS zählt nichts als Schlag oder Ausklang, und nach langer Stille ruhen die Detektoren auf null, statt in subnormale Zahlen zu fallen. Beide Kanäle teilen eine Verstärkung. Die Stufe hat keine Verzögerung und lässt die Spuren deshalb auf dem Sample. Der Anschlag wirkt auf die ersten 10 bis 40 ms eines Schlags. Ohne Vorausschau erreicht ihn die Verstärkung erst nach 1 bis 3 ms, der allererste Knack eines Schlags bleibt also fast unverändert.

**Summe:** Bei Druckvoll und Warm ist die Formung die letzte Stufe von `plan.rs`, direkt vor Lautheit und Limiter. Ihre Stärke folgt dem Crestfaktor des Originals, also der üblichen Spitze über der Lautheit wie unter [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur). Druckvoll hebt den Anschlag eines Songs unter 14 dB um den Abstand an, höchstens um 1,5 dB. Warm senkt ihn über 13 dB um den Abstand, ebenfalls höchstens um 1,5 dB. Ausgewogen und Klar lassen ihn unverändert, ebenso Songs, die ihr Ziel schon erreichen. Den Ausklang der Summe ändert kein Preset, denn das würde Hall und gehaltene Töne der ganzen Mischung mit verkürzen oder verlängern. Einen Regler für die Summe gibt es nicht. Die sechs Songs der Hörprobe hatten Crestfaktoren von 11,9 bis 15,4 dB. Druckvoll hob den Anschlag bei vier von ihnen um 0,8 bis 1,5 dB an, Warm senkte ihn bei zweien um 0,8 und 1,5 dB.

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
- Mit Laut nimmt der Limiter die Betonung fast ganz zurück, der Abstand der Schläge wuchs durch den Vorschlag nur noch um höchstens 0,2 dB. Mit +4 dB auf den Drums verfehlte Mehrband das Ziel bei allen sechs Songs (−16,0 bis −9,7 LUFS), ohne Formung wurde Mehrband hier nicht gemessen. Ozone setzt seine Transient Emphasis deshalb in den Maximizer selbst. Einen Unlimiter (#522), der Anschläge nach dem Limiter wiederherstellt, gibt es noch nicht. Ob er die Formung hier ergänzt, ist offen.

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

Die normalen Tests verwenden synthetische Signale und keine Modelle. `track_tests.rs` prüft EQ, Kompressor, Ausrichtung auf das Sample, auch für Gesang mit De-Esser, Grenzen und Vorschläge je Spur. `deesser/tests.rs` prüft, dass Zischlaute sinken, helle Stimmen bei 220 und 660 Hz ohne Zischlaute unberührt bleiben, die Stufe zwischen 3 und 10 kHz bei 44,1 und 48 kHz nie anhebt und nur „Stark“ einen De-Esser hat. `track_tests.rs` prüft außerdem, dass Übersprechen in der Gesangsspur eines Instrumentals unberührt bleibt. `transients/tests.rs` prüft an synthetischen Schlägen, dass der Anschlag die Schläge hebt oder senkt und den Ausklang lässt und umgekehrt, dass der Pegel nichts an der Form ändert, dass ein 20 dB leiserer Schlag 125 ms nach einem lauten bei jeder Einstellung des Ausklangs denselben Anschlag bekommt (über Stille und über einem leisen Ton), dass ein Schlag nach Stille ohne Verstärkung beginnt, stehende Töne bei 220 Hz, 1 kHz, einem Achtel und einem Viertel der Abtastrate und ein Ton mit ±0,2 dB Tremolo nach einem Schlag bei 44,1 und 48 kHz ihren Ausklang ohne Sprung verlieren, stehende Töne bei 50 Hz und 1 kHz unberührt bleiben, Stille still bleibt und die Detektoren danach ohne subnormale Zahlen auf null ruhen, und dass die Presets nur Songs und Drums formen, die ihr Ziel verfehlen. `transients/tests/master.rs` prüft Ausrichtung auf das Sample, die Grenzen, dass nur die Drums formen dürfen, dass gespeicherte Werte ohne `transients` laden, und dass keine Spitze über die Grenze eines Lautheitsziels steigt. `preview_tests.rs` vergleicht einen Ausschnitt aus der Mitte eines Songs mit derselben Stelle des ganzen Masters, auch mit einem Kompressor mit 1000 ms Release nach einem lauten Vokal und einer Pause und mit geformten Drums und Druckvoll. Der Hardwaretest trennt mit echtem HTDemucs, mastert zweimal und prüft, dass der zweite Versuch dieselben Spuren nutzt. Die Variablen erklärt [Lokale Stem-Separation](stem-separation.md#prüfen).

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

`masters_for_listening` in `transients/listening.rs` rechnet ganze Master und schreibt deren lauteste Stelle als Original (`A`), mit dem Vorschlag (`C`) und mit +4 dB Anschlag auf den Drums (`D`). Es gibt die Werte der Tabelle unter [Transienten](#transienten) aus, `transients_change_the_other_tracks` die Grenzen. Ganze Master brauchen im Debug-Build mehrere Minuten je Song, mit `--config 'profile.dev.opt-level=2'` in einem eigenen `CARGO_TARGET_DIR` geht es deutlich schneller:

```sh
MUSIC_MASTER_TRACKS_QA=/path/to/songs MUSIC_MASTER_TRACKS_OUT=/path/to/passages \
  cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored --nocapture \
  --test-threads 1 masters_for_listening transients_change_the_other_tracks
```
