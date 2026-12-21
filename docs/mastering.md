# Mastering fertiger Songs

**Mastern** in der Bibliothekszeile oder in den Songdetails öffnet den Dialog für einen fertigen Song. Liegt ein Master vor, steht in der Zeile stattdessen ein gefülltes Feld **✓ Master**. Das geht bei jeder Engine mit Audioausgabe. Nichts wird ungefragt gerechnet. Das Original bleibt immer erhalten.

| Einstellung | Wirkung |
| --- | --- |
| Preset | Zielwerte für Klangbalance, Dichte, Breite und Lautheit |
| Grundlage | Stereosumme oder getrennte Spuren |
| Mix anpassen | Gesang, Drums, Bass und übrige Begleitung um je −3 bis +3 dB. Nur mit getrennten Spuren, bei Instrumentals ohne Gesang |
| Spuren bearbeiten | Kompressor und EQ je Spur, vorgeschlagen und vorhörbar, sobald getrennte Spuren vorliegen, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur) |
| Spektralfilter | Aus, Sanft oder Stark |
| Maximizer | Aus, Adaptiv, Soft-Clip oder Mehrband. Macht den Master lauter |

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

Die Lautheit ist eine Obergrenze. Würde der Limiter die Spitzen zu stark drücken, bleibt der Master leiser. Alle Werte stehen in `src-tauri/src/mastering/preset.rs`.

Ein fünftes Preset „Club“ gab es nur im Entwurf. Bei gleicher Lautheit war es auf basslastigen Songs kaum von Druckvoll zu unterscheiden, deshalb ging es darin auf.

## Ablauf

