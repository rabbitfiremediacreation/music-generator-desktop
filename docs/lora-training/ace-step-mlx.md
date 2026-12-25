# ACE-Step-LoRAs mit MLX trainieren

Bezug: Issue #329, Teil von Epic #325. Stand: 25. Dezember 2026. Das Programm liegt in `engines/ace-step-mlx` und ist **noch nicht mit der App verbunden**.

`ace-step-mlx` trainiert dieselbe LoRA wie der [Python-Trainer](ace-step.md), aber ohne Python. Es ist in Rust geschrieben und rechnet mit MLX. Aufruf, Ereignisse, Fehlercodes und Arbeitsordner folgen der [Übersicht](README.md).

## Ergebnis

Gemessen auf einem M5 Pro mit 64 GB: zwölf Aufnahmen zu je 20 Sekunden, ganze Aufnahmen, eine je Schritt, Rang 32, Alpha 64, Lernrate 3e-4, Seed 42.

| | Zeit je Schritt (Median) | 1.500 Schritte mit Vorbereitung | Spitzenspeicher |
| --- | --- | --- | --- |
| **`ace-step-mlx`** | **0,174 s** | **4 min 48 s** | **6,3 GB** |
| Python wie ausgeliefert | 0,384 s | rund 10 min (aus 100 Schritten hochgerechnet) | 13,0 GB |
| Python ohne Gradient Checkpointing | 0,270 s | rund 7 min (aus 70 Schritten hochgerechnet) | 8,1 GB, Aufnahmen schon vorbereitet |
| `ace-train` ohne Tensor-API | 0,47 s | 12 min 32 s | 9,8 GB |
| `ace-train` ohne Tensor-API, mit `mm` | 0,346 s | rund 9 min (aus 72 Schritten hochgerechnet) | nicht gemessen |

- **Gegenüber Python wie ausgeliefert dauert ein Schritt 55 % kürzer,** gegenüber Python ohne Checkpointing 36 %. In kurzen Läufen von 100 Schritten waren es 0,165 s.
- **Der Python-Trainer verschenkt Zeit:** Er berechnet jede Schicht doppelt, um Speicher zu sparen. Bei kurzen Aufnahmen ist das unnötig. Der faire Vergleich ist deshalb die dritte Zeile.
- **`ace-train` hat eine billige Reserve:** Mit dem Rückwärtsweg `mm` statt `outprod` dauert ein Schritt 26 % kürzer, bei denselben Verlusten in allen sechs Epochen. Dafür muss man in `bwd_apply` (`tools/ace-train.cpp`) die Regel überspringen, die ab dem M5 `outprod` erzwingt. Das Ziel von 0,35 s ist damit knapp erreicht, MLX braucht aber nur die Hälfte.
- **Ganze Songs:** Bei vier Minuten Länge braucht ein Schritt 3,8 bis 4,1 s und 9 GB, in Python 6,0 s und 13 GB. Ab einer Minute rechnet auch `ace-step-mlx` jede Schicht doppelt, sonst wären es 30 GB.

## Gradienten

Referenz ist PyTorch in F32 auf der CPU, verglichen wurden alle 384 Tensoren an drei Ziehungen mit einer fertig trainierten LoRA. Die Grenze war 1 % relative L2-Abweichung.

| Rechnung | Abweichung gesamt | größte je Tensor |
| --- | --- | --- |
| `ace-step-mlx` in F32, ohne Matrixeinheiten | 0,001 % | 0,006 % |
| **`ace-step-mlx`, wie es trainiert** | **0,20 bis 0,24 %** | **0,88 %** |
| zum Vergleich: alles in BF16 | 4,6 bis 7,6 % | 48 % |
| zum Vergleich: Python-Trainer (BF16 auf MPS) | 21 bis 25 % | 194 % |

Die Portierung stimmt also, und der Rest ist Rundung. Die größten Abweichungen liegen bei `q_proj` und `k_proj` der Kreuzaufmerksamkeit. Dort sind die Gradienten klein, und dieselbe Rundung wiegt mehr.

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
| Schichten doppelt berechnen | 0,155 s | 0,195 s | keine | 5,4 → 4,2 GB, nur Gradienten | nur ab einer Minute Länge |
| Zwischenspeicher von MLX 4 statt 1 GB | 0,155 s | 0,148 s | Verlust gleich | 6,1 → 6,2 GB | verworfen, bei vielen Songlängen bis 3 GB mehr |
| kein Zwischenspeicher | 0,160 s | 0,252 s | Verlust gleich | 5,7 GB | verworfen |
| Prüfsummen mit SHA-Befehlen der CPU | 17,4 s | 3,1 s je Lauf | keine | gleich | behalten |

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
| **`ace-step-mlx`** | **0,072 (−73 %)** | **0,345 (+16 %)** |
| `ace-train` | 0,097 (−63 %) | 0,368 (+24 %) |

