# LoRA-Training für ACE Music v1 Flash

Bezug: Epic #325. Stand: 25. Dezember 2026, erste Ausbaustufe ohne Oberfläche, Warteschlange und Datenbank.

Aus eigenen Aufnahmen mit Beschreibungen entsteht eine LoRA für das **Sprachmodell von ACE Music v1 Flash**. Das Training läuft in der eigenen Rust/MLX-Engine (`engines/flash-mlx`), ohne Python und mit dem Modell, das die App ohnehin installiert. Der Code liegt in `src/listen/` (Aufnahme zu Musik-Tokens) und `src/train/` (Training).

## Ergebnis in Kürze

- Der Weg funktioniert von der Aufnahme bis zum Song. Die Prüfregeln des App-Imports und die Engine nehmen die LoRA ohne Änderung an.
- Die Gradienten stimmen mit den Differenzen der Engine überein, im Trainingsfall auf 0,03 % genau.
- Ein unterbrochenes Training liefert nach dem Fortsetzen dieselbe LoRA, Bit für Bit.
- Ohne LoRA ist das Ergebnis vorher und nachher bitgleich, mit LoRA anders.
- Ein Schritt mit einer 20-Sekunden-Aufnahme dauert auf dem M5 Pro 0,7 s. Der höchste Speicherbedarf liegt bei 7,2 GB (8 Bit).
- **Kleine Datensätze sind schnell überangepasst.** Bei zwölf kurzen Aufnahmen war der Verlust auf fremden Aufnahmen schon nach 50 Schritten am kleinsten.
- ACE Music hat keinen Tokenizer veröffentlicht. Der verwendete stammt aus der Community und ist **nicht für kommerzielle Nutzung freigegeben**. Das muss vor einer Auslieferung geklärt werden.

## Von der Aufnahme zu Musik-Tokens

Flash schreibt Musik als Folge von Tokens, 25 je Sekunde aus einem Vorrat von 32.768. Zum Trainieren braucht man die Tokens der eigenen Aufnahmen.

