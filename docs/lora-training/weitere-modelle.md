# LoRA-Training: weitere Modelle

Recherche zu den Issues #331 bis #337 aus Epic #325, Stand 24. Dezember 2026. YuE2 wurde am 25. Dezember auf einem M5 Pro nachgemessen. ACE-Step (#329) und Stable Audio 3 (#330) werden getrennt behandelt.

Die Frage je Modell: Gibt es einen reproduzierbaren lokalen Trainingsweg, den die App anbieten kann? Unterstützt ist ein Modell laut Epic erst, wenn der Export funktioniert, die mitgelieferte Engine ihn offline lädt und ein Hörvergleich mit zurückgehaltenem Material vorliegt. **Keines der Modelle hier hat bisher alle drei Nachweise.** Nur für YuE2 wurde ein Trainer ausgeführt ([Messung auf dem M5 Pro](#messung-auf-dem-m5-pro)). Alles andere beruht auf Lesen.

So sind die Angaben gekennzeichnet:

- **[Code]** im Quelltext am genannten Commit gelesen
- **[Autor]** Angabe aus README, Modellkarte oder Issue, nicht nachgeprüft
- **[Schluss]** aus dem Code abgeleitet, nicht ausprobiert
- **[Messung]** auf einem M5 Pro mit 64 GB selbst gemessen

## Übersicht

| Modell | Trainer und Commit | Trainingsbasis | Hardware | Passt der Export zum Loader? | Urteil |
| --- | --- | --- | --- | --- | --- |
| YuE2 (#331) | [HOT-Step-CPP][hot] `8eae140d`, Alternative [ai-toolkit][aitk] `68b84365` | `m-a-p/YuE2-3B`, dieselbe Basis wie in der App | M5 Pro: Gradienten korrekt, rund 15 s je Song und Schritt, etwa 11 GB [Messung] | Ja, nach Namen und Aufbau, nur als normale LoRA | `umsetzbar auf dem Mac` |
| HeartMuLa 3B (#332) | [HOT-Step-CPP][hot] `8eae140d` | `HeartMuLa/HeartMuLa-oss-3B`, gleiche Gewichte wie in der App | CUDA, 10,4 bis 15,4 GiB [Autor] | Nein, GGUF muss nach PEFT umgeschrieben werden | `offen: Trainingslauf auf Metal ohne Tensor-API und Konverter GGUF → PEFT` |
| MusicGen Small (#333) | [musicgen-dreamboothing][mgdb] `a94bcf90` | `facebook/musicgen-small`, dieselbe Basis | 10 GB auf A100 für ein größeres Modell [Autor], kein CUDA-Zwang im Trainingsweg | Ja, gleiches Format wie der geprüfte Afrobeats-Adapter | `umsetzbar auf dem Mac` |
| MiniMax Music 3, DiT (#334) | [Music-3-Lora][thugie] `a362ea00` | `Comfy-Org/MiniMax-Music-3`, FP16-Umpackung | Windows und NVIDIA | Tensoren ja, `adapter_config.json` fehlt | `umsetzbar nur mit CUDA (hier nicht prüfbar)` |
| MiniMax Music 3, Global LM (#335) | [HOT-Step-CPP][hot] `8eae140d` | MiniMax-LM als GGUF | CUDA ab etwa 11 GB, ein Mac-Lauf auf M4 Pro 64 GB [Autor] | Präfix und Konfiguration müssen angepasst werden | `offen: Trainingslauf auf M5, Exportkonverter und Freigabe aus #129` |
| DiffRhythm 2 (#336) | keiner | – | – | – | `nicht sinnvoll: weder Trainer noch Audio-Encoder veröffentlicht` |
| MAGNeT (#337) | [AudioCraft][ac] `896ec7c4`, trainiert das ganze Modell | `facebook/magnet-small-30secs` | CUDA, xformers | Kein LoRA-Export, kein Loader | `nicht sinnvoll: LoRA, Export und Loader müssten wir selbst entwickeln` |
| Text2midi (#337) | [Text2midi][t2m] `f3245ee4`, trainiert das ganze Modell | `amaai-lab/text2midi` | mehrere GPUs empfohlen | Kein LoRA-Export, kein Loader | `nicht sinnvoll: LoRA, Export und Loader müssten wir selbst entwickeln` |
| Mimetic A0 (#337) | [stable-audio-tools][sat] `3241adba` | `micknoisemachine/mimetic-a0`, dieselbe Basis | Mindestwert nicht dokumentiert, 2 GB Gewichte | Kein Loader in der App, das Format lädt die mitgelieferte Bibliothek selbst | `offen: Trainingslauf auf MPS und Loader in der App` |
| MuLaCover (#337) | keiner | – | – | – | `nicht sinnvoll: kein Trainer veröffentlicht` |
| Magenta RealTime 2 (#337) | keiner, vom Herausgeber angekündigt | – | – | Eingefrorenes `.mlxfn`, kein Loader | `nicht sinnvoll: kein Trainer veröffentlicht` |

Alle Basismodelle waren am Stichtag auf Hugging Face ohne Zugangsbeschränkung abrufbar (`gated: false`).

[hot]: https://github.com/scragnog/HOT-Step-CPP/tree/8eae140d9d88afbcef94a4bc02d4988bbaa3b438
[aitk]: https://github.com/ostris/ai-toolkit/tree/68b84365da8cffcedbaaef52a8022aad53a17290
[mgdb]: https://github.com/ylacombe/musicgen-dreamboothing/tree/a94bcf9007b381b6634aeafb147cb68a2907c622
[thugie]: https://github.com/ThuGie/Music-3-Lora/tree/a362ea009abe6a2a95abb68552368a878f7add40
[ac]: https://github.com/facebookresearch/audiocraft/tree/896ec7c47f5e5d1e5aa1e4b260c4405328bf009d
[t2m]: https://github.com/AMAAI-Lab/Text2midi/tree/f3245ee402b29ba00b86c6eb9813032f3f05954f
[sat]: https://github.com/Stability-AI/stable-audio-tools/tree/3241adba4fc2a85cf5b29d9eb68d42f40a28e820

## HOT-Step-CPP: ein nativer Trainer für drei Modelle

Kein Issue nennt dieses Projekt. Es enthält mit `ace-train` ein C++/ggml-Programm, das YuE2, HeartMuLa und beide Teile von MiniMax Music 3 trainiert. Beim Training braucht es kein Python. Das Projekt steht unter MIT, hatte am Stichtag Commits vom selben Tag und lässt sich mit `engine/build-mac.sh` für Metal bauen. Der ggml-Fork ist auf `17dec579` festgelegt. [Code]

**Einbindung:** Unser geplanter Runner erwartet Python mit JSON-Auftrag und NDJSON-Ereignissen. `ace-train` nimmt Kommandozeilenargumente und gibt JSON-Zeilen aus. Nötig ist ein dünner Adapter, der den Auftrag übersetzt und die Ereignisse umformt. Für YuE2 behandelt das Programm `SIGINT` an Schrittgrenzen (`yue2-aitk-runtime.cpp:399`). Einen Handler für `SIGTERM` habe ich nicht gefunden, der Adapter müsste das Signal übersetzen. Fortsetzen über `--resume` gibt es bei allen vier Trainern.

### Risiko auf dem M5

Ab dem M5 schaltet ggml die Tensor-API von Metal ein (`ggml-metal-device.m:1172`). Der Verdacht war, dass kleine Gradienten dabei in halber Genauigkeit unbemerkt verloren gehen. Vor einer Korrektur wich die Gradientennorm auf einem M2 Max um bis zu 43 % von CUDA ab ([#396](https://github.com/scragnog/HOT-Step-CPP/issues/396)). [Autor]

**Für YuE2 bestätigt sich das nicht.** [Messung] Der Grund steht im Shader `mul_mm.metal`: Die Tensor-API rundet nur den ersten Faktor, also die Gewichte. Der zweite Faktor, im Rückwärtslauf der Gradient, bleibt F32. Bei BF16-Gewichten bleibt auch der erste Faktor BF16 und behält damit seinen Wertebereich. [Code]

Für die anderen Trainer bleibt zu beachten:

- Mit aktiver Tensor-API sperrt ggml den Rückwärtslauf von Softmax und Cross-Entropy (`ggml-metal-device.m`, `ggml_metal_hs_pipeline_ok`). YuE2 braucht diese Operationen nicht, HeartMuLa schon. [Code]
- Ohne Tensor-API rundet der Kern für F16-Gewichte auch den zweiten Faktor auf halbe Genauigkeit. Dort könnten kleine Gradienten verloren gehen. BF16-Gewichte sind nicht betroffen. [Schluss]
- Bei ACE-Step sind die Gewichte F32, und dort verfälscht die Tensor-API die Gradienten um rund 9 %. Ohne sie stimmen sie ([Messung](ace-step.md#ace-train-als-ersatz-für-den-python-trainer)). Das Flash-Training bricht ab dem M5 absichtlich ab, das habe ich nicht geprüft.

### Messung auf dem M5 Pro

**Aufbau.** M5 Pro, 64 GB, macOS 26, `ace-train` am Commit `8eae140d`. Basis ist das BF16-GGUF aus unserem Katalog, LoRA mit Rang und Alpha 16 auf allen 224 Zielmodulen. Alle Varianten rechnen denselben Batch mit denselben Startgewichten. Ein kleiner lokaler Patch für `--fixture-replay` gibt alle 448 Gradiententensoren aus. Die Audiodaten sind selbst erzeugte Synthesizer-Clips.

**Referenz** ist die CPU in vollem F32, ohne die BF16-Rundungen, die zum Rezept des Trainers gehören. Die numerische Ableitung des Verlusts, auf Metal ohne Tensor-API im selben F32-Modus gerechnet, weicht nur 0,3 % von der analytischen ab.

| Variante (16 s Audio) | Fehler gesamt | Median je Tensor | Größter je Tensor | 1 − Kosinus |
| --- | --- | --- | --- | --- |
| CPU, `strict-f32` | 0,75 % | 2,1 % | 9,2 % | 2,8e-5 |
| CPU, Standard (BF16) | 0,88 % | 2,1 % | 11,4 % | 3,4e-5 |
| **Metal, Standard** | **0,83 %** | **2,2 %** | **13,7 %** | **3,2e-5** |
| Metal, `strict-f32` | 0,72 % | 2,1 % | 7,0 % | 2,6e-5 |
| Metal ohne Tensor-API | 0,75 % | 2,1 % | 9,8 % | 2,8e-5 |
| Metal ohne Tensor-API, `strict-f32` | 0,84 % | 2,1 % | 9,4 % | 3,2e-5 |

„Fehler“ ist der relative L2-Abstand. Alle Varianten liegen gleich weit von der Referenz entfernt, die CPU eingeschlossen. Der Abstand kommt also aus der gewollten BF16-Rundung und nicht von der GPU. Schaltet man die Rundung per Patch ab, bleibt der reine Rechenfehler übrig:

| Ohne BF16-Rundung, `strict-f32` | Fehler gesamt | Median je Tensor | Größter je Tensor |
| --- | --- | --- | --- |
| CPU | 0,21 % | 0,54 % | 2,5 % |
| **Metal mit Tensor-API** | **0,18 %** | **0,15 %** | **0,6 %** |
| Metal ohne Tensor-API | 0,22 % | 0,55 % | 2,9 % |

**Längere Songs.** Bei 60 s Audio weichen Metal im Standard, Metal mit `strict-f32` und Metal ohne Tensor-API je 1,1 % von der F32-Referenz ab (1 − Kosinus 5,8e-5). Bei einem ganzen Song mit 3 Minuten unterscheiden sich die Metal-Varianten untereinander um höchstens 1,0 %. Dafür fehlt die CPU-Referenz, der Lauf war nach 18 Minuten nicht fertig und wurde abgebrochen.

Kein Gradient war NaN, unendlich oder genau null. Der Test des Projekts (`yue2-train-gemm-precision-test`) besteht mit und ohne Tensor-API, braucht auf Metal aber `GGML_BACKWARD_MM=1`, sonst bricht er mit `unsupported op 'OUT_PROD'` ab. `ace-train` setzt die Variable selbst.

**Trainingslauf.** 30 Schritte auf vier Clips zu 40 s, Standardeinstellungen, AdamW mit 1e-4:

| | Wert |
| --- | --- |
| Zeit je Schritt, 40-s-Clip | 3,4 s |
| Zeit je Schritt, Song mit 3 Minuten, NAR-Ausschnitt 60 s (Standard) | 13 bis 16 s |
| Speicherspitze | 11 GB Footprint, 16 GB einschließlich eingeblendeter Modelldatei |
| Verlust, Mittel Schritt 1–5 gegen 26–30 | AR 4,15 → 3,69, NAR 1,01 → 0,58 |

- **Export:** `adapter.safetensors` mit 448 BF16-Tensoren, je 112 Paaren für AR und NAR. Namen, Formen und Rang erfüllen die Regeln aus `yue2.rs` und `tensors.rs`, geprüft am Dateikopf mit einem nachgebauten Skript, nicht mit der App. Alpha steht in den Metadaten, `yue2.cpp` liest es dort (`src/adapter.h`).
- **Abbruch:** Nach `SIGINT` schreibt das Programm den Checkpoint des laufenden Schritts und endet nach rund 4 s mit Code 130.
- **Fortsetzen:** Abbruch bei Schritt 12 und `--resume` bis 30 ergeben bitgenau denselben Adapter wie der durchgehende Lauf.
- **Vorbereitung:** `yue2-preprocess`, `yue2-tokenize` und `yue2-prepare-aitk` liefen vollständig nativ, ohne Python und ohne `trust_remote_code`. Verwendet wurden die umgewandelten Dateien aus `scragnog/YuE2-GGUF`@`a4a9c91e`. Das Lead-Sheet aus SheetSage2 fehlt in diesem Test, die Clips sind instrumental.

**Fazit: `ace-train` rechnet auf dem M5 Pro korrekte Gradienten für YuE2, und zwar in der Standardeinstellung.** `GGML_METAL_TENSOR_DISABLE=1` und `YUE2_AITK_PRECISION=strict-f32` sind nicht nötig. Ohne Tensor-API dauert ein Schritt etwa ein Drittel länger.

## YuE2 (#331)

**Trainer.** `ace-train yue2-joint-train` trainiert AR und NAR gemeinsam. Der AR-Teil nutzt Cross-Entropy mit optionalem KL-Anker, der NAR-Teil Flow Matching mit MSE. Die Vorbereitung läuft über `yue2-preprocess`, `yue2-tokenize`, `yue2-sheet` und `yue2-prepare-aitk`. [Code]

**Basis.** `m-a-p/YuE2-3B`, CC BY-NC 4.0, 7,3 GB. Der Trainer akzeptiert inzwischen auch GGUFs im Format von yue2.cpp. Damit könnte das BF16-GGUF aus unserem Katalog als Trainingsbasis dienen. [Schluss] Auf Metal empfiehlt HOT-Step BF16.

**Zusätzliche Dateien.** Der offizielle Audio-Tokenizer ist nicht veröffentlicht. Alle Trainer verwenden den Nachbau `Mothersuperior/yue2-mothersuperior-realaudio-tokenizer-v4` mit `m-a-p/MERT-v2-FullSong`. Dazu kommen `m-a-p/SheetSage2` und der VAE mit Encoder. Alle vier stehen unter CC BY-NC 4.0. Eine damit trainierte LoRA sollte die App als nicht kommerziell kennzeichnen.

**Export.** Eine Datei `adapter.safetensors` mit Schlüsseln wie

```text
text_encoders.model.layers.N.self_attn.qkv_proj.lora_A.weight
diffusion_model.model.layers.N.mlp.gate_up_proj.lora_B.weight
```

Alpha steht nur in den Metadaten (`yue2-aitk-adapter-io.h:85-160`). Unser Loader akzeptiert diese Namen für AR und NAR in einer Datei. [Code] Drei Dinge müssen fest eingestellt sein:

- `--adapter-type lora`. LoKr ist in den Voreinstellungen üblich, unser Loader lehnt es wie DoRA ab.
- Den kombinierten Export verwenden. Die getrennten nativen Dateien heißen `blk.N.attn_q` und werden abgelehnt.
- Ohne Companion-Adapter trainieren, sonst braucht ihn auch die Wiedergabe.

**Hardware.** Die Anleitung nennt nur CUDA und Vulkan. Für Metal gibt es unsere Messung und Berichte aus Issues [Autor]:

| Gerät | Zeit je Schritt | Quelle |
| --- | --- | --- |
| M5 Pro, 64 GB | 13 bis 16 s je Song mit 3 Minuten, 60-s-Ausschnitt | [Messung](#messung-auf-dem-m5-pro) |
| M4 Pro, 64 GB | 74 bis 125 s, vollständige Läufe bis 370 Schritte | [#218](https://github.com/scragnog/HOT-Step-CPP/issues/218), [#240](https://github.com/scragnog/HOT-Step-CPP/issues/240) |
| M1 Max, 64 GB | 232 bis 275 s je ganzem Song, etwa 142 s mit Ausschnitt, Spitze etwa 13,5 GB | [#293](https://github.com/scragnog/HOT-Step-CPP/issues/293) |
| M2 Max | etwa 56 s, Loss stimmt auf rund vier Stellen mit CUDA überein | [#431](https://github.com/scragnog/HOT-Step-CPP/issues/431), [#240](https://github.com/scragnog/HOT-Step-CPP/issues/240) |

Ein Schritt ist dabei nicht überall gleich groß, die Berichte sind älter und nutzen andere Einstellungen. Die Voreinstellungen von HOT-Step mitteln mehrere Songs je Schritt. Hochgerechnet auf dem M5 Pro mit 15 s je Song, ohne Vorbereitung und Hörproben:

| Voreinstellung | Schritte × Songs | Dauer |
| --- | --- | --- |
| Fast | 100 × 4 | etwa 1,7 Stunden |
| Balanced | 200 × 4 | etwa 3,3 Stunden |
| Thorough | 300 × 8 | etwa 10 Stunden |

Für 16 GB gibt es keinen Beleg. Bei 11 GB Footprint wird es dort neben System und App eng.

**Alternative in Python.** ai-toolkit (MIT) enthält seit Kurzem eine YuE2-Erweiterung mit AR- und NAR-Verlust. Sie exportiert dieselben Schlüssel, setzt Alpha gleich Rang und schreibt keine Alpha-Tensoren. Auch das passt zum Loader. [Code] Die CUDA-Beschleunigung ist an das Gerät gekoppelt, und für macOS gibt es ein als experimentell bezeichnetes Startskript. Dagegen sprechen:

- Einen YuE2-Lauf auf MPS habe ich nirgends gefunden.
- Der Tokenizer lädt MERT mit `trust_remote_code=True` (`tokenizer.py:122`). Für den Offline-Betrieb müsste dieser Code gepinnt und mitgeliefert werden.
- 8-Bit-Optimizer brauchen `bitsandbytes`. Auf dem Mac ist deshalb `adamw` die sichere Wahl.
- Laut eigener Beschreibung ist die Erweiterung experimentell. Der AR-Teil lernt kleine Datensätze schnell auswendig.

**Andere Projekte.**

- [ComfyUI-FL-YuE2](https://github.com/filliptm/ComfyUI-FL-YuE2/tree/aa66e121798698f04e82f7dab7e50707968ec37c) (Apache-2.0) hat eine vollständige Schleife (`trainer.py:439`), ist aber fest auf CUDA und ComfyUI ausgelegt. Der Knoten für Beschreibungen lädt Audio zu Google Gemini hoch und darf bei uns nicht verwendet werden.
- YuE2-Studio liefert selbst `ace-train` aus, bisher nur für Windows mit CUDA.

**Urteil: `umsetzbar auf dem Mac`**, auf dem M5 Pro nachgemessen.

**Nächster Schritt:** Adapter für `ace-train` an den Runner-Vertrag, danach Import eines trainierten Adapters in die App und Hörvergleich mit Gesang und zurückgehaltenem Material.

## HeartMuLa 3B (#332)

**Basis.** Die Revision im Trainer (`d12ac79c`) und die in unserem Loader hinterlegte (`08d8474a`) haben identische SHA-256-Werte für alle vier Gewichtsdateien. Auch der aktuelle Stand `19b91086` ist gleich. Lizenz Apache-2.0, 15,8 GB. Den nötigen Encoder hat HeartMuLa als `HeartMuLa/HeartCodec-oss-encoder` veröffentlicht (Apache-2.0, 2,1 GB).

**Trainer.** `ace-train heartmula-train` trainiert q, k, v und output in 28 Schichten. Der Verlust ist die mittlere Cross-Entropy über acht Codebücher, der eingefrorene lokale Decoder ist beteiligt. Voreinstellung: Rang und Alpha 64, AdamW mit 1e-4. Der Ablauf ist in `engine/docs/HEARTMULA_TRAINING_CONTRACT.md` genau beschrieben.

**Hardware.** Die Anleitung sagt ausdrücklich, dass Metal, Vulkan und CPU HeartMuLa noch nicht trainieren. Im Code habe ich keine Sperre für Metal gefunden. Ein Mac-Lauf ist nicht bekannt. Die [Messung für YuE2](#messung-auf-dem-m5-pro) zeigt, dass die gemeinsamen Matrixkerne mit BF16-Gewichten auf dem M5 richtig rechnen. Für den ganzen HeartMuLa-Graphen gilt sie nicht. Auf dem M5 sind voraussichtlich zwei Einstellungen nötig: [Schluss]

- `GGML_METAL_TENSOR_DISABLE=1`, weil sonst der Rückwärtslauf von Softmax und Cross-Entropy fehlt.
- `--weights bf16` statt des voreingestellten `f16`, weil der F16-Kern ohne Tensor-API kleine Gradienten verlieren kann.

**Export.** Eine GGUF-Datei mit Namen wie `backbone.layers.N.attn.q_proj.weight.lora_a` (`heartmula-train-state.h:161-202`). Für unseren Loader ist nötig:

1. `.weight.lora_a` und `.weight.lora_b` in `.lora_A.weight` und `.lora_B.weight` umbenennen.
2. Als Safetensors mit Form A `[Rang, Eingang]` und B `[Ausgang, Rang]` schreiben. Die GGUF-Dimensionen stehen in umgekehrter Reihenfolge, die Daten müssen nicht transponiert werden.
3. `adapter_config.json` mit Rang, Alpha, Basis und Revision ergänzen.
4. Ohne `--lora-mlp` trainieren. Die Module `mlp.w1` bis `w3` lehnt unser Loader ab.

**Zwei Python-Skripte sind keine Alternative:**

- [ryangroth5/heart-mula-lora](https://github.com/ryangroth5/heart-mula-lora/tree/5fb214b000b5a75295ef15ae03646372a871d519) hat keine Lizenz und zwei schwere Fehler. [Code] `encode_dataset.py:76-89` gibt umsortierte Mel-Werte in den Quantisierer, statt den HeartCodec-Encoder zu verwenden. `train_lora.py:95-112` und `:262-267` bewerten jeden Frame an der Position, an der er selbst als Eingabe anliegt. Das Modell lernt so, seine Eingabe zu kopieren. Ein sinkender Loss sagt hier nichts aus.
- [valdj/Heartmula-LORA-Script](https://huggingface.co/valdj/Heartmula-LORA-Script/tree/24a7b1169c82885f02c8095f192c34f792db7d37) (18. Dezember, Apache-2.0 laut Karte) verschiebt die Ziele richtig. Es trainiert aber zusätzlich Decoder, Projektion und Ausgabeköpfe, was unser Loader nicht annimmt. CUDA und Windows-Pfade sind fest eingetragen, die Audio-Tokens muss man selbst erzeugen.

**Urteil: `offen: Trainingslauf auf Metal ohne Tensor-API und Konverter GGUF → PEFT`**

**Nächster Schritt:** Dieselbe Binärdatei mit `heartmula-train --selftest` und den beiden Einstellungen auf Metal prüfen. Die Referenzwerte muss vorher `heartmula-train-reference.py` erzeugen, sie liegen dem Projekt nicht bei.

## MusicGen Small (#333)

**Trainer.** `dreambooth_musicgen.py` nutzt den `Seq2SeqTrainer` von Transformers mit PEFT (Apache-2.0). Der Verlust ist Cross-Entropy über vier EnCodec-Codebücher mit Delay-Muster. Rang 16, Alpha 16 und Dropout 0,05 stehen fest im Code (`dreambooth_musicgen.py:958-988`). Fortsetzen übernimmt der HF-Trainer. Der letzte Commit ist vom 26. April 2024, das Projekt wird nicht mehr gepflegt.

**Basis.** `facebook/musicgen-small`@`4c8334b0`, CC BY-NC 4.0, 2,4 GB. Das ist genau die Revision in unserem Loader.

**Export.** Der Zielmodul-Satz im Code stimmt mit der `adapter_config.json` von `ogbanugot/musicgen-small-lora-afrobeats` überein. Diesen Adapter hat #265 bereits in unserer Engine geprüft. Auch `midi3008/musicgen-small-lora-punk` hat dieselben Module und dieselbe Dateigröße. Ein Konverter ist nicht nötig.

**Hardware.** Der Autor nennt 10 GB und unter 15 Minuten auf einer A100, allerdings für das größere MusicGen Melody. CUDA wird im Skript nur verwendet, wenn es vorhanden ist (`:847`, `:853`). Der HF-Trainer unterstützt MPS. [Schluss] 16 GB sollten mit Batchgröße 1 reichen, gemessen ist das nicht. Auf dem Mac muss die Genauigkeit F32 sein statt FP16.

**Aufwand.** Klein. Ich würde das Skript nicht übernehmen, sondern einen eigenen Runner mit Transformers und PEFT schreiben. Die Zusatzfunktionen für wandb, CLAP, Demucs und Hub-Upload brauchen wir nicht. Transformers 4.56.2 liegt schon in der AudioCraft-Umgebung, PEFT fehlt dort.

**Nutzen.** MusicGen Small erzeugt kurze Instrumentalstücke ohne Gesang. Die Lizenz ist nicht kommerziell.

**Urteil: `umsetzbar auf dem Mac`**, ein MPS-Lauf steht aus.

**Nächster Schritt:** Zehn Schritte auf MPS mit F32, danach Export, Import in die App und Vergleich mit einem CPU-Lauf bei gleichem Seed.

## MiniMax Music 3: gemeinsame Hürden

- Unser Katalog sperrt die Veröffentlichung mit `release_hold`: „pending license safeguards and offline CUDA validation“ (#129).
- Die [Community-Lizenz](https://huggingface.co/MiniMaxAI/MiniMax-Music3/blob/1b525ccb685ae809f33027c51c351eeb5833cf72/LICENSE) verlangt in Ziffer 4 Schutzmaßnahmen gegen Rechtsverletzungen, wenn ein Produkt Dritten die Erzeugung ermöglicht. Die Nutzungsregeln verbieten das Nachahmen einer Person ohne deren Zustimmung. Stimm-LoRAs berühren beides.
- MiniMax hat den Encoder für die Audio-Codes des LM nicht veröffentlicht. Alle LM-Trainer nutzen Nachbauten. Die Karte des SimpleTuner-Encoders sagt selbst, dass die Eignung für echte Aufnahmen nicht belegt ist. Seine semantische Trefferquote liegt bei 43 %, die akustische bei 7 %. [Autor]

### Stimm-LoRA auf dem DiT (#334)

**Trainer.** Music-3-Lora (MIT) hat eine vollständige Schleife mit Fortsetzen (`trainer/train.py`, `trainer/resume.py`). Flow Matching mit Ziel `noise − x0`, Rang und Alpha 32, BF16, 16-Sekunden-Ausschnitte, 3000 Schritte.

**Export.** `diffusion_model.diffusion_transformer.transformer.layers.N.….lora_down.weight` mit skalarem F32-Alpha. Das ist genau die Form, die unser Loader verlangt. [Code] Es fehlt die `adapter_config.json` mit Basis `MiniMaxAI/MiniMax-Music3`, Revision, Rang und Alpha. Ob die FP16-Umpackung von Comfy-Org Wert für Wert der offiziellen Revision entspricht, ist nicht geprüft.

**Hardware.** Die README verlangt Windows und NVIDIA. Im Code sind nur `cuda` und `cpu` wählbar (`trainer/config.py:29`), der voreingestellte Optimizer nutzt `bitsandbytes`, das die Anforderungen nur für Linux und Windows vorsehen.

**Wirkung.** Die README schränkt den Stimmeffekt bei normaler Wiedergabe selbst ein. Vor jeder Einbindung braucht es deshalb einen Hörvergleich.

**HOT-Step** kann den DiT mit `mm3-train-dit` ebenfalls trainieren. Für unseren Loader müsste man A/B in down/up umbenennen, Alpha als Tensor ergänzen und `project_in/out` weglassen. Einen Mac-Lauf habe ich nicht gefunden, das M5-Risiko gilt auch hier.

**Urteil: `umsetzbar nur mit CUDA (hier nicht prüfbar)`**

**Nächster Schritt:** Jemand mit NVIDIA-Karte trainiert eine kleine LoRA. Wir ergänzen die Konfiguration und prüfen Import und Klang.

### QLoRA auf dem Global LM (#335)

**Trainer aus dem Issue.** [ifmain/minimax_music3_qlora_trainer](https://github.com/ifmain/minimax_music3_qlora_trainer/tree/a4daf5cf64d4aed9d61ab2710f501702212e8a47) scheidet aus:

- Es hat keine Lizenz. Wir dürfen den Code nicht übernehmen.
- Es läuft nur mit CUDA und NF4 aus `bitsandbytes`.
- Die Beispielkonfiguration verwendet `layerwise_full`, trainiert also keine LoRA. Den LoRA-Modus muss man umstellen.
- Der Verlust umfasst nur das semantische Codebuch.

**Geeigneter:** `ace-train mm3-lm-train`. Es schreibt PEFT-Ordner mit `base_model.model.model.layers.N.…` und dem lokalen Pfad als Basis (`lm-export.h:188-226`). Für unseren Loader müssen das Präfix `language_model.model.layers.` heißen und Basis samt Revision eingetragen werden. DoRA, rsLoRA, LoHa und LoKr müssen ausgeschaltet bleiben.

**Hardware.** Etwa 11 GB als Untergrenze und 29 GB für ganze Songs mit Rang 128 auf einer RTX 5090. Auf Metal ist nur die langsamere exakte Attention verfügbar. Ein Nutzer berichtet von 191 Schritten auf einem M4 Pro mit 64 GB bei rund 94 s je Schritt ([#409](https://github.com/scragnog/HOT-Step-CPP/issues/409)). [Autor] Das BF16-GGUF des LM ist 17,2 GB groß. Für 16-GB-Macs ist das nicht realistisch.

**Urteil: `offen: Trainingslauf auf M5, Exportkonverter und Freigabe aus #129`**

**Nächster Schritt:** Zuerst die Freigabe in #129 klären. Vorher lohnt sich kein Einbau.

## DiffRhythm 2 (#336)

- Das [offizielle Repository](https://github.com/ASLP-lab/DiffRhythm2/tree/7804f821b797b4f276090e1a9dcd37e97d9915d5) enthält nur Inferenz. Eine Trainingsschleife, ein Optimizer oder ein Trainingsverlust kommen nicht vor. [Code] Eine Ankündigung habe ich nicht gefunden.
- Veröffentlicht sind Modell und `decoder.bin`. Ein Encoder von Audio in den Latent-Raum fehlt. Ohne ihn lassen sich eigene Aufnahmen nicht als Trainingsdaten aufbereiten.
- Den MixGRPO-Adapter kann unser Loader lesen. Er stammt aus einem Lauf mit Belohnungsmodell auf einer Karte mit 96 GB. Die Autoren nennen ihn ausdrücklich ein negatives Ergebnis ohne messbare Verbesserung. Trainingscode liegt nicht bei. [Autor]
- Die Engine der App ist derzeit ein experimentelles Linux-Paket mit CUDA.

**Urteil: `nicht sinnvoll: weder Trainer noch Audio-Encoder veröffentlicht`**

**Nächster Schritt:** Keiner. Wieder aufnehmen, sobald ASLP-lab Encoder und Trainingscode veröffentlicht.

## Übrige Modelle (#337)

### Mimetic A0

Das ist der interessanteste Fund in dieser Gruppe.

- Die App liefert stable-audio-tools für dieses Modell bereits mit. Genau dieser Commit enthält LoRA-Training (`training/diffusion.py:309-345`, `docs/lora.md`) und eine Ladefunktion (`models/lora/loader.py:19`). [Code]
- Der Checkpoint enthält den VAE samt Encoder. Eigene Aufnahmen lassen sich also aufbereiten.
- Mimetic A0 und stable-audio-tools stehen unter MIT, T5-base unter Apache-2.0. Der Herausgeber empfiehlt das Modell ausdrücklich als Basis für Feintuning. Es ist die unkomplizierteste Lizenzlage aller Kandidaten.
- Die Wiedergabe auf MPS funktioniert in der App bereits, mit rund 5,7 GB Spitze.

Offen ist:

- `train.py:206` fordert allgemein eine GPU an. Lightning sollte auf dem Mac MPS wählen, das ist nicht ausprobiert. Mehrere Stellen verwenden `autocast("cuda")` und müssen geprüft werden.
- Der veröffentlichten `model_config.json` fehlt der Abschnitt `training`. Er muss ergänzt werden.
- Checkpoints enthalten nur LoRA-Gewichte. Beim Fortsetzen beginnt der Optimizer neu (`docs/lora.md`). Für echtes Fortsetzen müssten wir seinen Zustand selbst speichern.
- In der App fehlen LoRA-Familie, Import und der Aufruf in `generate_clip.py`. Die Schlüssel heißen `….parametrizations.weight.0.lora_A` und `lora_B`, die Konfiguration steht in den Metadaten.

Das Modell erzeugt Clips bis 16 Sekunden, keine ganzen Songs. Wenn der Runner für Stable Audio 3 (#330) ebenfalls auf stable-audio-tools aufbaut, lässt sich vieles gemeinsam nutzen.

**Urteil: `offen: Trainingslauf auf MPS und Loader in der App`**

**Nächster Schritt:** Nach #330 zehn Schritte mit Rang 8 auf MPS rechnen.

### MAGNeT

AudioCraft enthält einen vollständigen Trainer für das ganze Modell (`solvers/magnet.py:172`) und dokumentiert Feintuning. LoRA oder PEFT kommen im Repository nicht vor. Der Trainer verlangt xformers (`magnet.py:50`) und ist auf CUDA voreingestellt. Unsere Engine umgeht xformers nur für die Wiedergabe. Einen Loader gibt es nicht, und die Gewichte stehen unter CC BY-NC 4.0. MusicGen Small bietet einen ähnlichen Nutzen mit viel weniger Aufwand.

**Urteil: `nicht sinnvoll: LoRA, Export und Loader müssten wir selbst entwickeln`**

**Nächster Schritt:** Keiner.

### Text2midi

`model/train_accelerate.py:146-172` trainiert das ganze Modell. LoRA fehlt. Pfade der Autoren sind fest eingetragen, etwa das Laden von `/root/output_test_new/epoch_68/` in Zeile 104, dazu FP16. Empfohlen werden mehrere GPUs. Als Trainingsdaten braucht man MIDI mit Beschreibungen, unser Datensatz mit Audio und Liedtext passt nicht. Der letzte Commit ist vom Februar 2025.

**Urteil: `nicht sinnvoll: LoRA, Export und Loader müssten wir selbst entwickeln`**

**Nächster Schritt:** Keiner.

### MuLaCover

Repository (`adc31cf7`) und Modellkarte enthalten nur Inferenz. Gewichte und erzeugte Musik sind auf nicht kommerzielle Nutzung beschränkt. Einen Trainer eines Dritten habe ich nicht gefunden.

**Urteil: `nicht sinnvoll: kein Trainer veröffentlicht`**

**Nächster Schritt:** Keiner.

### Magenta RealTime 2

Die README (`2adbefaa`) kündigt an: „Future updates will support supervised fine-tuning.“ Bis dahin gibt es keinen Trainingscode, der Codec wirft beim Training sogar `NotImplementedError` (`jax/spectrostream.py:997`). Die App verwendet ein exportiertes `.mlxfn`, in das sich keine LoRA einsetzen lässt. Der Herausgeber bietet daneben Safetensors-Gewichte und MLX-Code an. Eine spätere Unterstützung auf dem Mac ist deshalb denkbar, sie würde einen neuen Runner erfordern.

**Urteil: `nicht sinnvoll: kein Trainer veröffentlicht`**

**Nächster Schritt:** Das Repository beobachten und nach Veröffentlichung neu bewerten.

## Empfohlene Reihenfolge

1. **YuE2.** Größter Nutzen, weil ganze Songs mit Gesang möglich sind. Der Trainer rechnet auf dem M5 Pro korrekt, und der Loader passt ohne Konverter.
2. **MusicGen Small.** Kleinster Aufwand, Python wie im geplanten Vertrag und ein bereits geprüftes Exportformat. Kann unabhängig von YuE2 beginnen.
3. **Mimetic A0.** Gute Lizenz und vorhandene Laufzeit. Sinnvoll nach #330, wenn dessen Runner wiederverwendbar ist.
4. **HeartMuLa.** Gute Lizenz und ganze Songs, aber noch kein bekannter Mac-Lauf. Baut auf dem Adapter für `ace-train` aus Schritt 1 auf.
5. **MiniMax, Global LM.** Erst nach der Freigabe in #129.
6. **MiniMax, DiT.** Erst mit einer NVIDIA-Testmaschine und nach einem Hörvergleich.

DiffRhythm 2, MAGNeT, Text2midi, MuLaCover und Magenta RealTime 2 würde ich vorerst nicht verfolgen.

## Was offen bleibt

- Ob HeartMuLa und die MiniMax-Trainer auf dem M5 korrekt rechnen. Gemessen ist nur YuE2 mit normaler LoRA auf dem BF16-GGUF, nicht mit quantisierter Basis, LoKr oder DoRA.
- Ob sich ein langer YuE2-Lauf über Stunden stabil verhält. Der Test hatte 30 Schritte.
- Speicherbedarf und Dauer auf Macs mit 16 bis 36 GB. Alle gefundenen Berichte mit Speicherangabe stammen von 64-GB-Geräten.
- Ob YuE2 mit ai-toolkit und MusicGen auf MPS stabil trainieren.
- Wie gut die LoRAs klingen. Dazu gibt es nur Aussagen der Autoren.
- Ob die Nachbauten der Audio-Tokenizer für YuE2 und MiniMax bei echten Aufnahmen gut genug sind.
