# Erster Test mit echter Musik: Hardtekk

Stand: 25. Dezember 2026. Bezug: ACE-Step-Trainer aus [ace-step.md](ace-step.md) (#329), offene Fragen aus dem [Hörtest](hoertest.md).

Hardtekk ist sehr schnell, mit verzerrtem Kick auf jedem Schlag und Bass dazwischen. Die Vermutung war, dass kein Modell das kann. Alle Aussagen hier beruhen auf Messungen. Der Hörtest steht noch aus.

## Ergebnis in Kürze

- **Die Basis trifft das Tempo, aber nicht den Kick.** Ohne LoRA liegen die Songs meist nahe am verlangten Tempo, der Kick ist aber viel unregelmäßiger als in echten Titeln.
- **Die LoRA bewegt Kick und Dichte messbar zum Stil.** Der Kick wird doppelt so regelmäßig und stärker verdichtet. An echte Titel reicht er nicht heran, und das mittlere Klangspektrum rückt kaum näher.
- **Keine Anzeichen für auswendig gelernte Stellen.**
- **1e-4 ist die vorsichtige Lernrate.** Mit 3e-4 beginnt nach etwa 1.000 Schritten Überanpassung, der Stil wird laut Messung aber stärker. Was besser klingt, muss der Hörtest zeigen.
- **Der Songplan des Sprachmodells begrenzt die Wirkung.** Er legt Tempo und Aufbau fest, und die LoRA verändert ihn nicht.

## Datensatz

20 Titel von 8 Künstlern, alle vom Internet Archive und unter CC0, CC BY oder CC BY-SA. 16 Titel mit 47 Ausschnitten zu 30 Sekunden dienten dem Training, 4 Titel mit 12 Ausschnitten blieben komplett außen vor. Von saminitek war gar nichts im Training.

| Titel | Künstler | Lizenz | Quelle | Verwendung | Tempo (BPM) | SHA-256 der Originaldatei |
| --- | --- | --- | --- | --- | --- | --- |
| BumperBass | Exode | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | [exode-track-20022008](https://archive.org/details/exode-track-20022008) | Training, 3 × 30 s | 200 | `ad0d7594bed6a9eaf6e5def0d4fc102b12c59eeaffc8109658ac4a6ae2ed77c2` |
| Fatal Link | Exode | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | [exode-track-20022008](https://archive.org/details/exode-track-20022008) | Training, 3 × 30 s | 185 | `aecea190c02ffa8576d446bc793777ea3a72175a24da104989310e9f0a9a0e4b` |
| Level 2 | Exode | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | [exode-track-20022008](https://archive.org/details/exode-track-20022008) | zurückgehalten, 3 × 30 s | 195 | `373b438c7597822f7447e67206940608487aa6843cf710d23610480e6f0f9a1c` |
| Surface | Exode | [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/) | [exode-track-20022008](https://archive.org/details/exode-track-20022008) | Training, 3 × 30 s | 180 | `f917b6489452bad0da5977f65ad279609748b707565f236b08ab7489567ac37f` |
| 160 Overture | Davepi23 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | [davepi23-fkze01](https://archive.org/details/davepi23-fkze01) | Training, 3 × 30 s | 160 | `85861a60a11fff3ae5c9b4771239aebe2c8f988abaef728135c0cc75e357b666` |
| Debounce | Davepi23 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | [davepi23-fkze01](https://archive.org/details/davepi23-fkze01) | Training, 3 × 30 s | 180 | `d7812c0973da73750d9db98f579f0813a61e75b3562af8ae92563683f73aa794` |
| Juiced Up | Davepi23 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | [davepi23-fkze01](https://archive.org/details/davepi23-fkze01) | zurückgehalten, 3 × 30 s | 180 | `a1e53ee04516d5cd1ac9f6c9697a8c2b5c076b41df6598773a076870a587df72` |
| The Self Hatred Of Men | Davepi23 | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) | [davepi23-fkze01](https://archive.org/details/davepi23-fkze01) | Training, 3 × 30 s | 190 | `5bc4fdadb4d75da81808ac14aad3724d30a4d85b8b3afee44e3cbdbf156458e6` |
| Operation Hardtek (2) | Gergovi | [CC BY-SA 2.0 FR](https://creativecommons.org/licenses/by-sa/2.0/fr/) | [pandacd-11413-operation-hardtek](https://archive.org/details/pandacd-11413-operation-hardtek) | Training, 3 × 30 s | 195 | `a76d4be00d7ac69b93aa8f0fb7044229281c109223e684633071b6b02a7966a5` |
| Operation Hardtek (6) | Gergovi | [CC BY-SA 2.0 FR](https://creativecommons.org/licenses/by-sa/2.0/fr/) | [pandacd-11413-operation-hardtek](https://archive.org/details/pandacd-11413-operation-hardtek) | Training, 3 × 30 s | 195 | `544ae55c30f88853b7df6c11722bbd815b036be897a1e169ae0452cc32c40d57` |
| narco | isolé | [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) | [pandacd-4049-extraits-de-live-hardtek](https://archive.org/details/pandacd-4049-extraits-de-live-hardtek) | Training, 3 × 30 s | 180 | `1b659862be2153b6fed4ea2a66f5d8fcdb6a8b1052c03e59dc541ba546166e2e` |
| mort de rire OK | isolé | [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) | [pandacd-4049-extraits-de-live-hardtek](https://archive.org/details/pandacd-4049-extraits-de-live-hardtek) | Training, 3 × 30 s | 185 | `b0fa1b4e06298851b7494fbd9ad84ca4007257bcbfb4a23fab1884ad3c38fe7b` |
| arka | isolé | [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) | [pandacd-4049-extraits-de-live-hardtek](https://archive.org/details/pandacd-4049-extraits-de-live-hardtek) | zurückgehalten, 3 × 30 s | 181 | `89aa252febd3b1ad548837bfd740fe14fabce203318a756476e6738514cec777` |
| Halloween Special (Hardtekk) | MoeTeKk | [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) | [jamendo-223254](https://archive.org/details/jamendo-223254) | Training, 3 × 30 s | 171, 188, 204 | `7a8daae59e25f33607f07ac4c4c3aa1b7670609eb3965846b2cf54adbc835aac` |
| smuph | Krint | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) | [jamendo-117489](https://archive.org/details/jamendo-117489) | Training, 3 × 30 s | 148 | `3ee1e0550720a6b068589eaefb0e850581ad7469799db4c1f1669e9d160c6e4d` |
| zapelpfilip | Krint | [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/) | [jamendo-117489](https://archive.org/details/jamendo-117489) | Training, 2 × 30 s | 170 | `a5181a96e019662abcce9fb2c7dbdb28a9172bdb82bcda820fe10bbce41fb907` |
| DEMONIAK NIAK NIAK | \*DIABOLIK\* sebio69 | [CC BY-SA 2.0 FR](https://creativecommons.org/licenses/by-sa/2.0/fr/) | [pandacd-4081-tek-a-pouet](https://archive.org/details/pandacd-4081-tek-a-pouet) | Training, 3 × 30 s | 180 | `50791163a1e2e6573c47784d0f2deb802d12b8fc28cca28653668cd5cf5c1040` |
| dark side | \*DIABOLIK\* sebio69 | [CC BY-SA 2.0 FR](https://creativecommons.org/licenses/by-sa/2.0/fr/) | [pandacd-4081-tek-a-pouet](https://archive.org/details/pandacd-4081-tek-a-pouet) | Training, 3 × 30 s | 160 | `e7ab7e4da871babaecdca43e54b76f44b050fd5681e9765cb49611b5b6de4a07` |
| Quimtek Tribe On It 2014 b1 | QuimTek (remi hettema) | [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) | [Quimtekquimtektribeonit2014b1](https://archive.org/details/Quimtekquimtektribeonit2014b1) | Training, 3 × 30 s | 195 | `3047ebf74313cfee06c1ab3141a9912ec90747840eb7d863de6de8702f727703` |
| tekno 180bpm flac | saminitek | [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/) | [jamendo-237324](https://archive.org/details/jamendo-237324) | zurückgehalten, 3 × 30 s | 180 | `cc5939d923d5646b9f8f981db3bdcc30ba950ed3b0cfb3ec58b5666cf2cb0ce7` |

Echter Hardtekk mit freier Lizenz ist selten. Ausdrücklich als Tekk oder Hardtekk gekennzeichnet sind nur MoeTeKk und Krint. Der Rest ist die eng verwandte Szene aus Hardtek, Tekno und Tribe. Ausgeschlossen wurden Titel mit NC- oder ND-Lizenz, ohne Lizenzangabe oder mit bloßer „Public Domain Mark“, außerdem DJ-Mixe und Titel mit naheliegenden fremden Samples. Ob ein Autor selbst Samples verwendet hat, lässt sich nicht prüfen.

**Tempo und Tonart** sind gemessen und nicht gehört. Das Tempo folgt aus der Wiederholung des Kicks über 1, 2, 4 und 8 Schläge. Es war bei fast allen Titeln über die ganze Länge gleich. Die freie Suche landete oft beim halben Wert, etwa 90 statt 180, deshalb wurde auf 138 bis 212 BPM eingegrenzt. Ein Titel mit unklarem Tempo flog raus. Die Tonart steht nur dort in der Anfrage, wo sie eindeutig war.

**Die Beschreibungen** nennen „hardtekk“, die Szene laut Seite, Geschwindigkeit, Kick, Bass, Synthesizer und Höhen, jeweils aus Messwerten abgeleitet. Gesang wurde mit HTDemucs aus der App geschätzt. Nur in 3 von 59 Ausschnitten war er deutlich genug, um ihn zu nennen. **Gehackte Rufe kann diese LoRA daher kaum gelernt haben.**

## Training

ACE-Step 1.5 SFT, Rang 32, Alpha 64, 2.000 Schritte, Batchgröße 1, Seed 42, kein Triggerwort. Je Lauf 20 bis 23 Minuten auf einem M5 Pro mit 64 GB, aufgeteilt in zwei Abschnitte mit Stopp und Fortsetzen. Höchster Speicherbedarf beim Training: 7,7 GB.

Verlust mit festem Rauschen und festen Zeitpunkten, 6 Ziehungen je Ausschnitt, gegenüber der Basis:

| Schritte | 1e-4, zurückgehalten | 1e-4, trainiert | 3e-4, zurückgehalten | 3e-4, trainiert |
| --- | --- | --- | --- | --- |
| 250 | −14,2 % | −13,9 % | −14,9 % | −16,2 % |
| 500 | −15,2 % | −16,3 % | −15,1 % | −19,4 % |
| 750 | −15,8 % | −18,2 % | **−15,6 %** | −22,6 % |
| 1.000 | −15,9 % | −19,3 % | −15,6 % | −25,1 % |
| 1.250 | −16,2 % | −20,5 % | −15,4 % | −27,0 % |
| 1.500 | −16,2 % | −21,0 % | −15,2 % | −28,4 % |
| 1.750 | **−16,3 %** | −21,4 % | −15,2 % | −29,1 % |
| 2.000 | −16,3 % | −21,4 % | −15,1 % | −29,2 % |

Der meiste Gewinn kommt in den ersten 250 Schritten, ab etwa 1.250 ändert sich mit 1e-4 kaum noch etwas. Beim Künstler, der gar nicht im Training war, sinkt der Verlust genauso stark (−17,1 %). Die fertige LoRA ist der Stand nach 1.750 Schritten mit 1e-4.

## Vergleich

Gerendert über die ausgelieferte Engine der App mit SFT Q8_0, 50 Schritten und Guidance 1,0, je 30 Sekunden. Drei Hardtekk-Prompts mit 170 bis 180 BPM und je vier Seeds ergeben 12 Songs je Spalte. Alle Werte sind Mittelwerte.

| | ohne LoRA | Stärke 0,6 | Stärke 1,0 | 3e-4, 2.000 Schritte, Stärke 1,0 | echte Titel, zurückgehalten |
| --- | --- | --- | --- | --- | --- |
| Regelmäßigkeit des Kicks (0 bis 1) | 0,15 | 0,25 | 0,31 | 0,40 | 0,63 |
| Sekunden mit deutlichem Kick | 84 % | 87 % | 91 % | 92 % | 94 % |
| Spitze zu Durchschnitt, kleiner ist verdichteter | 6,2 | 5,8 | 4,6 | 4,3 | 3,0 |
| Abstand zum Spektrum der zurückgehaltenen Titel in dB | 5,0 | 4,9 | 4,9 | 4,7 | – |

- **Kick:** Bei Stärke 1,0 war er in 11 von 12 Paaren regelmäßiger als ohne LoRA, bei 0,6 in allen 12.
- **Tempo:** Ohne LoRA wiederholte sich der Kick in 2 von 12 Songs am deutlichsten bei 129 statt 170 bis 175 BPM. Mit LoRA kam das nicht vor.
- **Stärke:** Von 0,6 auf 1,0 nimmt die Wirkung zu.
- **Neutraler Prompt:** Eine ruhige Ballade bleibt laut Messung eine Ballade. Kick und Pegel ändern sich kaum, ein Song je Stärke. Mit Songplan wird sie bei Stärke 1,0 etwas basslastiger. Der künstliche Chiptune-Klang aus dem ersten Test schlug dagegen immer durch.

**Mit Songplan** (App-Vorgabe, Sprachmodell 4B Q8_0, ein Seed je Prompt) ist die Wirkung kleiner: Die Regelmäßigkeit steigt im Mittel nur von 0,24 auf 0,27. Der dunkle Prompt blieb bei 140 statt 170 BPM, mit und ohne LoRA. Drei Songs reichen für keine feste Aussage.

## Auswendig gelernt?

Jeder erzeugte Song wurde in Fenstern von 6 Sekunden mit allen Trainingsausschnitten verglichen, einmal nach Rhythmus und Klang, einmal nach Harmonien. 1,0 bedeutet identisch.

| Vergleich | Rhythmus und Klang | Harmonien |
| --- | --- | --- |
| andere Stelle desselben echten Titels, Beispiel | 0,79 | 0,65 |
| echte Titel untereinander, höchster Wert | 0,60 | 0,42 |
| LoRA mit 1e-4, höchster Wert aus 12 Songs | 0,55 | 0,43 |
| LoRA mit 3e-4, höchster Wert aus 24 Songs | 0,62 | 0,41 |

Die höchsten Werte liegen auf Höhe der echten Titel oder knapp darüber. Der Wert 0,62 betrifft „zapelpfilip“ von Krint und beruht nur auf dem gleichen Schlag bei 170 BPM: Die Harmonien stimmen dort nur zu 0,18 überein, und über 20 Sekunden sinken beide Werte auf 0,51 und 0,11. Das Maß findet wiederkehrende Passagen, aber keine einzelnen übernommenen Sounds.

## Was das für Vorgaben heißt

| Einstellung | Vorschlag | Beleg |
| --- | --- | --- |
| Rang / Alpha | 32 / 64 | funktioniert, andere Werte nicht verglichen |
| Lernrate | 1e-4 | kein Rückfall auf fremden Titeln bis 2.000 Schritte |
| Schritte | 1.500 bei etwa 50 Ausschnitten | ab 1.250 kaum noch Gewinn |
| Zwischenstände | alle 250 Schritte behalten | der beste Stand ist nicht immer der letzte |
| Stärke | 1,0 vorgeben, bis 0,6 als milde Stufe | Wirkung wächst mit der Stärke |
| Datensatz | ab etwa 15 Titeln, je 2 bis 4 Ausschnitte, jeder fünfte Titel zurückgehalten | nur diese Größe geprüft |

- **Der Trainingsverlust taugt nicht als Anzeige für Qualität.** Er fällt mit 3e-4 weiter, während die fremden Titel schlechter werden. Die App sollte Titel zurückhalten und deren Verlust zeigen.
- **Auch dieser Verlust ist nicht alles.** Der überangepasste Stand trifft den Kick laut Messung besser. Ein Hörvergleich mehrerer Stände hilft mehr als eine einzelne Zahl.
- **Halbe Tempi abfangen.** Automatisch erkannte Tempi sollten bei schneller Musik bestätigt werden.
- **Songplan prüfen.** Bei Stilen mit festem Tempo lohnt sich ein Vergleich ohne Songplan.

## Grenzen

- Ob das nach Hardtekk klingt, ist nicht gehört, sondern nur gemessen.
- Ein Datensatz, ein Modell und ein Trainings-Seed. Der Vergleich der Lernraten beruht auf je einem Lauf.
- Drei der vier zurückgehaltenen Titel stammen von Künstlern, die auch im Training vorkommen.
- Beschreibungen und Gesangserkennung sind automatisch entstanden und können im Einzelfall falsch sein.
- CC BY und CC BY-SA verlangen Namensnennung. Ob die LoRA selbst als Bearbeitung gilt und damit unter CC BY-SA fällt, ist rechtlich offen. Vor einer Veröffentlichung wäre das zu klären.
