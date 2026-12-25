# LoRA-Training für ACE-Step 1.5

Bezug: Issue #329, Teil von Epic #325. Stand: 25. Dezember 2026, erste Ausbaustufe ohne Oberfläche, Warteschlange und Datenbank.

Aus eigenen Aufnahmen mit Beschreibungen entsteht eine LoRA für **ACE-Step 1.5 SFT**. Der Weg läuft vollständig lokal auf Apple Silicon. Der Code liegt in `scripts/desktop/training-runtime/ace-step/`.

## Ergebnis in Kürze

- Der Weg funktioniert von der Aufnahme bis zum Song in der App-Engine, ohne Netz während des Trainings.
- Die vorhandene Prüfung der App nimmt die LoRA ohne Änderung an, `ace-server` rechnet alle 192 Matrizenpaare ein.
- Derselbe Prompt mit demselben Seed klingt mit LoRA anders. Ohne LoRA ist das Ergebnis vorher und nachher bitgleich.
- Bei 12 kurzen Aufnahmen übertrugen 400 Schritte den Klang kaum. 1.500 Schritte mit höherer Lernrate übertrugen ihn deutlich, waren aber überangepasst. Ein fallender Verlust allein sagt wenig über das hörbare Ergebnis.
- Ein unterbrochenes Training liefert nach dem Fortsetzen dieselbe LoRA, Bit für Bit.
- `ace-train` erreicht Ähnliches ohne Python und soll den Python-Trainer nach einem Hörvergleich ablösen ([Messung](#ace-train-als-ersatz-für-den-python-trainer)).

## Festgelegte Versionen

| Bestandteil | Quelle | Revision | Lizenz |
| --- | --- | --- | --- |
| Trainer | [ace-step/ACE-Step-1.5](https://github.com/ace-step/ACE-Step-1.5), darin Side-Step (`acestep/training_v2`) | `2e59c9d00d62c86ddb3d3b779203a20663f001f7` | MIT, Modelldateien mit Apache-2.0-Kopf |
| Basismodell | [ACE-Music/acestep-v15-sft](https://huggingface.co/ACE-Music/acestep-v15-sft) | `c410d249e71ea9385a7b586865e65b1473e1098d` | MIT |
| VAE und Qwen3-Embedding | [ACE-Music/Ace-Step1.5](https://huggingface.co/ACE-Music/Ace-Step1.5) | `19671f406d603126926c1b7e2adc169acbcade22` | MIT |

`trainer.json` und `base.json` enthalten Adressen, Größen und SHA-256-Prüfsummen aller Dateien. Keine davon verlangt eine Zustimmung oder ein Konto. Der Runner prüft die Gewichte vor jedem Lauf und nimmt nur genau diese Revision an.

## Warum SFT

Die App liefert ACE-Step 1.5 SFT als Standardmodell aus, und der vorhandene LoRA-Lader ordnet jede LoRA streng einer Modellfamilie zu. Eine SFT-LoRA passt deshalb zu allen SFT-Quantisierungen der App. Auf Base, Turbo oder XL lässt sie sich nicht auswählen.

Upstream bewertet Base und SFT als „Easy“ und Turbo als „Medium“ beim Nachtrainieren. Turbo ist zudem auf acht Schritte destilliert. Beides wurde hier nicht nachgemessen.

Hörproben und Messungen verwenden das SFT-Profil mit 50 Schritten, Guidance 1,0 und Shift 1,0. Die App-Vorgabe von 80 Schritten wurde nicht eigens geprüft.

## Was der offizielle Trainer auf dem Mac kann

Side-Step läuft auf MPS, mit Einschränkungen. Geprüft wurde der unveränderte Trainer in der festgelegten Revision:

| Befund | Ursache | Umgang hier |
| --- | --- | --- |
| `precision=auto` bricht mit `Attempting to unscale FP16 gradients` ab | Auf MPS wählt der Trainer fp16 und wandelt auch die LoRA-Gewichte um. Der GradScaler lehnt fp16-Gradienten ab. | Das Basismodell rechnet in bf16, die LoRA in fp32. |
| `precision=bf16` läuft | bf16 braucht keinen GradScaler. | |
| Fortsetzen verliert die LoRA ohne Meldung | Die exportierten PEFT-Namen passen nicht zu den Parametern, `strict=False` verschluckt das. Der erste Schritt nach dem Fortsetzen hatte wieder den Anfangsverlust. | eigener Checkpoint |
| Zwischenstände nur je Epoche, Abbruch speichert nichts | Aufbau der Trainingsschleife | eigene Schleife |
| Beschreibungen werden auf 256 Token aufgefüllt, Songtexte auf 512 gekürzt | Der Decoder ignoriert die Textmaske und lernt die Fülltoken mit. Die Engine füllt nie auf. | Texte ohne Auffüllen und ohne Kürzen |
| Songtexte ohne Sprachangabe | anderes Format als in der Engine | Format der Engine |

bitsandbytes und Flash Attention gibt es nur für CUDA. Beide sind nicht nötig.

Der Runner ist deshalb keine Neuentwicklung des Verfahrens. Er verwendet Trainingsschritt, Optimierer, Lernratenplan, VAE-Kodierung und Modellklassen von Side-Step. Eigen sind nur Schleife, Checkpoints, Textaufbereitung und Export.

## Was trainiert wird

- **Ziel:** `q_proj`, `k_proj`, `v_proj` und `o_proj` in Selbst- und Kreuzaufmerksamkeit aller 24 Decoder-Schichten, zusammen 192 Matrizenpaare
- **Verfahren:** Flow Matching mit logit-normal verteilten Zeitpunkten (μ −0,4, σ 1,0 aus der Modellkonfiguration), 15 % der Schritte ohne Text, LoRA-Dropout 0,1
- **Optimierer:** AdamW mit Gewichtsabnahme 0,01, Aufwärmen über höchstens 100 Schritte, danach Kosinus, Gradienten auf Norm 1,0 begrenzt
- **Batchgröße:** Gradienten mehrerer einzelner Songs werden gemittelt. Der Speicherbedarf bleibt dadurch gleich, die Zeit je Schritt wächst entsprechend.

## Aufruf und Protokoll

```
python -I runner.py probe
python -I runner.py train anfrage.json
```

```json
{
  "base": "<Ordner mit den Dateien aus base.json>",
  "items": [
    {"audio": "<Datei>", "caption": "a calm piano piece", "lyrics": "[Verse]\n…", "language": "en", "bpm": 92, "key": "A minor"}
  ],
  "trigger": "zqblip",
  "work": "<Arbeitsordner>",
  "output": "<Zielordner>",
  "options": {"rank": 32, "alpha": 64, "steps": 1500, "learning_rate": 0.0003, "batch_size": 1, "seed": 42, "checkpoint_every": 250}
}
```

Pflicht sind je Aufnahme nur `audio` und `caption`. Ohne `lyrics` gilt die Aufnahme als instrumental. Aufnahmen dürfen 1 bis 600 Sekunden lang sein und bleiben unverändert.

Die Ausgabe besteht aus einer JSON-Zeile je Ereignis (`progress`, `checkpoint`, `result`, `error`), Protokolle gehen nach stderr. Fehlercodes: `invalid_request`, `base_missing`, `base_mismatch`, `audio_unreadable`, `audio_too_long`, `checkpoint_mismatch`, `accelerator_missing`, `out_of_memory`, `training_diverged`, `preparation_failed`, `training_failed`. Betrifft ein Fehler eine einzelne Aufnahme, steht ihr Index in `item`.

**Abbrechen:** Bei SIGTERM endet der laufende Schritt, der Runner speichert und beendet sich mit Code 143. Es folgt weder `result` noch `error`. Mit `MUSIC_TRAINING_LIFELINE=1` wirkt das Schließen von stdin genauso. Das ist für Windows gedacht und dort noch nicht geprüft.

**Fortsetzen:** Derselbe Aufruf setzt beim Checkpoint fort. Haben sich Basis, Aufnahmen oder Optionen geändert, meldet der Runner `checkpoint_mismatch` und lässt den alten Stand liegen. Für einen neuen Lauf löscht die App `work/checkpoint.pt` und behält `work/cache`.

**Zwischenspeicher:** Jede vorbereitete Aufnahme liegt unter einem Schlüssel aus Audioinhalt, Beschreibung, Songtext, Sprache, Tempo, Tonart und Triggerwort. Eine korrigierte Beschreibung kodiert nur diese eine Aufnahme neu.

## Export

`adapter_model.safetensors` enthält 384 Tensoren in fp32 im PEFT-Format (`base_model.model.…lora_A.weight` und `lora_B.weight`). `adapter_config.json` nennt `ACE-Music/acestep-v15-sft` samt Revision als Basis. Bei Rang 32 ist die LoRA 88 MB groß, ein Checkpoint 265 MB.

Am vorhandenen Rust-Code war keine Änderung nötig. Der Test `lora::trained_tests` prüft das mit einer echten LoRA: Zuordnung zur SFT-Familie, Prüfsummen, Auflösung für die Engine und Ablehnung für das Base-Modell. Für den Nutzer fehlt noch ein Weg in die App, denn der lokale Import nimmt bisher nur LoRAs für Flash an.

## Messungen

Apple M5 Pro, 64 GB, macOS 26.6.2, Python 3.11.15, PyTorch 2.10.0, PEFT 0.22.0. Der Datensatz besteht aus 14 synthetischen Aufnahmen zu je 20 Sekunden, davon 12 zum Trainieren und 2 zurückgehalten. Alle haben denselben auffälligen Klang: harte Rechteckwellen, abwechselnd ganz links und ganz rechts, dazu ein grobes Rauschen als Rhythmus. Die Beschreibungen erwähnen ihn nicht.

### Verlust

| Lauf | Verlust am Anfang | Verlust am Ende |
| --- | --- | --- |
| 400 Schritte, Lernrate 1e-4 (je 50 Schritte gemittelt) | 0,259 | 0,193 |
| 1.500 Schritte, Lernrate 3e-4 (je 150 Schritte gemittelt) | 0,217 | 0,080 |

Der Trainingsverlust schwankt stark, weil jeder Schritt einen anderen Zeitpunkt zieht. Aussagekräftiger ist der Vergleich mit festem Rauschen und festen Zeitpunkten, 16 Ziehungen je Aufnahme:

| | ohne LoRA | 400 Schritte | 1.500 Schritte |
| --- | --- | --- | --- |
| vier trainierte Aufnahmen | 0,265 | 0,188 (−29 %) | 0,080 (−70 %) |
| zwei zurückgehaltene Aufnahmen | 0,297 | 0,251 (−15 %) | 0,339 (+14 %) |

**Der lange Lauf ist überangepasst.** Er überträgt den Klang deutlich, hat sich aber auch die zwölf Aufnahmen eingeprägt. Zwölf kurze Aufnahmen belegen, dass der Weg funktioniert, und taugen nicht als Empfehlung für echte Datensätze. Ob die LoRA ganze Melodien aus dem Training wiederholt, wurde nicht untersucht.

### Wirkung im Klang

Gemessen ist der Abstand des mittleren Mel-Spektrums zu dem der Trainingsaufnahmen in dB. Je kleiner, desto ähnlicher. Zurückgehaltene Aufnahmen liegen bei 3,0 und 4,4 dB. Dieselbe Aufnahme einmal durch den VAE geschickt liegt schon bei 8,2 dB, näher kann das Modell kaum kommen.

| Über `ace-server`, SFT Q8_0, Seed 42 | ohne LoRA | mit LoRA |
| --- | --- | --- |
| 01 zurückgehaltene Beschreibung mit Triggerwort | 18,1 | 9,4 |
| 02 Jazzballade mit Triggerwort | 17,3 | 10,9 |
| 03 Jazzballade ohne Triggerwort | 17,4 | 11,4 |
| 04 wie 01, mit Songplan des Sprachmodells | 12,1 | 9,9 |

Der Python-Referenzpfad mit den unquantisierten Gewichten bestätigt das: Bei vier Seeds sinkt der Abstand von 11,2 / 14,9 / 15,8 / 18,4 auf 10,5 / 10,4 / 11,0 / 10,4 dB.

**Der Stil wirkt auch ohne Triggerwort.** Der Unterschied zwischen 02 und 03 ist mit einem Seed zu klein für eine Aussage über das Triggerwort. Wer den Stil nicht will, wählt die LoRA ab.

Die LoRA nach 400 Schritten änderte den Klang ebenfalls, bewegte ihn aber kaum zum Trainingsstil und bei Beispiel 04 sogar davon weg. Engine und Referenzpfad stimmten auch darin überein. Die Ursache war also zu wenig Training und kein Fehler beim Einrechnen.

### Zeit und Speicher

| Vorgang | Zeit | Höchster Speicherbedarf |
| --- | --- | --- |
| Basis prüfen (5,9 GB) und Aufnahmen hashen | 3 s | |
| 20-Sekunden-Aufnahme vorbereiten | rund 1,1 s | 12,5 GB |
| 240-Sekunden-Song vorbereiten | rund 18 s | 14,5 GB |
| Schritt mit 20-Sekunden-Aufnahme | 0,44 s | 6,9 GB |
| Schritt mit 240-Sekunden-Song | rund 7 s | 11,3 GB |
| 1.500 Schritte mit 20-Sekunden-Aufnahmen | 11 Minuten | |

Der Speicherbedarf ist die Spitze des ganzen Prozesses, wie sie auch die Aktivitätsanzeige zählt. Am meisten braucht die Vorbereitung, weil dann Decoder, VAE und Textencoder zugleich geladen sind. Vier Songs zu je 240 Sekunden brauchten zunächst 21,1 GB. Mit 10-Sekunden-Fenstern im VAE und geleertem Puffer nach jedem Song sind es 14,5 GB. Die Latents änderten sich dadurch um 0,03 %. Die 1.500 Schritte liefen noch vor dieser Änderung.

Die Zeiten stammen von einem Rechner, auf dem nebenher andere Arbeit lief, und sind Anhaltswerte.

### Abbrechen und Fortsetzen

30 Schritte am Stück und 30 Schritte mit SIGTERM nach Schritt 12 ergaben dieselben Verluste und dieselbe SHA-256-Prüfsumme der LoRA. Der abgebrochene Lauf sicherte Schritt 13 und endete nach 0,9 Sekunden.

### Größe der Laufzeit

Python-Umgebung mit allen Paketen und Trainer: 839 MB. Dazu kommen 5,9 GB Gewichte, die von den GGUF-Dateien der App getrennt sind.

### Bekannte Eigenheit

Einer der Testläufe stürzte nach dem fertigen Ergebnis beim Beenden von Python ab (SIGSEGV in der Speicherbereinigung). Alle Dateien waren da schon geschrieben. Die Ursache in den nativen Bibliotheken ist nicht gefunden. Der Runner beendet sich deshalb, ohne Python abzubauen.

## ace-train als Ersatz für den Python-Trainer

`ace-train` aus [HOT-Step-CPP](https://github.com/scragnog/HOT-Step-CPP) (MIT, Commit `8eae140d`) trainiert ACE-Step ohne Python. Verglichen wurde es am 25. Dezember 2026 auf dem M5 Pro mit denselben zwölf Aufnahmen wie oben.

**Empfehlung: ja, ersetzen.** Auf dem M5 ist `GGML_METAL_TENSOR_DISABLE=1` dafür Pflicht. Der Python-Trainer sollte erst wegfallen, wenn eine LoRA aus `ace-train` den Hörvergleich in der App-Engine bestanden hat. Der steht noch aus.

### Umfang und Basisdatei

- `train-dit` trainiert eine LoRA für den Decoder, also dasselbe wie unser Runner. `train-lm` trainiert getrennt davon das Sprachmodell, das den Songplan schreibt. Geprüft ist nur `train-dit`.
- Unser Standardmodell `acestep-v15-sft-Q8_0.gguf` reicht nicht, denn quantisierte Basen lehnt der Trainer ab. Nötig ist `acestep-v15-sft-BF16.gguf` (4,8 GB) aus unserem Katalog. VAE und Textencoder nutzt er in den Dateien, die die App ohnehin installiert.
- Die fertige LoRA passt wie bisher zu allen SFT-Quantisierungen.

### Gradienten auf dem M5

Verglichen wurden alle 384 Gradiententensoren eines Fensters aus vier Aufnahmen (16-Sekunden-Ausschnitte) mit derselben Rechnung in F32 auf der CPU:

| Metal-Variante | Abweichung gesamt | größte je Tensor | Zeit für vier Aufnahmen |
| --- | --- | --- | --- |
| Standard (`outprod`, Tensor-API an) | 8,8 % | 11,5 % | 1,73 s |
| `--bwd mm`, Tensor-API an | 7,8 % | 11,1 % | 1,24 s |
| **`outprod`, `GGML_METAL_TENSOR_DISABLE=1`** | **0,007 %** | 0,011 % | 1,88 s |
| `mm`, `GGML_METAL_TENSOR_DISABLE=1` | 0,007 % | 0,011 % | 1,42 s |

- Der genauere Rückwärtsweg, den HOT-Step ab dem M5 erzwingt, reicht allein nicht. Die Tensor-API rundet F32-Gewichte bei Matrixmultiplikationen auf halbe Genauigkeit.
- CPU und Metal nutzen denselben Rechengraphen. Unabhängig davon bestätigt eine finite Differenz entlang des Gradienten das Ergebnis: 1,7764 gegen 1,7755, also 0,05 % Abweichung.
- `mm` ohne Tensor-API ist genauso genau und schneller. Ab dem M5 erzwingt das Programm aber `outprod`. Für `mm` war ein lokaler Patch nötig, deshalb gelten alle Trainingswerte für `outprod`.

### Trainingslauf

Rang 32, Alpha 64, Lernrate 3e-4, 1.500 Schritte, Seed 42, ganze Aufnahmen:

| | Python-Trainer | `ace-train`, Tensor-API aus | `ace-train`, Tensor-API an |
| --- | --- | --- | --- |
| Zeit je Schritt (Median) | 0,44 s | 0,53 s | 0,49 s |
| Lauf insgesamt | 11 min | 13,5 min | 13 min |
| Spitzenspeicher im Training | 6,9 GB | 9,7 GB | 9,7 GB |
| Spitzenspeicher der Vorbereitung | 12,5 GB | 2,7 GB | dieselbe Vorbereitung |
| Größe der LoRA | 88 MB (fp32) | 44 MB (bf16) | 44 MB (bf16) |
| Verlust, trainierte Aufnahmen (ohne LoRA 0,265) | 0,080 (−70 %) | 0,097 (−63 %) | 0,095 (−64 %) |
| Verlust, zurückgehaltene Aufnahmen (ohne LoRA 0,297) | 0,339 (+14 %) | 0,368 (+24 %) | 0,379 (+28 %) |

Beide `ace-train`-Läufe nutzen dieselben vorbereiteten Aufnahmen. Die zwölf Aufnahmen waren in 21 Sekunden fertig, hier noch mit Tensor-API.

Die Verluste stammen für alle drei LoRAs aus derselben Messung mit festem Rauschen im Python-Referenzpfad. `ace-train` lernt den Trainingsklang also ähnlich stark und überanpasst ebenso, hier sogar etwas mehr. Ein Grund könnte das fehlende LoRA-Dropout sein, geprüft ist das nicht. Die falschen Gradienten mit Tensor-API fallen in diesem einen Lauf am Verlust nicht auf. Man bemerkt den Fehler also nicht von selbst.

Der Trainer nimmt normalerweise Ausschnitte von 15 bis 32 Sekunden statt ganzer Songs. Mit einer Aufnahme je Schritt dauern 1.500 Schritte dann hochgerechnet 15 bis 25 Minuten, unabhängig von der Songlänge. Ganze Songs über mehrere Minuten sind mit `ace-train` nicht gemessen.

### Befehle

```
ace-train preprocess --dataset <dataset.json> --out <vorbereitet> --models <Modellordner> \
  --dit <acestep-v15-sft-BF16.gguf> --vae <vae-BF16.gguf> --text-enc <Qwen3-Embedding-0.6B-Q8_0.gguf> --jsonl

GGML_METAL_TENSOR_DISABLE=1 ace-train train-dit \
  --tensors <vorbereitet> --out <Zielordner> --models <Modellordner> --dit <acestep-v15-sft-BF16.gguf> \
  --adapter-type lora --rank 32 --alpha 64 --no-target-mlp --layers 24 --ckpt 0 \
  --lr 3e-4 --batch 1 --grad-accum 1 --epochs 125 --crop 500 --seed 42 --target-loss 0 \
  --loss-weighting none --no-channel-balance --attn exact --bwd outprod --no-milestones --jsonl
```

125 Epochen mit zwölf Aufnahmen ergeben 1.500 Schritte, 500 Frames sind 20 Sekunden. Die Voreinstellungen weichen deutlich ab: Rang 128, Alpha 256, MLP-Schichten als weiteres Ziel, vier Aufnahmen je Schritt und Abbruch bei Verlust 0,4. Der Runner muss die Optionen deshalb immer ausschreiben.

### Export

Schlüssel, Maße, Rang und Alpha passen zu unserem Loader. Nur die Basisangabe passt nicht: `ace-train` schreibt den lokalen Pfad der GGUF-Datei und keine Revision, und die App lehnt das als `lora_incompatible` ab. Der Konverter muss in `adapter_config.json` zwei Felder ersetzen, die Gewichte bleiben unverändert:

- `base_model_name_or_path`: `ACE-Music/acestep-v15-sft`
- `revision`: `c410d249e71ea9385a7b586865e65b1473e1098d`

Danach besteht die LoRA den Test `a_trained_adapter_fits_its_own_family_only`. In `ace-server` wurde sie nicht geladen.

Exportiert wird die Epoche mit dem besten Mittel aus fünf Epochen, nicht der letzte Schritt.

### Abbrechen und Fortsetzen

- `train-dit` behandelt weder SIGINT noch SIGTERM. Ein beendeter Prozess verliert alles seit dem letzten Zwischenstand.
- Sauber anhalten lässt es sich über `--params-file <json>` mit `{"rev": 1, "pause_at": 1, "checkpoint_every": 0}`. Die Datei wird bei jedem Schritt gelesen. Der Prozess speichert dann `pause-state.bin` und endet mit Code 3, im Test 0,8 Sekunden nach der Anforderung.
- `--resume-state <pause-state.bin>` setzt fort. 36 Schritte am Stück und 36 Schritte mit Pause nach Schritt 14 ergaben dieselbe SHA-256-Prüfsumme.

Unser Runner müsste SIGTERM und das Schließen von stdin in diese Datei übersetzen.

### Windows und Linux

Nur gelesen, nichts davon gebaut oder gestartet:

- Upstream liefert `ace-train` in Version 1.7.0 fertig für Windows x64 und Linux x64, jeweils mit CUDA 12, CUDA 13, Vulkan oder nur CPU, für Linux auch mit ROCm. Die Archive sind 153 bis 311 MB groß und enthalten weitere Programme.
- Selbst bauen geht mit `-DGGML_CUDA=ON` (CUDA-Toolkit) oder `-DGGML_VULKAN=ON` (Vulkan-SDK mit `glslc`). Die nötigen Rückwärtsoperationen sind in beiden Backends vorhanden.
- **Vulkan braucht dieselbe Gradientenprüfung wie der M5.** Auf Karten mit fp16 rechnen die F32-Matrixmultiplikationen dort ebenfalls mit halber Genauigkeit. `GGML_VK_DISABLE_F16=1` schaltet das laut Code ab. Ob die Gradienten sonst abweichen, ist offen.

### Was für und gegen den Wechsel spricht

**Dafür:** Die Python-Laufzeit (839 MB) und die getrennten Gewichte (5,9 GB) entfallen. An ihre Stelle treten ein Programm von 8 MB und eine Modelldatei aus unserem Katalog. Dasselbe Programm trainiert auch [YuE2](weitere-modelle.md) und hat fertige Builds für Windows und Linux.

**Dagegen:** Ein Schritt dauert rund 20 % länger, das Training braucht 2,8 GB mehr Speicher, und das Projekt ändert sich schnell. Deshalb Commit festlegen, selbst bauen und die Gradientenprüfung bei jedem Wechsel des Commits oder Backends wiederholen.

**Noch offen:** Hörvergleich über `ace-server`, ganze Songs, `train-lm`, XL, Macs vor dem M5 und mit weniger Speicher sowie jeder Lauf unter Windows und Linux.

## Lizenzen und Daten

Trainer, Basismodell, VAE und Textencoder stehen unter MIT. Daraus folgt für eine selbst trainierte LoRA keine zusätzliche Auflage der Modellanbieter. ACE-Step weist im README auf mögliche Urheberrechtsverletzungen durch stilistische Ähnlichkeit hin. Die Rechte an den eigenen Aufnahmen und Texten muss der Nutzer haben, die App kann das nicht prüfen. Das ist keine Rechtsberatung.

Der Testdatensatz ist vollständig synthetisch (`demo_dataset.py`) und enthält kein fremdes Material.

## Nicht geprüft

- **CUDA, Windows und Linux:** Der Code wählt CUDA, wenn es vorhanden ist, lief dort aber nie. Gehashte Abhängigkeiten gibt es nur für macOS arm64.
- **Macs mit weniger als 64 GB** und andere Chips als der M5 Pro
- **XL:** Nichts trainiert. Bekannt ist: Side-Step kennt `xl_base`, `xl_sft` und `xl_turbo`. Der XL-Decoder hat 32 statt 24 Schichten bei einer Breite von 2.560, das SFT-Modell 4,99 statt 2,39 Milliarden Parameter ([Revision](https://huggingface.co/ACE-Music/acestep-v15-xl-sft/tree/d06de46b4622f781cf07f4a013a67d591ca52819), MIT). Die von ACE-Step genannten 12 bis 20 GB Grafikspeicher gelten für das Erzeugen von Musik und sagen nichts über den Bedarf beim Training.
- **Gesang als Stil:** Songtexte durchlaufen Vorbereitung und Training, gelernt wurde aber nur ein synthetischer Instrumentalklang.
- **Musikalische Qualität** mit echten Aufnahmen

## Nachstellen

1. Python 3.11 anlegen und `pip install --require-hashes --no-deps -r requirements-macos-arm64.txt` ausführen.
2. Das Archiv aus `trainer.json` laden, die Prüfsumme vergleichen und nur den Ordner `acestep` nach `site-packages` kopieren.
3. Die Dateien aus `base.json` in einen gemeinsamen Ordner laden, zusammen 5,9 GiB (6,3 GB).
4. Testdaten mit `python -I demo_dataset.py <Ordner>` erzeugen und daraus eine Anfrage mit den Optionen oben schreiben.
5. `python -I runner.py train anfrage.json` starten. Das Training braucht kein Netz.
6. Den Rust-Test ausführen:

```
MUSIC_LORA_QA_TRAINED=<Zielordner> MUSIC_LORA_QA_BASE=<acestep-v15-sft-Q8_0.gguf> \
  cargo test --manifest-path src-tauri/Cargo.toml --lib a_trained_adapter -- --ignored
```

Die Tests des Runners laufen mit `python -m unittest discover -s scripts/desktop/training-runtime/ace-step`. Ohne die Laufzeit überspringen sie die vier Fälle, die PyTorch brauchen.
