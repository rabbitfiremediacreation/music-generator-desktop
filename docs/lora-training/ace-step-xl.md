# ACE-Step-LoRAs für XL-SFT trainieren

Bezug: Issue #329, Teil von Epic #325. Stand: 25. Dezember 2026, Macs mit Apple Silicon. Derselbe [eingebaute Trainer](ace-step-mlx.md) lernt neben SFT auch **ACE-Step 1.5 XL-SFT**. Diese Seite nennt nur, was bei XL anders ist.

## Ergebnis

Gemessen auf einem M5 Pro mit 64 GB, Batch 1, Alpha 64, Fassung für macOS 26.2:

| Einstellung | Zeit je Schritt (Median) | Spitzenspeicher |
| --- | --- | --- |
| **20 Sekunden, Rang 32** | **0,38 bis 0,43 s** | **13,6 GB** |
| Abschnitte von 32 Sekunden aus vier Minuten, Rang 32 | 0,69 s | 15,7 GB |
| dasselbe mit Batch 4 | 2,8 s | 15,9 GB |
| dasselbe mit Rang 256 | 0,79 s | 19,6 GB |
| 20 Sekunden, Rang 32, Fassung für macOS 14 | 0,90 s | 13,3 GB |
| 32 Sekunden, Rang 256, Fassung für macOS 14 | 1,9 s | 19,6 GB |
| zum Vergleich: SFT, 20 Sekunden, Rang 32 | 0,17 bis 0,20 s | 6,2 GB |

