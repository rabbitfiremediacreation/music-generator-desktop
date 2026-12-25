# ACE-Step-LoRAs mit MLX trainieren

Bezug: Issue #329, Teil von Epic #325. Stand: 25. Dezember 2026. Das Programm liegt in `engines/ace-step-mlx` und ist der Trainer für ACE-Step 1.5 SFT in der App, auf Macs mit Apple Silicon. Dasselbe Programm trainiert auch [XL-SFT](ace-step-xl.md). Alle Zahlen hier gelten für SFT.

`ace-step-mlx` trainiert dieselbe LoRA wie der [Python-Trainer](ace-step.md), aber ohne Python. Es ist in Rust geschrieben und rechnet mit MLX. Aufruf, Ereignisse, Fehlercodes und Arbeitsordner folgen der [Übersicht](README.md).

## Ergebnis

Gemessen auf einem M5 Pro mit 64 GB: zwölf Aufnahmen zu je 20 Sekunden, ganze Aufnahmen, eine je Schritt, Rang 32, Alpha 64, Lernrate 3e-4, Seed 42.

| | Zeit je Schritt (Median) | 1.500 Schritte mit Vorbereitung | Spitzenspeicher |
| --- | --- | --- | --- |
| **`ace-step-mlx`** | **0,152 s** | **4 min 6 s** | **5,9 GB** |
| `ace-step-mlx` ohne Matrixeinheiten (Fassung für macOS 14) | 0,286 s | rund 7,5 min (aus 60 Schritten hochgerechnet) | 5,9 GB |
| Python wie ausgeliefert | 0,384 s | rund 10 min (aus 100 Schritten hochgerechnet) | 13,0 GB |
| Python ohne Gradient Checkpointing | 0,270 s | rund 7 min (aus 70 Schritten hochgerechnet) | 8,1 GB, Aufnahmen schon vorbereitet |
| `ace-train` ohne Tensor-API | 0,47 s | 12 min 32 s | 9,8 GB |
| `ace-train` ohne Tensor-API, mit `mm` | 0,346 s | rund 9 min (aus 72 Schritten hochgerechnet) | nicht gemessen |

- **Gegenüber Python wie ausgeliefert dauert ein Schritt 60 % kürzer,** gegenüber Python ohne Checkpointing 44 %.
- **Der Python-Trainer verschenkt Zeit:** Er berechnet jede Schicht doppelt, um Speicher zu sparen. Bei kurzen Aufnahmen ist das unnötig. Der faire Vergleich ist deshalb die Zeile ohne Gradient Checkpointing.
- **`ace-train` hat eine billige Reserve:** Mit dem Rückwärtsweg `mm` statt `outprod` dauert ein Schritt 26 % kürzer, bei denselben Verlusten in allen sechs Epochen. Dafür muss man in `bwd_apply` (`tools/ace-train.cpp`) die Regel überspringen, die ab dem M5 `outprod` erzwingt. Das Ziel von 0,35 s ist damit knapp erreicht, MLX braucht aber nur die Hälfte.

### Lange Aufnahmen und große Ränge

Aus einem Song von vier Minuten lernt jeder Schritt einen Abschnitt von 32 Sekunden:

| Einstellung | Zeit je Schritt | Spitzenspeicher |
| --- | --- | --- |
| Rang 32 | 0,25 s | 7,1 GB |
| Rang 32, Batch 4 | 0,95 s | 7,4 GB |
| Rang 256 | 0,32 s | 10,0 GB |
| Rang 256, Fassung für macOS 14 | 0,58 s | 10,0 GB |

Ganze vier Minuten am Stück bräuchten 3,8 bis 4,1 s je Schritt.

**Grenzen in der App:** gesperrt unter 16 GB, Warnung unter 24 GB. Mit den Voreinstellungen passen 7,1 GB auf einen Mac mit 16 GB, mit Rang 256 wird es eng. Auf einem solchen Mac wurde nicht gemessen, deshalb bleibt die Warnung.

**Platz auf der Platte:** Je Rang braucht ein Zwischenstand 2,76 MB, der Zustand des Optimierers 5,51 MB. Beim Speichern gibt es ihn kurz doppelt.

## Entscheidungen

