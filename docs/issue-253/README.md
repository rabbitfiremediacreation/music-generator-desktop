# Neuer Text auf vorhandener Melodie: Machbarkeit (#253)

Stand: 18.12.2026, Code-Stand `9e6858e`. Auf Grundlage dieses Berichts gibt es den Weg inzwischen als experimentellen Labs-Schalter, siehe [Stem-Separation](../stem-separation.md#labs-neuer-text-auf-vorhandener-melodie).

## Empfehlung

**Aus 0.4.0 herausnehmen und verschieben.** Mit den hier installierten Modellen entsteht entweder der neue Text oder die alte Melodie, fast nie beides. Von 99 Aufnahmen mit Vorlage erfüllte eine beide Grenzwerte.

Für 0.4.0 lohnt höchstens ein kleiner Schritt: Der Remix übernimmt Tonart, Tempo und Taktart des Bibliothekssongs. Das ist kein Textaustausch, behebt aber wahrscheinlich einen Teil der verschobenen Tonlagen.

Vor einer neuen Entscheidung sollte MuLaCover denselben Test durchlaufen. Es ist schon eingebaut, aber auf diesem Mac nicht geladen.

## Belegt: Was die App heute kann

| Baustein | Stand | Fundstelle |
|---|---|---|
| Quellaudio | Bibliothekssong oder WAV, auch per Drag-and-drop | `frontend/react/generation/RemixForm.tsx`, `src-tauri/src/reference_audio.rs` |
| Lyrics und Gesangssprache | gehen unverändert an `/synth` | `src-tauri/src/engine/generation.rs:171-174` |
| Cover-Stärke | Vorgabe 0,2 für „Cover“, 0,4 für „Close“; im Formular von 0 bis 1 einstellbar | `generation.rs:182`, `AceInferenceFields.tsx:104` |
| „Close“ | nutzt das Quellaudio zusätzlich als Klangreferenz | `generation.rs:198` |
| Tonart, Tempo, Taktart | Backend reicht sie durch, das Remix-Formular sendet sie nicht | `src-tauri/src/engine/ace.rs:35-49,433`, `RemixForm.tsx`, `submit()` |
| Gesang trennen | HTDemucs und Mega 53 (Lead/Backing) sind nutzbar | `docs/stem-separation.md` |
| Erzeugte Spur im Mixer | Ebenen lassen sich prüfen und veröffentlichen | `src-tauri/src/stems/layer.rs`, `model_layer.rs` |
| MuLaCover | nimmt WAV mit klarem Gesang, eigenen Text und Stil; erzeugt den ganzen Song neu | `docs/mulacover.md`, `src-tauri/src/engine/mulacover.rs` |

Die technische Kette aus dem Issue ist also weitgehend vorhanden. Es fehlt das Modell, das Text und Melodie zugleich hält.

Seit der Recherche vom 29.11. kamen dazu: Songverlängerung (#250), Mega 53 (#189), natives HTDemucs auf Apple Silicon, LoRA für alle Familien. #184 (Milestone 0.5.0) und #251 (0.6.0) sind offen. **#184 ist keine Voraussetzung**, weil die Gesangstrennung schon funktioniert. #251 wäre nur für einen notenbasierten Weg wie DiffSinger nötig.

## Gemessen: Hörtest

### Aufbau und Abweichung vom Issue

- **ACE-Step 1.5 Turbo ist hier nicht installiert und wurde nicht getestet.** Ersatz: ACE-Step 1.5 SFT Q8 und XL-SFT BF16, mit denselben Anfragefeldern wie der Remix der App, 50 Schritten (App-Vorgabe 30) und Engine `b7ba6d9`.
- Material: zwei selbst erzeugte Refrains (A und B), je 24 s, 92 BPM, G-Dur, eigener Text.
- Ähnlich lang (8/8/8/8 Silben): „Ich koche Suppe auf dem Herd / und draußen fällt der erste Schnee / Der Hund hat sich schon oft beschwert / und schläft jetzt auf dem Kanapee“
- Kürzer (4/4/4/4): „Heut bleib ich hier / Es regnet sehr / Komm doch zu mir / Das Haus ist leer“. Das ist Umgangssprache, **keine Mundart**.
- Wortfehler: Whisper large-v3-turbo und Apple-Spracherkennung auf dem getrennten Gesang. Für die Grenzwerte zählt der bessere Wert. Whisper hängt an stille Enden teils erfundene Sätze an.
- Melodie: Anteil der gemeinsam gesungenen Zeit, in der die Tonhöhe höchstens einen Halbton abweicht. Oktavlage, feste Transponierung und bis 300 ms Versatz sind verziehen.
- Grenzwerte: höchstens 25 % Wortfehler, mindestens 70 % Melodie. Ich habe sie nach Sicht der Daten gewählt. Sie sind eine Lesehilfe, kein Qualitätsurteil.

### Ergebnis

Mittelwerte, Wortfehler als Whisper / Apple. Werte über 100 % entstehen durch zusätzlich erkannte Wörter.

| Weg | Vorlage, Text | Aufnahmen | Wortfehler | Melodie |
|---|---|--:|--:|--:|
| Kontrolle ohne Vorlage, SFT | ähnlich lang | 3 | 17 / 13 % | 33 % (Zufall; gegen B 41 %) |
| „Cover“ 0,2 (App-Vorgabe), SFT | A ganz, ähnlich | 2 | 66 / 64 % | 58 % |
| „Close“ 0,4 (App-Vorgabe), SFT | A ganz, ähnlich | 2 | 98 / 86 % | 96 % |
| „Close“ 0,4, XL | A ganz, ähnlich | 2 | 90 / 88 % | 95 % |
| „Cover“ 0,5, SFT | A nur Gesang, ähnlich | 8 | 48 / 48 % | 57 % |
| „Cover“ 0,5, XL | A nur Gesang, ähnlich | 4 | **28 / 33 %** | 58 % |
| „Cover“ 0,5, XL, mit Tonart und Tempo | A nur Gesang, ähnlich | 4 | 41 / 30 % | 65 % |
| „Cover“ 0,5, SFT | B nur Gesang, ähnlich | 8 | 79 / 82 % | 68 % |
| „Cover“ 0,5, XL | B nur Gesang, ähnlich | 4 | 52 / 63 % | 74 % |
| „Cover“ 0,5, XL, mit Tonart und Tempo | B nur Gesang, ähnlich | 4 | 56 / 56 % | 74 % |
| „Cover“ 0,5, SFT | A nur Gesang, kürzer | 8 | 94 / 67 % | 58 % |
| „Cover“ 0,5, XL | A nur Gesang, kürzer | 4 | 75 / 63 % | 60 % |
| Flow-Edit (Versuch), SFT, 11 Einstellungen | A ganz, ähnlich | 11 | 84–100 / 84–92 % | 98–100 % |

1. **„Close“ und Flow-Edit singen den alten Text weiter.** Die Melodie bleibt, oft mit den Originalwörtern oder Silbensalat.
2. **„Cover“ singt eher den neuen Text, hält die Melodie aber nur lose.** Sie liegt über dem Zufallswert.
3. **Der beste Weg ist isolierter Gesang mit XL-SFT bei Stärke 0,5.** Von 16 Aufnahmen mit ähnlich langem Text erreichten 7 den Textgrenzwert, 9 den Melodiegrenzwert und eine beide (24 / 28 % Wortfehler, 76 % Melodie).
4. **Beim kürzeren Text erreichte keine von 31 Aufnahmen beide Grenzwerte**, unabhängig vom Weg.
5. **Einige Aufnahmen sind transponiert**, meist um einen Tritonus. Sie passen dann nicht zur Originalbegleitung. Mit Tonart und Tempo verschwand das bei B (1 von 4 auf 0 von 4), bei A blieb ein Fall von 4 um einen Halbton verschoben.
6. Ein Rendering von 24 s dauerte meist rund 10 s (SFT) oder 17 s (XL), inklusive Modellstart. Auf dem Rechner lief anderes mit, also nur ein Richtwert.

**Nachtest mit der Anfrage der Labs-Funktion:** XL-SFT mit Tonart und Tempo, aber allgemeinerem Stiltext ohne „German“ und „female“, je 4 Aufnahmen (nicht in der Tabelle und im Diagramm enthalten). A ähnlich lang: 44 / 50 % Wortfehler, 63 % Melodie. B ähnlich lang: 53 / 59 %, 78 %. A kürzer: 75 / 78 %, 60 %. Eine der 12 Aufnahmen erfüllte beide Grenzwerte (B, 20 % und 76 %). Das liegt in der Größenordnung der früheren Werte, bei A mit etwas mehr Textfehlern.

Flow-Edit stammt aus ACE-Step 1.5 Upstream und fehlt in der gepinnten Engine. Ich habe es nur in einer Kopie außerhalb des Repositorys nachgebaut. Ein Fehler in meinem Nachbau ist nicht ausgeschlossen. Die Upstream-Version in PyTorch habe ich nicht ausgeführt.

Alle Einzelwerte samt erkanntem Text: [messwerte.csv](messwerte.csv). Diagramm: [text-gegen-melodie.html](text-gegen-melodie.html).

### Hörproben

„Mit Begleitung“ heißt: neuer Gesang, auf die Lautstärke des Originals gebracht, über der getrennten Originalbegleitung. Die Beispiele 05 bis 08 sind die besseren Aufnahmen, nicht der Durchschnitt. Die Audiodateien (rund 6 MB) liegen nicht im Repository, damit es klein bleibt.

| Hörprobe | Inhalt | Wortfehler W/A | Melodie |
|---|---|--:|--:|
| `00-original-a`, `00-original-b` | Originalrefrains | 4/13 %, 0/9 % | |
| `01-neuer-text-ohne-vorlage` | Kontrolle: neuer Text, freie Melodie | 16/20 % | 33 % |
| `02-app-cover-standard` | heutiger Remix „Cover“ | 32/28 % | 50 % |
| `03-app-close-standard` | heutiger Remix „Close“ | 96/88 % | 97 % |
| `04-flow-edit` | Flow-Edit-Versuch | 84/84 % | 100 % |
| `05-a-sft-aehnlich-*` | SFT, Text gut, Melodie lose | 24/12 % | 58 % |
| `06-a-xl-tonart-aehnlich-*` | XL mit Tonart, Melodie besser, Text schwächer | 44/40 % | 86 % |
| `07-b-xl-tonart-aehnlich-*` | XL mit Tonart, einzige Aufnahme über beiden Grenzwerten | 24/28 % | 76 % |
| `08-a-xl-kurz-*` | XL, kürzerer Text | 33/33 % | 64 % |

Nicht gemessen: Klangqualität, Natürlichkeit, Betonung, Ähnlichkeit der Stimme. Das muss ein Mensch hören.

## Belegt: Kandidaten

| Kandidat | Deutsch | Lizenz | Aufwand und Größe | Urteil |
|---|---|---|---|---|
| ACE-Step 1.5 Turbo | ja | MIT | eingebaut; Q8 2,55 GB, BF16 4,79 GB | ungetestet; Flow-Edit unterstützt Upstream für Turbo nicht |
| ACE-Step 1.5 SFT / XL-SFT | ja | MIT | eingebaut | gemessen, nicht zuverlässig |
| **MuLaCover** | nicht angegeben | Gewichte **und Ausgaben** nichtkommerziell | eingebaut; 8,22 GB, nur macOS arm64, ab 64 GB RAM | **nächster Test** |
| Chiaki (DiffSinger), jetzt v1.8.1 | ja | eigene Bedingungen, Namensnennung, keine Gewichtsextraktion | 0,45 GB; neue Laufzeit, Noten und Phoneme nötig | präziseste Steuerung, aber fremde Stimme und größtes Vorhaben |
| ACE-Step v1 `only_lyrics` | ja | Apache-2.0 | rund 8,3 GB, eigene Laufzeit | laut Upstream für kleine Änderungen, etwa eine Zeile |
| YingMusic-Singer-Plus (neu) | nein, nur Chinesisch/Englisch | CC BY 4.0, VAE mit Stability-Lizenz | ab 2,9 GB, neue Laufzeit | passt funktional am besten, Sprache fehlt |
| SoulX-Singer (neu) | nein, Chinesisch/Englisch/Kantonesisch | Apache-2.0 | 1,17 GB + 0,46 GB, audio.cpp | Sprache fehlt |
| Tencent AuK (neu) | nicht angegeben | MIT | 6,1 GB plus Zusatzmodelle, 24 kHz mono | beobachten |
| ACE Music v1 Flash (neu) | ja | Community-Lizenz mit Sonderregeln für Musik-Apps; Transkription CC BY-NC | rund 13 GB | erst Lizenz klären |

MuLaCovers Paper nennt für menschliche Aufnahmen eine Phonemfehlerrate von 0,12 gegenüber 0,36 bei ACE-Step 1.5. Das sind Herstellerangaben, nicht für Deutsch. Die Richtung passt zu meinen Messungen.

Quellen: [ACE-Step 1.5](https://github.com/ace-step/ACE-Step-1.5) · [Cover im Tutorial](https://github.com/ace-step/ACE-Step-1.5/blob/main/docs/en/Tutorial.md) · [Flow-Edit, Upstream #1156](https://github.com/ace-step/ACE-Step-1.5/issues/1156) · [ACE-Step-GGUF](https://huggingface.co/Serveurperso/ACE-Step-1.5-GGUF) · [MuLaCover-Paper](https://arxiv.org/abs/2610.26684) · [MuLaCover-Code](https://github.com/HeartMuLa/MuLaCover) · [MuLaCover-GGUF](https://huggingface.co/audio-cpp/audio.cpp-gguf) · [Chiaki](https://huggingface.co/chiakic/chiaki-diffsinger) · [ACE-Step v1](https://github.com/ace-step/ACE-Step) · [audio.cpp](https://github.com/0xShug0/audio.cpp)

## Kleinster sinnvoller Produktschnitt

**Für 0.4.0, optional:** Der Remix eines Bibliothekssongs sendet dessen `keyscale`, `bpm` und `timesignature` mit, falls bekannt.

- `frontend/react/generation/RemixForm.tsx`: Felder in `submit()` ergänzen.
- `frontend/react/app.test.tsx` oder ein eigener Formulartest: gesendete Felder prüfen.
- `src-tauri/src/engine/generation.rs`: voraussichtlich nur ein Test, weil `overlay_runner_fields` die Felder schon übernimmt.

Offen ist, ob jemand beim Remix bewusst Tempo oder Tonart ändern will. Deshalb nur für „Cover“ und „Close“.

**Später, erst nach einem bestandenen Modelltest:** Aktion „Neuen Text singen“ im Stem-Mixer. Gesangsspur als Vorlage, Text eingeben, mehrere Fassungen erzeugen, beste Fassung als Ebene übernehmen.

- `src-tauri/src/stems/model_layer.rs` und `layer.rs`: Cover-Ergebnis als Ebene veröffentlichen.
- `src-tauri/src/engine/generation.rs`: Gesangsspur statt Bibliotheksdatei als Quelle.
- `frontend/react/stems/`: Texteingabe und Auswahl der Fassungen.
- `docs/stem-separation.md`: Grenzen erklären.

Kein Flow-Edit-Patch, kein DiffSinger und keine neue Laufzeit, solange ein Test den Nutzen nicht zeigt.

## Vermutet

- Turbo wird das Grundproblem kaum lösen, weil es denselben Cover-Weg nutzt. Ungeprüft.
- MuLaCover dürfte besser abschneiden, weil es Noten statt Klang als Vorgabe nutzt. Dafür ersetzt es auch die Begleitung.
- Echte Mundart wird schwieriger als das getestete Deutsch. Kein geprüftes Modell nennt Dialekte.
- Echte Aufnahmen mit Hall und Doppelungen werden eher schlechter funktionieren als dieses saubere Material.

## Risiken und offene Punkte

- **Kleine Stichprobe:** zwei künstliche Refrains, ein Stil, eine Stimmlage. Beide Vorlagen stammen aus ACE-Step selbst.
- **MuLaCover passt schlecht zum Wunsch im Issue:** Die Anfrage nennt einen Mini-PC mit AMD-Grafik, MuLaCover läuft in der App nur auf großen Apple-Silicon-Macs. Kommerzielle Nutzung der Ergebnisse braucht eine schriftliche Genehmigung des Herstellers.
- **Rechte:** Neuer Text auf fremder Melodie ist eine Bearbeitung. Die App müsste darauf hinweisen. Das ist keine Rechtsberatung.
- **Parallelität:** Ein früher LM-Lauf von rund 25 s überschnitt sich einmal mit der Engine eines anderen Threads. Danach wartete das Skript auf eine freie GPU.
- **Dokumentation:** `docs/mulacover.md` nennt audio.cpp 0.9.5, gepinnt ist 0.9.7.

### Nächster Test

Dieselben Refrains und Texte mit MuLaCover Q8. Vorschlag für „weitermachen“: Bei mindestens 3 von 4 Aufnahmen je Text höchstens 25 % Wortfehler und mindestens 70 % Melodie, dazu dein Hörurteil. Sonst das Issue auf ein neues Modell warten lassen.

---

Transparenzhinweis: Diesen Bericht hat Claude als Coding-Agent im Auftrag von Frank erstellt.