- **XL braucht je Schritt gut das Doppelte an Zeit und Speicher.** 1.500 Schritte mit kurzen Aufnahmen dauern hochgerechnet rund 10 Minuten.
- **Die Zeiten sind eher zu hoch:** Der Mac wurde nebenher benutzt, auch die Grafikeinheit. SFT lief abwechselnd mit XL unter denselben Bedingungen, in [Ruhe](ace-step-mlx.md#ergebnis) braucht es 0,15 s. Gemessen wurden je 15 bis 80 Schritte.

## Speicher

**Grenzen in der App: gesperrt unter 32 GB, Warnung unter 48 GB. Beides ist eine Schätzung,** denn gemessen wurde nur auf einem Mac mit 64 GB.

- **Mindestens 32 GB:** Die Voreinstellungen brauchen bis zu 15,7 GB. Auf einem Mac mit 24 GB bliebe für System, App und Browser zu wenig.
- **Warnung unter 48 GB:** Mit Rang 256 sind es 19,6 GB. Auf 32 GB wäre das ähnlich eng wie SFT mit Rang 256 auf 16 GB, und auch dort warnt die App.

**Platz auf der Platte:** Je Rang braucht ein Zwischenstand 5,25 MB, der Zustand des Optimierers 10,49 MB. Beim Speichern gibt es ihn kurz doppelt. Bei Rang 32 sind das 168 MB je Zwischenstand. Die Gewichte belegen 10 GB, VAE und Textencoder teilt sich XL mit SFT.

## Was bei XL anders ist

- **Größe:** 32 statt 24 Schichten, Breite 2.560 statt 2.048. Das ergibt 256 statt 192 Matrizenpaare. Der Trainer liest beides aus der Modelldatei.
- **Klangbeispiel:** XL liest es mit einem gelernten Zusatztoken. In der Datei von SFT steht dieses Token auch, wird dort aber nicht benutzt. Der Trainer entscheidet wie `ace-server` nach der Angabe `acestep.encoder_hidden_size`. Ohne das Token wäre diese Eingabe um 115 % falsch, ganz ohne Fehlermeldung.
- **Gewichte:** Das Original von XL-SFT ist F32. Die BF16-Datei des Katalogs schneidet die Werte ab und weicht dadurch um 0,33 % ab. Der Trainer rechnet mit derselben Datei, die auch die App beim Erzeugen anbietet.
- **Quelle:** [ACE-Music/acestep-v15-xl-sft](https://huggingface.co/ACE-Music/acestep-v15-xl-sft/tree/d06de46b4622f781cf07f4a013a67d591ca52819), Revision `d06de46b4622f781cf07f4a013a67d591ca52819`, MIT.

## Gradienten

Referenz ist PyTorch in F32 auf der CPU mit dem veröffentlichten Modellcode von XL-SFT und den Gewichten aus der App-Datei. Verglichen wurden alle 512 Tensoren an drei Ziehungen mit einer LoRA nach 600 Schritten:

| Rechnung | Abweichung gesamt | größte je Tensor |
| --- | --- | --- |
| XL in F32 | 0,001 bis 0,002 % | 0,04 % |
| **XL, Fassung für macOS 26.2** | **0,14 bis 0,16 %** | **3,4 %** |
| **XL, Fassung für macOS 14** | **0,15 bis 0,18 %** | **6,5 %** |

Die Portierung stimmt also, der Rest ist Rundung. Die Grenze von 1 % je Tensor hält XL nicht überall ein: Einzelne `q_proj` und `k_proj` liegen darüber, im Median sind es 0,14 bis 0,19 %. Der größte Wert gehört in beiden Fassungen zu demselben Tensor, `layers.1.cross_attn.k_proj`. Diese Gradienten sind klein, und dieselbe Rundung wiegt dort mehr. Nach nur 40 Schritten lag auch SFT mit höchstens 1,4 % darüber.

**Vorbereitung,** verglichen mit dem veröffentlichten Encoder: Songtext 0,03 %, Klangbeispiel 0,05 %, Beschreibung 4,3 %. Letzteres kommt wie bei SFT vom [Textencoder in Q8](ace-step-mlx.md#entscheidungen).

## Geprüft

- **SFT ist unverändert:** Der alte und der neue Trainer ergeben nach 40 Schritten dieselbe LoRA, Bit für Bit.
- **Lernen:** In 600 Schritten mit zwölf künstlichen Aufnahmen fiel der mittlere Verlust von 0,204 im ersten auf 0,127 im letzten Fünftel. Bei den zurückgehaltenen Aufnahmen war er bei Schritt 200 am kleinsten (0,225 → 0,192) und stieg danach auf 0,210. Zwölf Aufnahmen lernt auch XL schnell auswendig.
- **Anhalten und Fortsetzen:** Nach SIGTERM im Training und nach dem Fortsetzen entsteht dieselbe LoRA wie am Stück, Bit für Bit.
- **In der App-Engine:** Der [Test der ganzen Kette](auftraege.md#ace-step-die-ganze-kette) besteht mit XL-SFT in Q8_0. `ace-server` rechnet alle 256 Matrizenpaare ein und überspringt keines. Nach dem Lauf mit LoRA klingt das Stück ohne LoRA wieder bitgleich.
- **Wirkung:** Mit der LoRA nach 600 Schritten sinkt der Abstand des mittleren Mel-Spektrums zum Trainingsklang bei einem Beispiel nah am Training von 14,9 auf 8,7 dB, bei einer Jazzballade mit Triggerwort von 14,1 auf 11,8 dB. Das ist ein Seed je Beispiel.
- **Hörurteil:** Frank hat beide Beispiele ohne und mit LoRA verglichen, das Ergebnis passt.

## LoRAs mit Q4 bis Q6

**LoRAs laufen auf Macs jetzt auch mit `Q4_K_M`, `Q5_K_M` und `Q6_K`, wirken dort aber schwächer. Für LoRAs sind `Q8_0` und `BF16` die bessere Wahl.** Die App weist im Formular unter der gewählten LoRA darauf hin.

Früher stürzte `ace-server` dabei ab (`unsupported op 'CPY'`, [#598](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/598)): Zum Einrechnen wandelt die Engine die Gewichte in F32 um, und Metal kann das für diese drei Formate nicht. Mit [acestep-adapter-dequantize.patch](../../scripts/desktop/patches/acestep-adapter-dequantize.patch) übernimmt in diesem Fall der Prozessor die Umwandlung.

Gemessen mit SFT, einer LoRA mit Rang 32 und 192 Matrizenpaaren auf einem M5 Pro:

| Fassung | Anteil der LoRA, der im Gewicht ankommt (Mittel, kleinster Wert) | Dauer des Einrechnens |
| --- | --- | --- |
| `Q8_0` | 99,98 % (99,5 %) | 1,7 s |
| `Q6_K` | 97 % (77 %) | 15 s |
| `Q5_K_M` | 84 % (38 %) | 16 s |
| `Q4_K_M` | 50 % (7 %) | 26 s |

- **Warum schwächer:** Nach dem Einrechnen bringt die Engine die Gewichte zurück in ihr grobes Format. Kleine Änderungen fallen dabei auf den alten Wert zurück. Gerechnet wird richtig: In einer Stichprobe stimmen die Gewichte Byte für Byte mit einer unabhängigen Rechnung in NumPy überein, die nur für diesen letzten Schritt die Funktion von ggml benutzt.
- **Warum langsamer:** Fast die ganze Zeit braucht dieser Rückweg auf dem Prozessor. Sie fällt an, wenn das Modell mit einer LoRA geladen wird. Der Mac wurde nebenher benutzt, einzelne Läufe dauerten doppelt so lange.
- **Speicher:** Das Einrechnen allein braucht in der Spitze 0,53 GB mit `Q4_K_M` und 0,76 GB mit `Q8_0`.
- **Unverändert:** `Q8_0` und `BF16` klingen mit und ohne LoRA bitgleich wie vorher, `Q4_K_M` bis `Q6_K` ohne LoRA ebenso.
- **Linux:** Vulkan und CUDA haben laut Quelltext dieselbe Lücke und bekommen denselben Patch. Mit einer echten Grafikkarte ist das nicht geprüft.
- **Windows:** Die Engine bekommt denselben Patch. Gebaut und getestet wird sie auf GitHub ohne Grafikkarte. Mit einer echten Grafikkarte ist das nicht geprüft.

## Nicht geprüft

- **XL mit Q4 bis Q6 und LoRA:** Der Weg in der Engine ist derselbe, gemessen wurde nur SFT.
- **Macs vor dem M5** und Macs mit weniger als 64 GB
- **Echte Aufnahmen:** Trainiert wurde nur mit künstlichen Klängen.
- Gesang
- XL-Base und XL-Turbo. Der Trainer lehnt sie ab.
