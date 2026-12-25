# Eingebauter Trainer für ACE-Step

Die App trainiert ACE-Step 1.5 SFT auf Macs mit Apple Silicon ohne Python. Der Unterbau ist `ace-train` aus [HOT-Step-CPP](https://github.com/scragnog/HOT-Step-CPP) (MIT). Warum gerade dieses Programm, steht im [Vergleich mit dem Python-Trainer](ace-step.md#ace-train-als-ersatz-für-den-python-trainer).

## Aufbau

| Teil | Ort | Aufgabe |
| --- | --- | --- |
| `trainer` | `engines/ace-trainer/` | spricht den [Vertrag](README.md), schreibt die Eingaben und übersetzt Ereignisse |
| `ace-train` | fester Commit in `models/ace-train-runtime.json` | rechnet, unveränderter Quelltext |
| Gewichte | Modellordner der App | `acestep-v15-sft-BF16.gguf`, `vae-BF16.gguf`, `Qwen3-Embedding-0.6B-Q8_0.gguf` |

`scripts/desktop/prepare-training.mjs` baut beide Programme und legt sie mit allen Lizenztexten nach `engine/training/ace-step/`. Zusammen sind das 17 MB. Die App startet `trainer`, dieser startet `ace-train`.

**`ace-train` überlebt den Trainer nie.** Es läuft unter dem Hilfsprogramm der App und endet, sobald sein stdin schließt. Das passiert auch nach einem Absturz.

## Entscheidungen

- **Tensor-API immer aus:** Der Trainer setzt für jeden Aufruf `GGML_METAL_TENSOR_DISABLE=1`. Beim Training wären die Gradienten sonst auf dem M5 um 9 % falsch, ohne dass man es merkt. Bei der Vorbereitung macht es keinen messbaren Unterschied. Dort ist sie aus, damit nur eine Regel gilt. Ein Test prüft beides.
- **Abschnitte statt eigener Änderungen:** `ace-train` exportiert von sich aus die Epoche mit dem kleinsten Verlust, nicht den letzten Schritt. Der Trainer lässt es deshalb bis zum nächsten Zwischenstand laufen, dort pausieren und setzt fort. So ist jeder Zwischenstand genau der seines Schritts, und das Ergebnis ist der letzte. Jeder Neustart kostet rund 2,5 Sekunden.
- **Schritte statt Epochen:** Die Epochen reichen immer etwas über den letzten Schritt hinaus, die Pause beendet das Training genau dort. Bei sehr vielen Schritten und wenigen Aufnahmen kommt jede Aufnahme mehrmals je Epoche vor, weil `ace-train` höchstens 2.000 Epochen kennt.
- **Ausschnitte bis 32 Sekunden:** Kürzere Aufnahmen lernt der Trainer ganz. Aus längeren nimmt jeder Schritt einen anderen Ausschnitt, bevorzugt auch Anfang und Ende. Speicher und Zeit je Schritt hängen damit nicht von der Songlänge ab. 32 Sekunden sind die Obergrenze, die HOT-Step nach eigenen Hörtests gegen längere Ausschnitte gewählt hat. Selbst nachgeprüft ist das nicht.
- **Batchgröße:** Gradienten einzelner Aufnahmen werden gemittelt. Der letzte Schritt einer Epoche kann weniger Aufnahmen enthalten.
- **Aufwärmen:** `ace-train` steigert die Lernrate über mindestens 50 Schritte, höchstens über die Hälfte des Trainings. Bei kurzen Trainings ist das ein großer Teil der Schritte.
- **Prüfung der Gewichte:** Der Trainer prüft Name und genaue Größe. Die Prüfsummen kennt die App vom Download.

## Grenzen

- Rang 1 bis 256, Alpha 1 bis 1024, Batch 1 bis 64
- nur WAV, 1 bis 600 Sekunden
- **Windows und Linux:** `ace-train` läuft dort, die App bietet das Training aber nicht an. Mit fp16 kann Vulkan dieselben falschen Gradienten liefern wie die Tensor-API. Zuerst braucht es dort die [Gradientenprüfung](ace-step.md#gradienten-auf-dem-m5). Bis auf Beschleunigersuche und Speichermessung ist der Code von `trainer` nicht an den Mac gebunden.

## Messungen

M5 Pro, 64 GB, Rang 32, ein Song je Schritt, nebenher lief andere Arbeit:

| Vorgang | Zeit | Höchster Speicherbedarf |
| --- | --- | --- |
| Vorbereitung, 20-Sekunden-Aufnahme | rund 1 s, dazu 6 s Laden | 2,7 GB |
| Schritt mit 20-Sekunden-Aufnahme | 0,5 s | 9,7 GB |
| Schritt mit 60-Sekunden-Aufnahme | 0,8 s | 9,7 GB |
| Schritt mit 240-Sekunden-Song | 0,75 s | 9,7 GB |

Die Spitze von 9,7 GB entsteht beim Laden. Danach belegt das Training auf der Grafikeinheit 8,1 GB.

### Weniger Speicher

`ace-train` teilt den Rückwärtsweg in Segmente, wenn der Speicher knapp ist. Das wurde auf dem M5 Pro mit einer künstlichen Obergrenze nachgestellt, die einem Mac mit 16 GB entspricht:

| Rang | Ergebnis |
| --- | --- |
| 32 | läuft in zwei Segmenten, 7,2 GB auf der Grafikeinheit, 0,9 s je Schritt |
| 256 | `out_of_memory` vor dem ersten Schritt, es fehlen 472 MB |

Daraus folgen die Grenzen der App: **gesperrt unter 16 GB, Warnung unter 24 GB.** Ein echter Mac mit 16 oder 24 GB wurde nicht getestet. Dort zählen auch macOS und andere offene Programme.

### Fortsetzen

30 Schritte am Stück und 30 Schritte mit Anhalten und Fortsetzen ergaben über den Code der App bitgleiche Gewichte, auch in allen gemeinsamen Zwischenständen. Das gilt, solange beide Läufe gleich viel Grafikspeicher vorfinden. Andere Segmente können die letzten Stellen ändern.

### Hörvergleich

Der [Test der ganzen Kette](auftraege.md#ace-step-die-ganze-kette) lief mit dem echten `ace-server` durch: Er rechnete alle 192 Matrizenpaare ein. Das Stück ohne LoRA war vorher und nachher bitgleich, mit LoRA klang es anders.

### Langer Lauf

Dieselben zwölf Aufnahmen und Einstellungen wie im [Vergleich](ace-step.md#trainingslauf): Rang 32, Alpha 64, Lernrate 3e-4, 1.500 Schritte, Seed 42, Zwischenstand alle 250 Schritte. Der Lauf dauerte 12,5 Minuten bei 9,8 GB Spitze.

| Verlust mit festem Rauschen | ohne LoRA | Python-Trainer | `ace-train` direkt | eingebaut, Schritt 1.000 | eingebaut, Schritt 1.500 |
| --- | --- | --- | --- | --- | --- |
| vier trainierte Aufnahmen | 0,265 | 0,080 (−70 %) | 0,097 (−63 %) | 0,110 (−58 %) | 0,102 (−62 %) |
| zwei zurückgehaltene Aufnahmen | 0,297 | 0,339 (+14 %) | 0,368 (+24 %) | 0,348 (+17 %) | 0,379 (+28 %) |

Der gemeldete Trainingsverlust fiel von 0,321 (erste 150 Schritte) auf 0,093 (letzte 150). Der eingebaute Trainer lernt also wie `ace-train` allein und überanpasst bei zwölf kurzen Aufnahmen genauso. „Direkt“ ist die Epoche mit dem kleinsten Verlust, „eingebaut“ immer der genannte Schritt.

## Nicht geprüft

- echte Macs mit weniger als 64 GB und andere Chips als der M5 Pro
- Training in der Sandbox der fertigen App mit einem Modellordner außerhalb des Containers. Der Paketbau prüft, dass beide Programme darin starten.
- Hörvergleich mit echter Musik und mit Gesang
- der Download über den Knopf in der laufenden App. Getestet sind Auswahl, Größe und Prüfung der Dateien.