`ace-step-mlx` lernt also mindestens so stark wie Python und überanpasst ähnlich. Unterschiede dieser Größe können vom Zufall eines einzelnen Laufs kommen.

**In der App-Engine:** `ace-server` rechnet alle 192 Matrizenpaare ein und überspringt keines. Der Abstand des mittleren Mel-Spektrums zum Trainingsklang, kleiner heißt ähnlicher:

| Beispiel | ohne LoRA | Python | `ace-step-mlx` |
| --- | --- | --- | --- |
| nah am Training | 17,6 dB | 8,2 dB | 6,5 dB |
| Ballade mit Triggerwort | 16,8 dB | 9,3 dB | 6,4 dB |
| Ballade ohne Triggerwort | 17,0 dB | 9,8 dB | 7,7 dB |
| mit Songplan | 10,6 dB | 8,3 dB | 7,6 dB |

Das ist ein Seed je Beispiel und ersetzt das Hören nicht. **Angehört hat die Proben noch niemand.** Auch ohne Triggerwort klingt die Ballade nach dem Training, das ist beim Python-Trainer genauso.

## Geprüft am Programm

- Zwölf Schritte am Stück und zwölf Schritte mit Abbruch ergeben dieselbe LoRA, Bit für Bit. Das gilt für SIGTERM und für das Schließen von stdin. Nach einem Abbruch bei Schritt 7 war Schritt 9 gesichert, weil die GPU den nächsten Schritt schon rechnet. Der Exit-Code ist 143.
- Geänderte Optionen ergeben `checkpoint_mismatch`. Fehlende, beschädigte, zu kurze und zu lange Aufnahmen, unbekannte Optionen und fehlende Gewichte ergeben die vorgesehenen Fehlercodes.
- Die Zufallszahlen sind andere als in Python. Derselbe Seed ergibt also eine gleichwertige, aber nicht dieselbe LoRA.
- Die Vorbereitung weicht vom Zwischenspeicher des Python-Trainers um 0,04 % (Audio) und 1,7 % (Texte) ab. Python kodiert Texte in BF16.

## Bauen und prüfen

```
node scripts/desktop/flash-mlx-source.mjs
cd engines/ace-step-mlx
cargo build --release
cargo test --release
```

**Zu jedem Wechsel von MLX gehört die Prüfung der Gradienten.** Sie braucht Gewichte, eine trainierte LoRA und eine Referenz. Die Referenz schreibt `reference.py` mit der Umgebung des Python-Trainers in rund zehn Sekunden, den Vergleich macht `src/train/proof.rs`:

```
python reference.py <base> <work/cache des Python-Trainers> <LoRA> <Referenz>
ACE_BASE=<base> ACE_ADAPTER=<LoRA> ACE_REFERENCE=<Referenz> MLX_ENABLE_TF32=0 \
  cargo test --release gradients_match -- --ignored --nocapture
```

## Was bis zur Auslieferung fehlt

- **Zwei Fassungen bauen,** wie bei der Flash-Engine: eine für macOS 26.2 mit Matrixeinheiten und eine für macOS 14. Die jetzige startet nur ab 26.2.
- **Anbindung:** Die App muss das Programm finden, einbinden und signieren, samt Lizenztexten.
- **Aufnahmen:** Das Programm liest nur WAV mit 48 kHz. Die App exportiert Trainingsaufnahmen schon in der verlangten Rate.
- **Gemeinsame Kiste mit dem Flash-Trainer:** Ereignisse, Anfrage, Stopp, Checkpoints, Speichermessung, WAV-Leser und die MLX-Quelle sind doppelt oder fast gleich.
- **Nicht geprüft:** Macs vor dem M5 und mit weniger Speicher, macOS vor 26.2, XL-Modelle, Aufnahmen über vier Minuten, Songtexte mit Gesang.
