# Partitur aus fremden Songs erkennen: Versuch (#422)

Stand: 19.12.2026. Der Versuch lief außerhalb der App. Im Repository liegt nur diese Auswertung.

## Empfehlung

**Später, nicht jetzt einbauen.** Es entsteht lokal eine Partitur, die der [ABC-Leser der App](../../src-tauri/src/flash/score.rs) annimmt und als MIDI ausgibt. Wenig Korrektur reicht aber nicht:

- Beim Gesang fallen je Songminute 28 bis 116 Notenkorrekturen an, mit ausdrücklich freigegebenen Gewichten 47 bis 170.
- Songparts fehlen ganz. Keiner der Bausteine erkennt Strophe oder Refrain.
- Die Partitur kennt nur ein festes Tempo. Bei frei gespielten Aufnahmen läuft sie bis zu 3,6 s weg.
- Die beiden besten Modelle für Gesang und Akkorde haben keine ausdrückliche Lizenz für ihre Gewichte.

Brauchbar sind Tempo, Takt und Basslinie bei gleichmäßig gespielten Songs. Ein sinnvoller erster Schritt ist deshalb der Bass als MIDI (#251), denn dort sind alle Gewichte freigegeben. Ein Akkordblatt (#382) lohnt erst mit besserer Akkorderkennung.

Neu entscheiden lohnt sich, wenn es ein Gesangsmodell mit klar freigegebenen Gewichten gibt oder die Rechteinhaber von BTC und dem Phonem-Modell zustimmen.

## Ablauf

1. Gesang, Bass und Mischung ohne Schlagzeug mit MVSep Mega 53 trennen, über den vorhandenen Runner der App.
2. Schläge und Taktanfänge mit Beat This! erkennen, Lücken füllen, daraus Tempo und Taktart bestimmen.
3. Akkorde je Schlag, Gesangsnoten und Bassnoten erkennen. Die Tonart folgt aus Akkorden und Melodie (Krumhansl-Profile).
4. Noten auf Sechzehntel runden und als ABC mit zwei Stimmen schreiben.

Zwei Varianten unterscheiden sich bei Akkorden und Gesang:

| | A: Gewichte ausdrücklich freigegeben | B: zusätzlich Gewichte mit offener Frage |
|---|---|---|
| Akkorde | Chroma-Schablonen, ohne trainierte Gewichte | BTC, großes Vokabular |
| Gesang | pYIN mit eigener Notenbildung, ohne trainierte Gewichte | Phonem-Modell von Yong et al. |
| Trennung, Takt, Bass | Mega 53, Beat This!, Basic Pitch | wie A |

## Lizenzen

Geprüft am 19.12.2026 an der Quelle. Keine dieser Angaben ist eine Zusicherung zu Rechten an den Trainingsdaten.

| Baustein | Code | Gewichte | Urteil |
|---|---|---|---|
| [MVSep Mega 53](https://github.com/ZFTurbo/Music-Source-Separation-Training/releases/tag/v1.0.21) | MIT | MIT, vom Autor [bestätigt](https://github.com/ZFTurbo/Music-Source-Separation-Training/issues/245#issuecomment-5834608838) | verwendbar |
| [Beat This!](https://github.com/CPJKU/beat_this/tree/b95c8ab0c58c2d9fcfd40508ae8dffbc05ac4f5c#license) | MIT | MIT, kommerzielle Nutzung und Weitergabe [bestätigt](https://github.com/CPJKU/beat_this/issues/21#issuecomment-6393969027) | verwendbar |
| [Basic Pitch](https://github.com/spotify/basic-pitch/tree/fa5997af0a8210982619003269994a1be25eddf3) | Apache-2.0 | Apache-2.0 laut [Modellkarte](https://huggingface.co/spotify/basic-pitch). [Nachfrage](https://github.com/spotify/basic-pitch/issues/208) zu nichtkommerziellen Trainingsdaten unbeantwortet | verwendbar |
| [librosa](https://github.com/librosa/librosa) (pYIN, Chroma) | ISC, benötigt soxr (LGPL-2.1+) | keine | verwendbar |
| [BTC](https://github.com/jayg996/BTC-ISMIR19/tree/2682317be668032e6e4b269ded36adaa2ad57df0) | MIT | liegen im MIT-Repository, Nachfragen [#14](https://github.com/jayg996/BTC-ISMIR19/issues/14) und [#15](https://github.com/jayg996/BTC-ISMIR19/issues/15) unbeantwortet | erst klären |
| [Phonem-Modell](https://github.com/seyong92/phoneme-informed-note-level-singing-transcription) | MIT | [Release-Datei](https://github.com/seyong92/phoneme-informed-note-level-singing-transcription/releases/tag/0.1.0) im MIT-Repository, keine eigene Angabe | erst klären |
| [HTDemucs](https://github.com/adefossez/demucs#license) | MIT | laut Autor „not clear“, früher [„only for scientific purposes“](https://github.com/facebookresearch/demucs/issues/327#issuecomment-1134828611) | hier nicht verwendet |
| [GAME](https://github.com/openvpi/GAME/releases/tag/v1.0.0) | MIT | CC BY-NC-SA 4.0 | ausgeschlossen |
| [madmom](https://github.com/CPJKU/madmom/blob/main/LICENSE) | BSD | CC BY-NC-SA 4.0 | ausgeschlossen |

SheetSage2 und MERT waren von vornherein ausgeschlossen. Als Ersatz für BTC käme [CREMA](https://github.com/bmcfee/crema) infrage. Der Autor sieht die Gewichte von der [BSD-2-Lizenz gedeckt](https://github.com/bmcfee/crema/issues/42#issuecomment-6825975506). Gemessen ist es nicht.

## Messung mit Flash-Songs

16 Aufnahmen (20 bis 180 s, zusammen 27 Minuten) mit 15 verschiedenen Partituren, acht davon mit Gesang. **Die Partitur ist nur der Plan des Modells, das Audio kann davon abweichen.** pYIN findet im Mittel 85 % der geplanten Gesangsnoten im Audio wieder. Ein Teil der Fehler unten geht also auf Abweichungen im Song zurück.

Vor dem Vergleich ist die Pause am Anfang der Partitur abgezogen, wie in #428. Danach sind Versatz (bis 1,5 s) und Tempo (bis 1 %) je Song an den Klang angepasst. Diese Anpassung nutzt keines der geprüften Modelle. Bei zwei bis drei Instrumentalsongs ist sie unsicher.

| Maß | Mittel (A) | Mittel (B) | Bemerkung |
|---|---|---|---|
| Tempo, höchstens 4 % daneben | 15 von 16 | wie A | einmal halbes Tempo |
| Schläge, F1 bei ±70 ms | 0,92 | wie A | kleines Modell: 0,90 |
| Taktanfänge, F1 bei ±70 ms | 0,84 | wie A | 0,88 ohne die drei Songs im 2/4-Takt, die als 4/4 erkannt wurden |
| Tonart exakt | 13 von 16 | 13 von 16 | |
| Akkorde: Grundton, Zeitanteil | 0,68 | 0,83 | |
| Akkorde: Dur und Moll, Zeitanteil | 0,52 | 0,72 | |
| Takte mit falschem Akkord | 47 % | 24 % | am ersten Viertel jedes Takts geprüft |
| Gesang, Noten-F1 bei ±50 ms | 0,42 | 0,51 | Einsatz und Tonhöhe, ohne Notenende |
| Gesang, Noten-F1 bei ±100 ms | 0,53 | 0,64 | je Song 0,26 bis 0,77 (A) und 0,38 bis 0,86 (B) |
| Gesang in der fertigen ABC, ±100 ms | 0,49 | 0,61 | nach dem Runden auf Sechzehntel |
| Bass passt zum Basston des Akkords | 0,86 | wie A | kein Noten-F1, siehe unten |

Die Gesangswerte sind Mittel über acht Aufnahmen. Eine davon ist nur 20 s lang und hat neun Vergleichsnoten. Basic Pitch erreicht beim Gesang 0,48 bei ±100 ms.

**Bass:** Flash-Partituren haben keine Bassstimme, echte Bassnoten lassen sich daran nicht messen. Ersatzweise ist je Akkord der am längsten klingende Basston mit dem Basston des Akkords verglichen. Außerdem stimmt pYIN auf derselben Spur bei 83 % der Noten mit Basic Pitch überein, ohne Oktave bei 96 %.

**Oktave:** Flash notiert den Gesang eine Oktave höher, als er klingt. Das gilt für alle acht Aufnahmen und ist im Vergleich herausgerechnet. Der MIDI-Export der Partitur klingt beim Gesang deshalb vermutlich eine Oktave zu hoch. Für einen Remix müsste eine erkannte Melodie um eine Oktave nach oben.

## Freie Aufnahmen

Geprüft an den Noten, **nicht nach Gehör**. Bei vier Stücken ist die Melodie allgemein bekannt, bei den anderen beiden ist nur die Plausibilität beurteilt.

| Aufnahme | Lizenz | Ergebnis |
|---|---|---|
| [Silent Night, Catharine Eastman](https://commons.wikimedia.org/wiki/File:Silent_Night_Librivox_2009.ogg) | CC0 | B: Melodie und 3/4-Raster fast vollständig richtig, gehaltene Töne zerfallen. A: viele Halbtonfehler und falsche Tonart |
| [Amazing Grace, US Marine Band](https://commons.wikimedia.org/wiki/File:Amazing_Grace_US_Marine_Band.ogg) | Public Domain (Werk der US-Regierung) | B: Melodie gut erkennbar, Tonart f-Moll statt Des-Dur, Tempo läuft bis 3,6 s weg |
| [Hotaru no Hikari (Auld Lang Syne)](https://commons.wikimedia.org/wiki/File:Hotaru_no_Hikari%28Auld_lang_syne_in_Japan%29.ogg) | Public Domain | Verlauf richtig. Die Aufnahme ist rund 0,4 Halbtöne verstimmt, in B springen die Noten deshalb zwischen D und Es |
| [Go Down Moses, Les Petits Chanteurs de Montigny](https://commons.wikimedia.org/wiki/File:01_-_Go_down_Moses_%28Negro_Spiritual%29.ogg) | CC BY-SA 2.0 | Chor mit freiem Tempo: Anfang erkennbar, danach viele Lücken, Tempo läuft bis 2,2 s weg |
| [The Bottom, Josh Woodward](https://commons.wikimedia.org/wiki/File:Josh_Woodward_-_The_Bottom_%28Short_version%29.ogg) | CC BY 3.0 US | Takt stabil, Akkorde in B plausibel (B, F, Es, c-Moll) |
| [La rupture, David Löhstana](https://commons.wikimedia.org/wiki/File:05_-_La_rupture.ogg) | CC BY 3.0 | Takt stabil, Akkorde in B plausibel (a-Moll, G, F, E). Die Tonart e-Moll passt nicht dazu, a-Moll liegt näher |

## Aufwand

Apple M5 Pro mit 64 GB. Die Zeiten sind wegen paralleler Arbeit auf dem Mac nur grob.

| Schritt | Download | Zeit je Songminute | Prozessspeicher |
|---|---|---|---|
| Mega 53 (GPU) | 1,37 GB, in der App bereits installierbar | 28 s | 2,6 GB, Anteil der GPU nicht gesondert gemessen |
| Beat This! (CPU) | 81 MB, kleines Modell 8 MB | 1 s | 1,1 GB |
| Akkorde: Schablonen / BTC (CPU) | 0 / 12 MB | unter 1 s | 1,5 / 0,8 GB |
| Gesang: pYIN / Phonem-Modell (CPU) | 0 / 106 MB | 10 s / 8 s | 2,2 / 6,6 GB |
| Basic Pitch für den Bass (CPU) | 0,2 MB | unter 1 s | 0,9 GB |

Ein Song von drei Minuten braucht damit rund zwei Minuten, ohne das Laden der Modelle. Zusätzlich zu PyTorch kämen etwa 400 MB Python-Pakete dazu, falls die Bausteine nicht portiert werden.

**Korrekturen beim Gesang:** ergänzte, gelöschte oder geänderte Noten je Songminute in der fertigen ABC (Einsatz ±150 ms), für die sieben längeren Aufnahmen mit Gesang. Variante A braucht 47 bis 170, Variante B 28 bis 116. Mit angenommenen 5 s je Korrektur sind das für drei Minuten Song bei B etwa 7 bis 29 Minuten, bei A 12 bis 43 Minuten. Akkorde, Bass und Songparts kommen hinzu. Mit echten Nutzern ist das nicht gemessen.

## Offen

- Remix mit einer erkannten Partitur, Hörprobe der MIDI-Dateien und Windows oder Linux sind nicht geprüft.
- Triolen, Taktwechsel und Auftakte sind nicht vorgesehen.
- Die Schwellen der gewichtsfreien Bausteine sind nicht optimiert. Variante A kann also noch besser werden.
- Die Lizenz der HTDemucs-Gewichte betrifft auch die [Stem-Trennung der App](../stem-separation.md#modelle-und-laufzeit) und sollte getrennt geklärt werden.