1. **Messen** (`profile.rs`): integrierte Lautheit nach ITU-R BS.1770 (Mono zählt als ein Kanal), True Peak mit achtfachem Oversampling, Pegel der Klangbereiche relativ zur Songmitte (500 bis 2500 Hz) und Anteil des Seitensignals.
2. **Spuren behandeln** (`tracks.rs`, `decision.rs`, nur mit getrennten Spuren): Jede Spur bekommt einen EQ und einen Kompressor, danach Mono-Bass, Raum für die Begleitung und den Spektralfilter, bei „Stark“ auf dem Gesang zusätzlich einen De-Esser. Die Werte schlägt die App vor oder der Hörer stellt sie ein, siehe [Kompressor und EQ je Spur](#kompressor-und-eq-je-spur).
3. **Gesamtklang** (`plan.rs`): Entzerrung, Breite oberhalb von 250 Hz, Spektralfilter, langsame Verdichtung.
4. **Lautheit und Limiter** (`render.rs`, `maximizer.rs`, `limiter.rs`): Verstärkung bis zum Ziel, danach ein stereogekoppelter Limiter bei −1,2 dBTP. Musik bleibt damit unter −1 dBTP, siehe [Spitzengrenze](#spitzengrenze).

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

**Vorhören** (`preview.rs`, `excerpt.rs`): Der Dialog rechnet die lauteste Stelle von 20 Sekunden mit den aktuellen Werten, ohne Auftrag und ohne die Bibliothek zu berühren. Hörbar sind die Behandlung der Spuren und die Stufen des Gesamtklangs (EQ, Breite, Spektralfilter), deren Werte die App am ganzen Song misst. Lautheitsziel und Limiter fehlen. Beide Fassungen klingen gleich laut, weil die lautere abgesenkt wird. Läge danach eine True-Peak-Spitze über −1,2 dBTP, der Grenze des Masters, senkt die App beide gleich weit ab. Das Vorhören folgt der Lautstärke des Players, hält ihn an und weicht, sobald er wieder spielt, sich die Werte ändern oder ein Master beginnt. Die Antwort enthält die Abtastrate als `u32` und danach je Frame Original und Vorschau als vier `f32`, alles Little-Endian. Messungen von Song und Spuren hält `memo.rs` für die letzten 32 Dateien im Speicher, solange Größe, Änderungszeit und Anfang der Datei gleich bleiben. Bei einem Song von 4,7 Minuten dauerte das erste Rechnen eines Ausschnitts 11 Sekunden, jedes weitere 1,6 Sekunden, jeweils ohne die Prüfung der vorhandenen Spuren. Die Spuren misst schon der Vorschlag beim Öffnen von „Spuren bearbeiten“, das erste Vorhören misst danach nur noch den Song. Ein neues Vorhören bricht das vorige im Backend ab, ebenso „Vorhören beenden“. Jede Anfrage trägt dafür eine stetig wachsende Nummer, die mit der Uhrzeit beginnt (`preview_requests.rs`). Das Backend merkt sich die höchste gesehene Nummer und lehnt kleinere ab. Tauri startet den Befehl erst später, ein Abbruch kann also vor ihm ankommen. So rechnet ein bereits abgebrochenes Vorhören nicht doch noch, und ein verspätetes älteres bricht kein neueres ab. Vorschlag und Vorhören setzen vorhandene Spuren voraus (erster und zweiter Weg unter [Getrennte Spuren](#getrennte-spuren)) und starten nie eine Trennung. Der Dialog fragt den Vorschlag bei jedem Öffnen von „Spuren bearbeiten“ neu ab, außerdem sobald ein Master endet oder entfernt wird oder sich die Spurprojekte des Songs ändern, denn Spuren kommen und gehen. Weil ein Master eines anderen Songs die aufbewahrten Spuren verdrängen kann, meldet das Backend jede Änderung daran mit dem Ereignis `master-tracks-changed`: wenn ein Master-Auftrag von der Trennung zum Rechnen wechselt, wenn er endet, scheitert oder abgebrochen wird, und wenn ein Master entfernt wird. Der Dialog fragt dann den Vorschlag neu ab, unabhängig von der Aktualisierung der Bibliothek. Das Vorhören besteht nur, solange „Spuren bearbeiten“ offen ist. Spuren, die der Vorschlag als still auslässt, zeigt er als still an. Gespeicherte Werte für sie bleiben erhalten, wirken aber nicht.

**Speichern:** `options.treatment` des Masters enthält nur die Spuren, die der Hörer verstellt hat, die übrigen folgen dem Vorschlag. `result.treatment` nennt, was jede Spur tatsächlich bekam, auch die Vorschläge. Stille Spuren fehlen darin. Der Dialog öffnet die Werte des letzten Masters wieder. Mit dem Entfernen des Masters verschwinden sie. Ein Auftrag, dessen gespeicherte Werte außerhalb der Grenzen liegen, etwa nach einem Neustart mit einer von Hand geänderten Bibliothek, scheitert, statt sie zu verwenden.

### Spektralfilter

`resonance.rs` senkt schmale Resonanzen und scharfe Höhen nur dort, wo sie aus ihrer Umgebung herausragen. Der Filter hebt nie an, behandelt beide Kanäle gleich und glättet seine Bewegungen über Zeit und Frequenz. Unterhalb von 3 kHz steigt die Schwelle, damit Stimme und Melodie unberührt bleiben. Mit getrennten Spuren arbeitet er auf Gesang und Begleitung, bei den Drums mit halber Stärke.

`booming.rs` ergänzt ihn zwischen 80 und 500 Hz. Die Stufe senkt Töne, die ihre Umgebung anhaltend überragen, also dröhnen. Sie vergleicht neun Bänder im Terzabstand mit der lauteren Seite ihrer Umgebung. Die Oktave darüber zählt dazu, Töne mit kräftigen Obertönen bleiben deshalb unberührt. Unter 200 Hz steigt die Schwelle um 3 dB je Oktave, unterhalb von etwa 80 Hz greift die Stufe nicht ein. So behalten Kick und Bass ihr Fundament. Sie arbeitet nur auf dem Gesamtklang, denn ob ein Ton dröhnt, entscheidet erst der ganze Mix, und der Grundton einer einzelnen Stimme ragt immer heraus.

`deesser.rs` ergänzt „Stark“ auf der getrennten Gesangsspur und dämpft Zischlaute. Ein Hochpass bei 4,5 kHz trennt die Höhen vom Körper der Stimme. Kommen die Höhen dem Pegel der ganzen Stimme näher als 8 dB, senkt die Stufe nur die Höhen, um zwei Drittel des Überschusses und höchstens um 6 dB, mit 1 ms Attack und 60 ms Release. Vokale und Worte behalten ihren Pegel. Beide Kanäle teilen einen Detektor, die Stufe hat keine Verzögerung. Sie läuft hinter dem Spektralfilter der Spur und nur, wenn der Gesang nicht still ist. „Sanft“, die Stereosumme und der Spektralfilter im Mixer haben keinen De-Esser. Master und Vorhören bauen die Stufen beide über `track_plan.rs` und klingen deshalb gleich. Das Ergebnis nennt den De-Esser nicht eigens, wie es auch den Spektralfilter nur als Einstellung führt.

DEESSER_TABLE

### Spitzengrenze

Der Limiter schätzt Spitzen zwischen den Samples aus den 64 umliegenden Werten. Für Musik genügt das, die Grenze von −1 dBTP hat dafür 0,2 dB Reserve. Ein Test prüft sie mit der exakten Interpolationsformel an kurzen Wechselfolgen, die zwischen den Samples weit überschwingen.

Künstliche Signale können die Grenze überschreiten. Wechselt das Vorzeichen mit voller Höhe bei jedem Sample, wächst die Spitze mit der Länge der Folge immer weiter, und kein endlicher Filter erfasst sie ganz. Nach 4096 solchen Samples liegt sie rechnerisch bei bis zu +3,2 dBTP. Auch volles Rauschen bis zur höchsten darstellbaren Frequenz kann die Grenze überschreiten.

### Maximizer

Ohne Maximizer bleibt der Master bei der Lautheit seines Presets. Eingeschaltet steigt das Ziel um 3 LU, höchstens bis −9 LUFS, und der Limiter darf 3 dB mehr arbeiten. Die Verfahren unterscheiden sich darin, was mit den Spitzen geschieht. Dahinter arbeitet immer der True-Peak-Limiter, die [Spitzengrenze](#spitzengrenze) gilt also für alle.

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

## Hörvergleich

Für Songs mit Master hält `frontend/mastering/deck.ts` beide Fassungen dekodiert im Speicher, je Songminute und Fassung etwa 20 MB. Ein Wechsel startet die andere Fassung auf derselben Zeitachse genau an dem Sample, das die bisherige erreicht, und blendet 12 ms über. Songs ohne Master spielt weiterhin das Audioelement des Systems. Erhält ein laufender Song seinen ersten Master, lädt der Player ihn deshalb einmal neu und setzt an derselben Stelle fort. Eine Abschnittsschleife und das Ende eines vorgehörten Ausschnitts bleiben dabei erhalten.

Player, Bibliothek und Export verwenden dieselbe Fassung. Es gilt immer der letzte Wunsch: Eine neue Auswahl, das Entfernen des Masters und ein Songwechsel verwerfen, was noch dekodiert wird. Die Bibliothek speichert eine Auswahl erst, wenn sie im Player zu hören ist. Scheitert das Abspielen oder das Speichern, kehrt der Player zur Fassung der Bibliothek zurück, und eine Meldung nennt den Grund. Lässt sich die Fassung der Bibliothek selbst nicht abspielen, hält der Player mit einer Meldung an.

## Daten und Aufträge

`song_masters` hält einen Eintrag je Song und Originaldatei, `songs.master_active` die gehörte Fassung. `Song::listening_path()` liefert die gehörte Datei, `Song::audio_path()` immer das Original. Neue Funktionen, die aus einem Song etwas berechnen, müssen `audio_path()` verwenden.

Der Auftrag `master` läuft in der gemeinsamen Warteschlange und lässt sich dort oder im Dialog abbrechen. Nach einem Neustart beginnt ein unterbrochener Auftrag von vorn. `work.rs` zählt die gelesenen Samples und meldet daraus den Fortschritt beim Rechnen. Die erwartete Menge folgt aus den Längen der Dateien. Spuren, an denen nichts zu ändern ist, zieht sie nach der Messung ab. Die Trennung meldet keinen, der Balken läuft dann ohne Prozentangabe.

Die Dateien heißen abwechselnd `<Master-ID>.master.wav` und `<Master-ID>.remaster.wav`. Reste eines Absturzes überschreibt deshalb der nächste Versuch, und das Entfernen des Masters oder Songs löscht sie mit. Die App sucht nicht nach fremden Dateien im Songordner. Beim Import und Umzug verliert ein Song nur den Verweis auf Masterdateien, die nicht mitgekommen sind. Ein Export darf keine Datei der Bibliothek überschreiben.

## Prüfen

Die normalen Tests verwenden synthetische Signale und keine Modelle. `track_tests.rs` prüft EQ, Kompressor, Ausrichtung auf das Sample, Grenzen und Vorschläge je Spur. Der Hardwaretest trennt mit echtem HTDemucs, mastert zweimal und prüft, dass der zweite Versuch dieselben Spuren nutzt. Die Variablen erklärt [Lokale Stem-Separation](stem-separation.md#prüfen).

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

`passages_for_listening` schreibt je Song die lauteste Stelle einmal als Original (`A`) und dann mit dem Vorschlag (`C`), übertrieben (`D`) und an den Grenzen der Regler (`E`), als 32-Bit-Float-WAV ohne Angleichung der Lautheit. Den Vergleich bei gleicher Lautheit übernimmt die Hörseite. `B`, die Behandlung vor den Vorschlägen, stammt aus einem Build von `main`. Ergebnisse eines Hörvergleichs liegen noch nicht vor. `treatments_change_the_other_tracks` gibt die Messwerte der Tabelle unter [Grenzen](#kompressor-und-eq-je-spur) aus, `profiles_of_real_tracks` die Messwerte der Spuren. `strong_passages_for_listening` schreibt dieselben Stellen mit „Stark“ unter dem Namen aus `MUSIC_MASTER_LABEL`, einmal auf `main` und einmal auf einem Branch gerechnet, etwa als `B-stark` und `C-stark-deesser`. `deesser_on_real_vocals` (Filter `mastering::deesser::listening`) gibt die Messwerte zum [De-Esser](#spektralfilter) aus.