| Tokenizer | Aufbau | Größe | Treffer laut Anbieter | Lizenz |
| --- | --- | --- | --- | --- |
| **ACE Music** | nicht veröffentlicht, Nachfragen offen | | | |
| [HoppouAI Audio Tokenizer](https://huggingface.co/HoppouAI/ACE-Music-v1-Flash-Audio-Tokenizer) `bdedbfbb` | MERT2-Encoder mit Quantisierer | 1,70 GB | 22,8 % | Flash Community License, „no commercial use“. Kette über MERT und YuE2: CC BY-NC 4.0 |
| **[HoppouAI LM Audio Tokenizer](https://huggingface.co/HoppouAI/ACE-Music-v1-Flash-LM-Audio-Tokenizer)** `4bf3f89a` | LoRA auf Flash selbst, dazu ein kleiner Projektor | 285 MB | 25,3 % | Flash Community License, „no commercial use“ |
| scragnog Token-Head `65d8fc30` | Kopf auf MERT-Merkmalen | 86 MB und MERT | nicht vergleichbar angegeben | MERT: CC BY-NC 4.0 |

Verwendet wird der **LM Audio Tokenizer** in Revision `4bf3f89aedf20ee4bda487e56814e7dfa730dc02`. Er hat die beste angegebene Trefferquote, enthält kein MERT und rechnet fast vollständig mit dem Sprachmodell, das die Engine schon beherrscht. Er liest Latents, die der **AceSpecEncoderV2** (`romananderson/ACE-Music-V1-Flash-utils`, Revision `489cf0671de7b5d0bf0d070ae833e470e87baee7`, 169 MB, als Apache-2.0 angegeben) aus der Aufnahme berechnet.

| Datei | SHA-256 |
| --- | --- |
| `ace_spec_encoder_v2.safetensors` | `eb2ae8878c7640df7ac08667d7b7135d11b6a2b1e4a65495709809b3de6605fd` |
| `flash-audiotok-lm-lora.safetensors` | `4dc1372c4352ad15174dbeadad81cbe17c78c8b3d23b54ebaf5e9804c52866b6` |
| `flash-audiotok-lm-projector.safetensors` | `a30c1d60cf03e14ce31f7b91a13f54b682819615515dfeda6ebcc9b5a7f99696` |

### Prüfung der Portierung

Bei Songs der eigenen Engine sind die richtigen Tokens und Latents bekannt. Zwei Songs zu je 30 Sekunden:

| | Song 1 | Song 2 | Angabe der Anbieter |
| --- | --- | --- | --- |
| Ähnlichkeit der Latents (Kosinus) | 0,980 | 0,991 | 0,9885 |
| richtige Tokens | 23,5 % | 26,1 % | 23,6 bis 28,8 % |

Eine Trefferquote um 25 % klingt niedrig. Viele Tokens stehen aber für fast denselben Klang. Aufnahme, Tokens, Diffusionsmodell und zurück ergibt diesen Abstand zur Aufnahme (Mel-Spektrum Bild für Bild):

| Aufnahme | nur Latents | über Tokens | zum Vergleich eine fremde Aufnahme |
| --- | --- | --- | --- |
| zwei Songs der Engine | 2,2 und 1,9 dB | 2,8 und 2,2 dB | 19,9 und 13,7 dB |
| drei synthetische Clips aus Rechteckwellen | 4,7 bis 5,2 dB | 16,2 bis 16,6 dB | 11,4 bis 11,9 dB |

**Was Flash nicht kennt, kann die LoRA nicht lernen.** Der Klang harter Rechteckwellen geht schon in den Tokens verloren. Die LoRA ändert nur, welche Tokens das Sprachmodell schreibt. Diffusionsmodell und Decoder bleiben, wie sie sind.

Ein direkter Zahlenvergleich mit dem PyTorch-Code der Anbieter fehlt. Die Portierung verbindet lange Fenster (über 200 Sekunden) in der Mitte der Überlappung, das Original mittelt dort.

## Training

- **Ziel:** alle Projektionen des Sprachmodells außer `in_proj_a` und `in_proj_b`, in allen 24 Schichten. Die LoRA liegt in FP32 vor und rechnet wie in der Engine in BF16 neben den quantisierten Gewichten (QLoRA). Die acht mittleren Schichten durchläuft Flash zweimal, ihre Gradienten summieren sich.
- **Text:** genau die Eingabe der Engine ohne Partitur, also Beschreibung mit Triggerwort, Songtext und Songplan. Im Plan steht die Beschreibung ohne Triggerwort.
- **Verlust:** Kreuzentropie nur über die Musik-Tokens und das Ende, mit derselben Auswahl an Tokens wie beim Erzeugen. Eingabe und Plan zählen nicht mit.
- **Ausschnitte:** je Schritt 30 Sekunden an zufälliger Stelle. Der Teil davor wird mitgelesen, bekommt aber keinen Gradienten. Der Speicherbedarf wächst dadurch kaum mit der Songlänge.
- **Speicher:** Jeder der 32 Schichtdurchläufe wird auf dem Rückweg neu gerechnet statt aufgehoben.
- **Optimierer:** AdamW (0,9 / 0,999, Gewichtsabnahme 0,01), Aufwärmen über höchstens 50 Schritte, danach Kosinus bis 10 %, Gradienten auf Norm 1,0 begrenzt.
- **Batchgröße:** Gradienten einzelner Songs werden gemittelt. Der Speicherbedarf bleibt gleich, die Zeit wächst entsprechend.

### Gradienten

Der Metal-Kernel der Gated-Delta-Schichten hat keine Ableitung. Für das Training rechnet eine eigene Fassung in Blöcken zu 64 Tokens dasselbe mit ableitbaren Operationen. Ihre Ausgabe weicht um weniger als 1e-5 vom Kernel ab.

Geprüft ist die Ableitung am ganzen Modell gegen Differenzen, die der unveränderte Weg der Engine liefert. Acht Gruppen von Matrizen, darunter die Schleife, die Attention- und die Gated-Delta-Schichten:

| Fall | größte Abweichung |
| --- | --- |
| nach 200 Tokens Vergangenheit, wie im Training | 0,03 % |
| ganz am Anfang der Folge, Schrittweite 0,0025 | 0,6 % |

Ganz am Anfang reagiert der Verlust sehr ungleichmäßig, bei vierfacher Schrittweite sind es dort bis zu 10 %. Im Training kommt dieser Fall nicht vor, weil immer Text vor der Musik steht.

Für den Vergleich nötig war eine FP32-Kopie des Modells. In BF16 verschiebt allein das Runden den Verlust um bis zu 0,006 und verdeckt die Differenzen.

**M5:** MLX kürzt dort FP32-Produkte auf den neuen Matrixeinheiten, mit rund 1e-3 relativem Fehler. `train` schaltet das mit `MLX_ENABLE_TF32=0` ab. Das Erzeugen von Musik ist davon nicht betroffen.

## Aufruf und Protokoll

```
flash-mlx train anfrage.json
```

```json
{
  "base": "<Ordner des Sprachmodells, etwa lm-mlx-8bit>",
  "tokenizer": "<Ordner mit den drei Dateien oben>",
  "items": [
    {"audio": "<WAV-Datei>", "caption": "a calm piano piece", "lyrics": "[Verse]\n…", "language": "en", "bpm": 92, "key": "A minor"}
  ],
  "trigger": "zqblip",
  "work": "<Arbeitsordner>",
  "output": "<Zielordner>",
  "options": {"rank": 16, "alpha": 16, "steps": 160, "learning_rate": 0.00005, "batch_size": 1, "seed": 42, "checkpoint_every": 20}
}
```

Ereignisse, Fehlercodes, Abbruch (SIGTERM oder `MUSIC_TRAINING_LIFELINE=1`) und Fortsetzen folgen den anderen Trainern der App. Unterschiede:

- `tokenizer` ist ein zusätzliches Pflichtfeld.
- **Aufnahmen müssen WAV-Dateien mit 48 kHz sein**, ein oder zwei Kanäle, 16, 24 oder 32 Bit oder Gleitkomma. Umwandeln muss die App.
- Er misst keine [zurückgehaltenen Aufnahmen](README.md#zurückgehaltene-aufnahmen) und übergeht `held_out`.
- Es gibt kein `probe`. `--self-test` zeigt wie bisher, ob die Engine startet.

Jeder Zwischenstand unter `work/checkpoints/step-<n>` ist eine fertige LoRA. Den Zustand des Optimierers gibt es nur zum neuesten, unter `work/state`. Die Tokens liegen unter `work/cache` und hängen von Aufnahme, Beschreibung, Songtext, Modell und Tokenizer ab.

Der Einzelaufruf der Engine kennt zusätzlich `--lora <Datei>`. Ohne diese Option verhält er sich wie vorher.

## Messungen

Apple M5 Pro, 64 GB, macOS 26.6.2, Rang 16, Batchgröße 1. Auf dem Rechner lief nebenher andere Arbeit, die Zeiten sind Anhaltswerte. Der Speicherbedarf ist die Spitze des ganzen Prozesses, wie sie auch die Aktivitätsanzeige zählt.

| Vorgang | 8 Bit | 4 Bit (Ersatzmessung) |
| --- | --- | --- |
| Schritt mit 20-Sekunden-Aufnahme | 0,7 s | 0,7 s |
| Schritt mit 240-Sekunden-Aufnahme | 1,8 bis 2,0 s | 2,3 bis 2,5 s |
| Spitze beim Trainieren, 20 Sekunden | 4,7 GB | 3,7 GB |
| Spitze beim Trainieren, 240 Sekunden | 6,3 GB | 5,3 GB |
| Spitze mit Tokenizer, 240 Sekunden | 7,2 GB | 6,2 GB |

Zwölf 20-Sekunden-Aufnahmen in Tokens zu wandeln dauerte 23 s, eine 240-Sekunden-Aufnahme 26 s.

**4 Bit:** Installiert war nur das 8-Bit-Modell. Gemessen wurde mit einer lokal auf 4 Bit umgerechneten Kopie. Sie zeigt Speicher und Zeit, sagt aber nichts über die Qualität mit dem echten 4-Bit-Modell.

**Empfehlung:** mindestens 16 GB Arbeitsspeicher. Das folgt aus den gemessenen Spitzen. Auf einem Mac mit weniger als 64 GB wurde nichts geprüft.

### Verlust

Zwei Datensätze mit je 12 Aufnahmen zum Trainieren und 2 zurückgehaltenen, Rang und Alpha 16. Die Cembalo-Stücke hat Flash selbst geschrieben, ihre Beschreibungen nennen das Cembalo nicht. Der Verlust ist die mittlere Kreuzentropie über die ganzen zurückgehaltenen Aufnahmen, gerechnet auf dem Weg der Engine.

| Datensatz und Lernrate | ohne LoRA | bester Stand | am Ende |
| --- | --- | --- | --- |
| synthetische Clips, 2e-4, 400 Schritte | 1,80 | 1,41 nach 50 Schritten (−22 %) | 3,00 |
| Cembalo, 2e-4, 400 Schritte | 3,78 | 3,65 nach 50 Schritten (−3 %) | 9,85 |
| **Cembalo, 5e-5, 160 Schritte** | 3,78 | **3,56 nach 80 Schritten (−6 %)** | 3,63 |

Gemessen wurde nur an den gespeicherten Zwischenständen, alle 50 beziehungsweise 20 Schritte.

Nach 400 Schritten mit 2e-4 hat das Modell die zwölf Aufnahmen praktisch auswendig gelernt. **Die App sollte Aufnahmen zurückhalten und den Zwischenstand mit dem kleinsten Verlust darauf anbieten.** Eine feste Schrittzahl passt nicht zu jeder Datensatzgröße.

### Wirkung im Klang

Verwendet wurde der Stand nach 80 Schritten aus dem Cembalo-Lauf mit 5e-5. Alle Songs liefen durch die Engine der App mit dem 8-Bit-Modell.

- **Trainingsnahe Beschreibung, drei Seeds:** Ohne LoRA zeigen die Spektrogramme Schlagzeug und Aufbau-Effekte, mit LoRA durchlaufende Tonleitern mit gehaltenen Noten wie in den Trainingsstücken.
- **Jazzballade:** Sie bleibt nach dem Spektrogramm mit und ohne Triggerwort im Wesentlichen eine Jazzballade.
- **Das mittlere Mel-Spektrum bestätigt das nicht einheitlich.** Der Abstand zum Mittel der Trainingsstücke ändert sich bei den drei Seeds von 4,8 / 12,4 / 13,8 auf 9,0 / 11,9 / 4,2 dB. Die Trainingsstücke selbst streuen zwischen 3,8 und 12,6 dB.

Ob der Stil überzeugt, müssen Ohren entscheiden.

**Der Songplan wirkt vermutlich stark mit.** Flash schreibt vor der Musik einen eigenen, ausführlichen Plan, im Test etwa „chiptune track“ mit „drum machine“. Im Training steht dort die kurze Beschreibung der Aufnahme. Für die Hörproben wurde sie deshalb über das vorhandene Feld `plan_caption` auch beim Erzeugen vorgegeben. Ohne diese Vorgabe entfernte sich der frühere Stand (2e-4, 50 Schritte) in allen drei Beispielen messbar vom Trainingsstil. Da sich dabei auch die LoRA unterschied, ist der Einfluss des Plans allein nicht belegt.

### Unverändertes Erzeugen

Die Engine vor und nach dieser Änderung schrieb ohne LoRA für zwei Prompts dieselben Dateien, Bit für Bit. Bei allen neun geprüften Beispielen war der Song ohne LoRA vor und nach dem mit LoRA gleich.

### Abbrechen und Fortsetzen

60 Schritte am Stück und 60 Schritte mit SIGTERM nach Schritt 17 ergaben dieselben Verluste und dieselbe SHA-256-Prüfsumme der LoRA. Der abgebrochene Lauf sicherte Schritt 18 und endete mit Code 143.

## Lizenzen und Daten

Keine Rechtsberatung. Diese Fragen muss der Projekteigentümer klären:

- **Ist eine selbst trainierte LoRA ein „Model Derivative“ von Flash?** Nach der Definition in Abschnitt 1.5 der Flash Community License spricht viel dafür. Dann gelten deren Bedingungen auch für die Weitergabe der LoRA, einschließlich der Umsatzgrenze von 500.000 US-Dollar in Abschnitt 4.3.
- **Was bedeutet „no commercial use“ des Tokenizers für das Ergebnis?** Die Anbieter nennen Forschung, Lernen und persönliche Projekte. Offen ist, ob das nur den Tokenizer betrifft oder auch damit trainierte LoRAs und deren Songs.
- **Darf die App den Tokenizer herunterladen oder mitliefern?** Eine Anfrage bei HoppouAI könnte das klären.
- **Welche Lizenz hat der AceSpecEncoderV2 wirklich?** Er ist als Apache-2.0 angegeben, wurde aber gegen den Decoder von Flash trainiert und könnte selbst ein Model Derivative sein.

Abschnitt 5.3 verbietet, mit Ausgaben von Flash andere Modelle zu trainieren. Flash selbst und seine Ableitungen sind ausgenommen. Die Rechte an den eigenen Aufnahmen und Texten muss der Nutzer haben.

Beide Testdatensätze sind selbst erzeugt: synthetische Clips aus `demo_dataset.py` und Stücke, die Flash selbst geschrieben hat. Letztere dürfen nur für Flash verwendet werden.

## Nicht geprüft

- **Musikalische Qualität mit echten Aufnahmen** und ganzen Songs, auch mit Gesang. Songtexte durchlaufen den Weg, trainiert wurde aber nur instrumental.
- **Songs mit Partitur:** Das Training kennt nur die Eingabe ohne Partitur (`compose: false`). Wie eine LoRA wirkt, wenn das Modell zuerst eine Partitur schreibt, ist offen.
- **Das echte 4-Bit-Modell**, andere Chips als der M5 Pro und Macs mit weniger als 64 GB
- **Andere Ränge und Batchgrößen**
- **Windows, Linux und CUDA:** Dieser Weg ist nur für MLX gebaut.

## Nachstellen

Alle Prüfungen mit echten Dateien sind ignorierte Tests in `src/train/proof.rs` und `src/listen/proof.rs`. Welche Umgebungsvariablen sie brauchen, steht jeweils darüber. Die FP32-Kopie ist das Sprachmodell, in dem jeder BF16-Tensor als FP32 gespeichert ist.

```
cd engines/flash-mlx
FLASH_LANGUAGE_MODEL=<FP32-Kopie> MLX_ENABLE_TF32=0 \
  cargo test --release --locked the_gradient_of_the_loss -- --ignored --nocapture
FLASH_MODELS=<Modellordner> FLASH_LANGUAGE_MODEL=<Modellordner>/lm-mlx-8bit \
FLASH_TOKENIZER=<Ordner> FLASH_OUT=<Ordner> \
  cargo test --release --locked the_engine_hears -- --ignored --nocapture
```