- **Gewichte aus dem Modellordner:** Der Trainer liest `acestep-v15-sft-BF16.gguf`, `vae-BF16.gguf` und `Qwen3-Embedding-0.6B-Q8_0.gguf` und prüft Name und genaue Größe. Decoder und VAE sind Bit für Bit die Originale, die Stille steckt im Decoder.
- **Tokenizer aus der GGUF:** Wortschatz und Verbindungen stehen dort vollständig. Die Regeln drumherum sind in `src/prepare/words.rs` nachgebaut. Es muss also nichts zusätzlich geladen oder mitgeliefert werden.
- **Textencoder in Q8 statt BF16:** Seine Ausgaben weichen um 4,3 % ab. Auf den Verlust hat das keinen messbaren Einfluss, siehe [Qualität](#qualität). Dieselbe Datei liest `ace-server` beim Erzeugen, die LoRA lernt also mit den Texten, die sie später bekommt.
- **Abschnitte statt ganzer Songs:** Aufnahmen bis 32 Sekunden lernt der Trainer ganz. Aus längeren nimmt jeder Schritt einen anderen Abschnitt, je ein Fünftel davon Anfang und Ende. So hängen Speicher und Zeit nicht von der Songlänge ab. Ausschnitte in Datensätzen dürfen 5 bis 300 Sekunden lang sein, der Vertrag erlaubt 600.
- **Abschnitte schaden dem Stil nicht:** In [einem Lauf mit Hardtekk](hardtekk.md#ganze-titel-statt-ausschnitte) schnitten ganze Titel bei den zurückgehaltenen Aufnahmen so gut ab wie Ausschnitte zu 30 Sekunden.
- **Was dabei offen ist:** Der Text beschreibt weiter den ganzen Song, samt Songtext und Gesamtlänge. Ob der Trainer Gesang und Songaufbau aus Abschnitten so gut lernt wie aus ganzen Songs, ist **nicht geprüft**.
- **Zwei Fassungen,** wie bei der Flash-Engine: `trainer` für macOS 14 und `macos26/trainer` für macOS 26.2 mit Matrixeinheiten. `src-tauri/src/mlx_build.rs` wählt.
- **Eigene Kiste:** Was nichts mit MLX zu tun hat, liegt in `engines/training-kit`.

## Gradienten

Referenz ist PyTorch in F32 auf der CPU, verglichen wurden alle 384 Tensoren an drei Ziehungen mit einer fertig trainierten LoRA. Die Grenze war 1 % relative L2-Abweichung.

| Rechnung | Abweichung gesamt | größte je Tensor |
| --- | --- | --- |
| `ace-step-mlx` in F32, ohne Matrixeinheiten | 0,001 % | 0,006 % |
| **`ace-step-mlx`, Fassung für macOS 26.2** | **0,14 bis 0,30 %** | **0,96 %** |
| **`ace-step-mlx`, Fassung für macOS 14** | **0,15 bis 0,28 %** | **0,74 %** |
| zum Vergleich: alles in BF16 | 4,6 bis 7,6 % | 48 % |
| zum Vergleich: Python-Trainer (BF16 auf MPS) | 21 bis 25 % | 194 % |

Beide Fassungen rechnen mit den Gewichten aus dem Modellordner. Die Portierung stimmt also, und der Rest ist Rundung. Die größten Abweichungen liegen bei `q_proj` und `k_proj` der Kreuzaufmerksamkeit. Dort sind die Gradienten klein, und dieselbe Rundung wiegt mehr.

## Was den Schritt schnell macht

Jede Zeile ändert eine Sache. Die Abweichung gilt für das Training in dieser Fassung.

| Hebel | vorher | nachher | Abweichung | Speicher | Entscheidung |
| --- | --- | --- | --- | --- | --- |
| Matrixeinheiten des M5 (Bauziel macOS 26.2) | 0,267 s | 0,123 s | gleich, 4,6 bis 7,6 % | 5,1 GB | behalten |
| Nur große Produkte in BF16, alles dazwischen F32 | 0,123 s | 0,157 s | 1,6 bis 2,0 % | 6,0 GB | behalten |
| Diese Produkte in F16, jede Zeile auf Höchstwert 1 skaliert | 0,157 s | 0,165 s | 0,20 bis 0,24 % | 6,1 GB | behalten |
| F16 überall, ohne Skalierung | | 0,25 s, nur Gradienten, ohne Matrixeinheiten | über 70 %, teils NaN | 4,5 GB | verworfen |
| Rechenschritt übersetzen (`compile`) | 0,190 s | 0,160 s | Verlust gleich | gleich | behalten |
| Nächsten Schritt einreihen, während einer läuft | 0,167 s | 0,160 s | Verlust gleich | gleich | behalten |
| Attention mit fertigem Gradienten von MLX | 0,176 s | 0,160 s | gleich, mit BF16 geprüft | gleich | behalten |
| Schichten doppelt berechnen | 0,155 s | 0,195 s | keine | 5,4 → 4,2 GB, nur Gradienten | entfallen, Abschnitte halten den Speicher klein |
| Zwischenspeicher von MLX 4 statt 1 GB | 0,155 s | 0,148 s | Verlust gleich | 6,1 → 6,2 GB | verworfen, bei vielen Songlängen bis 3 GB mehr |
| kein Zwischenspeicher | 0,160 s | 0,252 s | Verlust gleich | 5,7 GB | verworfen |
| Gewichte nach Name und Größe statt Prüfsumme prüfen | 3,1 s | 0,2 s je Lauf | keine | gleich | behalten, die App kennt die Prüfsumme vom Download |

- **Der gleiche Stand schwankt zwischen 0,154 und 0,174 s,** vermutlich weil auf dem Mac nebenher gebaut wurde. Vergleiche gelten nur innerhalb einer Zeile.
- **Dropout kostet 0,011 s je Schritt** und bleibt, weil Python es auch nutzt.
- **MLX baut die Kerne für die Matrixeinheiten nur mit Bauziel macOS 26.2.** Mit Ziel 14.0 fehlen sie ohne Fehlermeldung.
- **`MLX_ENABLE_TF32` ist im Programm abgeschaltet.** Sonst rechnen die Matrixeinheiten auch F32 ungenau, mit bis zu 3,5 % Abweichung.

## Qualität

1.500 Schritte mit denselben zwölf Aufnahmen und Einstellungen. Der Verlust stammt für alle LoRAs aus derselben Messung mit festem Rauschen im Python-Referenzpfad:

| | trainierte Aufnahmen | zurückgehaltene Aufnahmen |
| --- | --- | --- |
| ohne LoRA | 0,265 | 0,297 |
| Python-Trainer | 0,080 (−70 %) | 0,339 (+14 %) |
| **`ace-step-mlx`, Schritt 1.500** | **0,072 (−73 %)** | **0,344 (+16 %)** |
| `ace-step-mlx`, Schritt 1.000 | 0,082 (−69 %) | 0,325 (+9 %) |
| `ace-train` | 0,097 (−63 %) | 0,368 (+24 %) |

`ace-step-mlx` lernt also mindestens so stark wie Python und überanpasst ähnlich. Mit [echter Musik](hardtekk.md#mit-dem-mlx-trainer) ist es genauso, wenn der Vergleich in F32 rechnet. Unterschiede dieser Größe können vom Zufall eines einzelnen Laufs kommen.

- **Der Q8-Textencoder schadet nicht:** Mit Originalgewichten trainiert waren es 0,072 und 0,345. Auch mit Q8-Texten gemessen bleibt es bei 0,072 und 0,345.
- **Die Umrechnung der Abtastrate zählt bei diesen Testklängen:** Aus denselben Aufnahmen, mit einem steileren Filter auf 48 kHz gebracht, entstand eine LoRA mit 0,111 statt 0,072. Die Klänge sind harte Rechteckwellen mit viel Höhen, die Latents wichen 10 bis 14 % ab. Vergleiche gelten nur mit denselben WAV-Dateien.

**In der App-Engine,** gemessen vor der Umstellung auf GGUF: `ace-server` rechnet alle 192 Matrizenpaare ein und überspringt keines. Der Abstand des mittleren Mel-Spektrums zum Trainingsklang, kleiner heißt ähnlicher:

| Beispiel | ohne LoRA | Python | `ace-step-mlx` |
| --- | --- | --- | --- |
| nah am Training | 17,6 dB | 8,2 dB | 6,5 dB |
| Ballade mit Triggerwort | 16,8 dB | 9,3 dB | 6,4 dB |
| Ballade ohne Triggerwort | 17,0 dB | 9,8 dB | 7,7 dB |
| mit Songplan | 10,6 dB | 8,3 dB | 7,6 dB |

Das ist ein Seed je Beispiel und ersetzt das Hören nicht. **Angehört hat die Proben noch niemand.** Auch ohne Triggerwort klingt die Ballade nach dem Training, das ist beim Python-Trainer genauso.

## Zurückgehaltene Aufnahmen messen

Der Trainer hält die [Regeln des Vertrags](README.md#zurückgehaltene-aufnahmen) ein und misst `held_out` am Anfang jedes Laufs und nach jedem Zwischenstand. Der Code steht in `src/train/held_out.rs`.

- **Was er misst:** den mittleren Verlust mit Texten und ohne Dropout. Rauschen, Abschnitte und Zeitpunkte hängen nur von einem festen Seed ab, nicht vom Seed des Trainings. So sind auch zwei Trainings mit denselben Aufnahmen vergleichbar.
- **Zeitpunkte:** Sie sind gleichmäßig über die Verteilung gelegt, aus der auch das Training zieht. Wenige Ziehungen reichen deshalb für einen ruhigen Wert.
- **Aufwand:** Eine Ziehung dauert ein Drittel eines Schritts. Je acht Schritte zwischen zwei Zwischenständen gibt es höchstens eine, das hält das Messen bei etwa 5 % der Trainingszeit. Alle Aufnahmen bekommen gleich viele, höchstens sechs. Sind es zu viele Aufnahmen, misst er eine gleichmäßige Auswahl.
- **Wann es mehr wird:** Die Messung am Anfang kommt immer dazu. Bei sehr kurzen Trainings fällt sie ins Gewicht.
- **Umrechnen kommt hinzu:** Jede zurückgehaltene Aufnahme wird wie eine trainierte vorbereitet, 1,8 s je 30 Sekunden Musik.

Gemessen auf dem M5 Pro mit [47 trainierten und 12 zurückgehaltenen Ausschnitten](hardtekk.md) zu 30 Sekunden, Zwischenstand alle 250 Schritte: 24 Ziehungen in 1,9 s, zusammen 3,9 % der Trainingszeit bei 1.500 Schritten.

**Ohne Einfluss auf das Training:** Je 100 Schritte mit Messung, ohne Messung und mit SIGTERM nach Schritt 65 ergeben dieselbe LoRA, Bit für Bit, auch am Zwischenstand 50. Der fortgesetzte Lauf meldet an den gemeinsamen Schritten dieselben Werte.

## Geprüft am Programm

- Zwölf Schritte am Stück und zwölf Schritte mit Abbruch ergeben dieselbe LoRA, Bit für Bit. Das gilt für SIGTERM und für das Schließen von stdin. Nach einem Abbruch bei Schritt 7 war Schritt 9 gesichert, weil die GPU den nächsten Schritt schon rechnet. Der Exit-Code ist 143. Geprüft mit kurzen Aufnahmen und einem Song von vier Minuten.
- Endet die App hart, ist der Trainer nach spätestens 1,2 Sekunden weg und hat seinen Schritt gesichert.
- Der [Test der ganzen Kette](auftraege.md#ace-step-die-ganze-kette) besteht mit dem echten `ace-server`.
- Geänderte Optionen ergeben `checkpoint_mismatch`. Fehlende, beschädigte, zu kurze und zu lange Aufnahmen, unbekannte Optionen und fehlende Gewichte ergeben die vorgesehenen Fehlercodes.
- Die Zufallszahlen sind andere als in Python. Derselbe Seed ergibt also eine gleichwertige, aber nicht dieselbe LoRA.
- Die Vorbereitung weicht vom Zwischenspeicher des Python-Trainers um 0,04 % (Audio) und 4,4 bis 4,5 % (Texte) ab.

## Bauen und prüfen

```
node scripts/desktop/flash-mlx-source.mjs
cd engines/ace-step-mlx
cargo build --release
cargo test --release
```

Das Plug-in der App bauen und prüfen, beide Fassungen: `node scripts/desktop/prepare-training.mjs`. Dafür braucht es ein SDK ab macOS 26.2.

**Zu jedem Wechsel von MLX gehört die Prüfung der Gradienten,** für SFT und XL-SFT. Sie braucht Gewichte, eine trainierte LoRA und eine Referenz. Die Referenz schreibt `reference.py` mit der Umgebung des Python-Trainers und dem Paket `gguf`. Den Vergleich macht `src/train/proof.rs`. Ein zweiter Test vergleicht das Klangbeispiel, das für Songs ohne Vorlage steht:

```
python reference.py <Modelldatei.gguf> <work/cache eines Trainings> <LoRA> <Referenz>
ACE_BASE=<Modellordner> ACE_MODEL=<Familie, ohne Angabe SFT> ACE_ADAPTER=<LoRA> ACE_REFERENCE=<Referenz> \
  MLX_ENABLE_TF32=0 cargo test --release -- --ignored --nocapture gradients_match the_timbre
```

Die Referenz rechnet in F32 auf der CPU und braucht für SFT rund 11 GB Arbeitsspeicher, für XL-SFT rund 25 GB.

## Nicht geprüft

- **Macs vor dem M5** und Macs mit weniger als 64 GB. Die Fassung für macOS 14 lief nur auf dem M5 Pro mit macOS 26, dort ohne Matrixeinheiten.
- macOS vor 26
- Musikalische Qualität mit echten Aufnahmen: Beurteilt ist nur [der Kick bei Hardtekk](hardtekk.md#hörurteil), an drei Beispielen.
- Gesang
- Messen mit Batch über 1 und auf anderen Macs
- XL-Base und XL-Turbo, siehe [XL-SFT](ace-step-xl.md)
