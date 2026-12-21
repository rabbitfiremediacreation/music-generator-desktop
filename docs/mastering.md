# Mastering fertiger Songs

**Mastern** in der Bibliothekszeile oder in den Songdetails öffnet den Dialog für einen fertigen Song. Liegt ein Master vor, steht in der Zeile stattdessen ein gefülltes Feld **✓ Master**. Das geht bei jeder Engine mit Audioausgabe. Nichts wird ungefragt gerechnet. Das Original bleibt immer erhalten.

| Einstellung | Wirkung |
| --- | --- |
| Preset | Zielwerte für Klangbalance, Dichte, Breite und Lautheit |
| Grundlage | Stereosumme oder getrennte Spuren |
| Mix anpassen | Gesang, Drums, Bass und übrige Begleitung um je −3 bis +3 dB. Nur mit getrennten Spuren, bei Instrumentals ohne Gesang |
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

Mit der Lautheit **Preset** ist dieser Wert eine Obergrenze. Würde der Limiter die Spitzen zu stark drücken, bleibt der Master leiser. Die übrigen [Lautheitsziele](#lautheitsziele) erreicht die App genau. Alle Werte stehen in `src-tauri/src/mastering/preset.rs`.

Ein fünftes Preset „Club“ gab es nur im Entwurf. Bei gleicher Lautheit war es auf basslastigen Songs kaum von Druckvoll zu unterscheiden, deshalb ging es darin auf.

## Ablauf

1. **Messen** (`profile.rs`): integrierte Lautheit nach ITU-R BS.1770 (Mono zählt als ein Kanal), True Peak mit achtfachem Oversampling, Pegel der Klangbereiche relativ zur Songmitte (500 bis 2500 Hz) und Anteil des Seitensignals.
2. **Spuren behandeln** (`tracks.rs`, nur mit getrennten Spuren): Jede Spur bekommt kleine, gemessene Korrekturen mit Entzerrungen bis 1,5 dB. Auf 14 Testsongs änderte sich der Pegel einer Spur dadurch um höchstens 0,8 dB.
3. **Gesamtklang** (`plan.rs`): Entzerrung, Breite oberhalb von 250 Hz, Spektralfilter, langsame Verdichtung.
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

### Spektralfilter

`resonance.rs` senkt schmale Resonanzen und scharfe Höhen nur dort, wo sie aus ihrer Umgebung herausragen. Der Filter hebt nie an, behandelt beide Kanäle gleich und glättet seine Bewegungen über Zeit und Frequenz. Unterhalb von 3 kHz steigt die Schwelle, damit Stimme und Melodie unberührt bleiben. Mit getrennten Spuren arbeitet er auf Gesang und Begleitung, bei den Drums mit halber Stärke.

`booming.rs` ergänzt ihn zwischen 80 und 500 Hz. Die Stufe senkt Töne, die ihre Umgebung anhaltend überragen, also dröhnen. Sie vergleicht neun Bänder im Terzabstand mit der lauteren Seite ihrer Umgebung. Die Oktave darüber zählt dazu, Töne mit kräftigen Obertönen bleiben deshalb unberührt. Unter 200 Hz steigt die Schwelle um 3 dB je Oktave, unterhalb von etwa 80 Hz greift die Stufe nicht ein. So behalten Kick und Bass ihr Fundament. Sie arbeitet nur auf dem Gesamtklang, denn ob ein Ton dröhnt, entscheidet erst der ganze Mix, und der Grundton einer einzelnen Stimme ragt immer heraus.

### Spitzengrenze

Der Limiter schätzt Spitzen zwischen den Samples aus den 64 umliegenden Werten. Für Musik genügt das, jede Grenze hat dafür 0,2 dB Reserve (`RESERVE_DB` in `maximizer.rs`). Ein Test prüft sie mit der exakten Interpolationsformel an kurzen Wechselfolgen, die zwischen den Samples weit überschwingen.

Künstliche Signale können die Grenze überschreiten. Wechselt das Vorzeichen mit voller Höhe bei jedem Sample, wächst die Spitze mit der Länge der Folge immer weiter, und kein endlicher Filter erfasst sie ganz. Nach 4096 solchen Samples liegt sie rechnerisch bei bis zu +3,2 dBTP. Auch volles Rauschen bis zur höchsten darstellbaren Frequenz kann die Grenze überschreiten.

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

Die Einstellung **Lautheit** wählt, wie laut der Master wird. **Preset** ist der Weg von oben: Lautheit des Presets, mit Maximizer 3 LU mehr, als Obergrenze. Die übrigen Ziele erreicht `level.rs` genau und darf dafür so stark begrenzen, wie es nötig ist. Ohne Maximizer arbeitet dabei der Limiter mit fester Rückkehrzeit allein.

| Ziel | Lautheit | True Peak | Grundlage |
| --- | --- | --- | --- |
| Streaming | −14 LUFS | −1 dBTP | Spotify regelt standardmäßig auf −14 LUFS und empfiehlt höchstens −1 dBTP.[^spotify] |
| Apple Music | −16 LUFS | −1 dBTP | Sound Check in der Musik-App spielt Inhalte mit Lautheitsdaten bei −16 dB ab.[^podcasts] Apple empfiehlt mindestens 1 dB Abstand zur Vollaussteuerung.[^adm] |
| Laut | −9 LUFS | −2 dBTP | Für Master über −14 LUFS empfiehlt Spotify höchstens −2 dBTP, weil die Kodierung sonst verzerrt.[^spotify] |

Apple nennt die −16 dB nur auf der Seite für Podcasts und ohne Einheit. Eine eigene Angabe für Musik gibt es nicht. Für YouTube fand sich keine offizielle Zahl.

[^spotify]: [Spotify for Artists: Loudness normalization](https://support.spotify.com/us/artists/article/loudness-normalization/), abgerufen am 21.12.2026
[^podcasts]: [Apple Podcasts for Creators: Audio requirements](https://podcasters.apple.com/support/893-audio-requirements), Abschnitt zu Lautheitsdaten, abgerufen am 21.12.2026
[^adm]: [Apple Digital Masters, Technology Brief](https://www.apple.com/apple-music/apple-digital-masters/docs/apple-digital-masters.pdf), abgerufen am 21.12.2026

**Suche:** Mit der Verstärkung wächst die Lautheit immer langsamer, weil der Limiter mehr wegnimmt. `reach.rs` rechnet deshalb mehrmals. Der erste Versuch nimmt an, dass nichts begrenzt wird. Danach folgt jeder Versuch der Steigung zwischen den letzten beiden. Bis zu vier Durchläufe, ein Treffer liegt innerhalb von 0,25 LU. Geschrieben bleibt immer der Versuch, der dem Ziel am nächsten kam, notfalls in einem fünften Durchlauf. Das braucht es, weil Mehrband bei sehr starker Verstärkung wieder leiser werden kann. Leisere Ziele brauchen meist einen Durchlauf, Laut in der Messreihe meist zwei bis drei, höchstens vier.

**Bericht:** Das Ergebnis nennt die erreichte Lautheit, den True Peak und die **Begrenzung** (`limiting`). Sie gibt an, um wie viele dB die Verstärkung die lautesten 1 % der 10-ms-Fenster über die Grenze hebt, also wie tief Soft-Clip, Mehrband und Limiter sie zusammen absenken müssen. Dasselbe Maß begrenzt schon die Presets, Ausgewogen erlaubt 2,5 dB, mit Maximizer 5,5 dB.

- Ab 8 dB setzt die App `audible` und warnt vor hörbarer Verzerrung oder hörbarem Pumpen. In der Messreihe blieben alle leichten Master, Streaming und Apple Music unter 4 dB. Bei Laut lagen 10 von 20 Mastern darüber, Soft-Clip nur beim leisen Akustiksong.
- Mehr als 12 dB lässt kein Ziel zu. Reicht das nicht, bleibt der Master leiser, und `reached` ist `false`. Ein Ziel gilt als erreicht, wenn die Lautheit höchstens 0,5 LU daneben liegt.

Die Schwelle von 8 dB ist ein Vorschlag aus der Messreihe und noch nicht durch Hörtests bestätigt.

Gemessen an je 20 Sekunden aus fünf Songs der Bibliothek (Dance, Boom Bap, Jazz, Hardtekk, Akustik, vorher −16,9 bis −12,5 LUFS), Preset Ausgewogen, Spektralfilter aus, Stereosumme. Streaming und Apple Music trafen ihr Ziel mit jedem Verfahren auf 0,2 LU, ohne mehr als 1,6 dB Begrenzung. Für Laut:

| Verfahren | Erreicht | Begrenzung | Absenkung im Mittel | an Anschlägen | 30 bis 80 ms danach | Schwankung |
| --- | --- | --- | --- | --- | --- | --- |
| Limiter allein (Aus) | −9,4 bis −9,0 LUFS | 7,0 bis 12,0 dB | 2,7 bis 6,2 dB | 5,2 bis 9,7 dB | 3,9 bis 8,8 dB | 1,8 bis 2,8 dB |
| Adaptiv | −9,2 bis −9,0 LUFS | 5,4 bis 12,0 dB | 1,5 bis 6,1 dB | 3,6 bis 9,7 dB | 1,5 bis 8,0 dB | 1,1 bis 2,3 dB |
| Soft-Clip | −9,1 bis −8,8 LUFS | 3,6 bis 8,3 dB | 0,1 bis 0,5 dB | 0,5 bis 4,2 dB | 0,1 bis 1,9 dB | 0,1 bis 1,2 dB |
| Mehrband | −10,2 bis −9,1 LUFS | 7,3 bis 12,0 dB | 3,0 bis 7,4 dB | 5,9 bis 12,8 dB | 4,2 bis 11,6 dB | 1,9 bis 4,2 dB |

Die Absenkung vergleicht je 10-ms-Fenster den Pegel des bearbeiteten Songs mal Verstärkung mit dem Master. Anschläge sind Fenster, die 6 dB über dem Mittel der 50 ms davor liegen. Die Schwankung ist die Standardabweichung der Absenkung über alle Fenster bis 30 dB unter dem lautesten. Anders als in der Tabelle oben sind die Werte absolut und nicht auf den üblichen Verlauf bezogen. Keine Spitze lag über −2,2 dBTP.

Soft-Clip erreicht −9 LUFS mit der geringsten Absenkung, weil es Spitzen abrundet, statt den Pegel zu senken. Die dabei entstehenden Obertöne erfasst die Messung nicht. Mehrband verliert bei dieser Verstärkung am meisten und verfehlte das Ziel beim Jazz-Ausschnitt mit −10,2 LUFS. Die App meldet das.

## Hörvergleich

Für Songs mit Master hält `frontend/mastering/deck.ts` beide Fassungen dekodiert im Speicher, je Songminute und Fassung etwa 20 MB. Ein Wechsel startet die andere Fassung auf derselben Zeitachse genau an dem Sample, das die bisherige erreicht, und blendet 12 ms über. Songs ohne Master spielt weiterhin das Audioelement des Systems. Erhält ein laufender Song seinen ersten Master, lädt der Player ihn deshalb einmal neu und setzt an derselben Stelle fort. Eine Abschnittsschleife und das Ende eines vorgehörten Ausschnitts bleiben dabei erhalten.

Player, Bibliothek und Export verwenden dieselbe Fassung. Es gilt immer der letzte Wunsch: Eine neue Auswahl, das Entfernen des Masters und ein Songwechsel verwerfen, was noch dekodiert wird. Die Bibliothek speichert eine Auswahl erst, wenn sie im Player zu hören ist. Scheitert das Abspielen oder das Speichern, kehrt der Player zur Fassung der Bibliothek zurück, und eine Meldung nennt den Grund. Lässt sich die Fassung der Bibliothek selbst nicht abspielen, hält der Player mit einer Meldung an.

## Daten und Aufträge

`song_masters` hält einen Eintrag je Song und Originaldatei, `songs.master_active` die gehörte Fassung. `Song::listening_path()` liefert die gehörte Datei, `Song::audio_path()` immer das Original. Neue Funktionen, die aus einem Song etwas berechnen, müssen `audio_path()` verwenden.

Der Auftrag `master` läuft in der gemeinsamen Warteschlange und lässt sich dort oder im Dialog abbrechen. Nach einem Neustart beginnt ein unterbrochener Auftrag von vorn. `work.rs` zählt die gelesenen Samples und meldet daraus den Fortschritt beim Rechnen. Die erwartete Menge folgt aus den Längen der Dateien. Spuren, an denen nichts zu ändern ist, zieht sie nach der Messung ab. Die Trennung meldet keinen, der Balken läuft dann ohne Prozentangabe.

Die Dateien heißen abwechselnd `<Master-ID>.master.wav` und `<Master-ID>.remaster.wav`. Reste eines Absturzes überschreibt deshalb der nächste Versuch, und das Entfernen des Masters oder Songs löscht sie mit. Die App sucht nicht nach fremden Dateien im Songordner. Beim Import und Umzug verliert ein Song nur den Verweis auf Masterdateien, die nicht mitgekommen sind. Ein Export darf keine Datei der Bibliothek überschreiben.

## Prüfen

Die normalen Tests verwenden synthetische Signale und keine Modelle. Der Hardwaretest trennt mit echtem HTDemucs, mastert zweimal und prüft, dass der zweite Versuch dieselben Spuren nutzt. Die Variablen erklärt [Lokale Stem-Separation](stem-separation.md#prüfen).

```sh
MUSIC_STEM_QA=/path/to/stem-fixtures MUSIC_STEM_QA_RESOURCES=/path/to/resources \
MUSIC_STEM_QA_SUPERVISOR=/path/to/music-engine-supervisor \
  cargo test --manifest-path src-tauri/Cargo.toml --lib \
  separated_tracks_are_made_once -- --ignored
```
