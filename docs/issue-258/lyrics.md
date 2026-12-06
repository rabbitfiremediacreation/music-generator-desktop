# Lyrics im Music Generator Studio

Die Tabelle bezieht sich auf die gepinnten Desktop-Runner. Die Auswahl **Lyrics-Modus** erscheint, wenn das Modell mehrere Modi unterstützt. **Eigener Text** behält den Entwurf beim Wechsel zu **Instrumental** oder **Automatisch**. Die Schaltflächen unter dem Textfeld fügen Abschnittsmarken des gewählten Modells ein.

| Modellfamilie | Eigener Text | Automatisch | Instrumental | Format und Quellen |
| --- | --- | --- | --- | --- |
| ACE-Step 1.5, alle DiT-Familien und Präzisionen | Ja | Ja, im Songmodus | Ja, auch im Remix | UTF-8 mit Abschnittsmarken wie `[Verse]`, `[Pre-Chorus]`, `[Chorus]` und `[Bridge]`. Nummerierte Strophen wie `[Verse 2]` und Hinweise wie `[Guitar Solo]` stehen ebenfalls im offiziellen Tutorial. [ACE-Runner](https://github.com/ServeurpersoCom/acestep.cpp/blob/b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253/docs/ARCHITECTURE.md#text-conditioning-ace-lm--ace-synth), [Abschnittsmarken](https://github.com/ace-step/ACE-Step-1.5/blob/ca1e85fe9430179831e6bc6be790c332190a3866/docs/en/Tutorial.md) |
| YuE2 3B, alle vier Präzisionen | Pflicht bei Gesang | — | Ja, mit Partiturplanung | Strukturierter Text mit `[Intro]`, `[Verse]`, `[Pre-Chorus]`, `[Chorus]`, `[Interlude]`, `[Bridge]`, `[Outro]`. Englisch und Chinesisch stehen auf der Modellkarte. [Runner](https://github.com/ServeurpersoCom/yue2.cpp/blob/e646d5228911ae1b81ac2a261115a255848ce85f/docs/ARCHITECTURE.md), [Modellkarte](https://huggingface.co/m-a-p/YuE2-3B/blob/1a96eca688d6ae5d7f0feb88573fec89920fcd19/README.md) |
| HeartMuLa 3B und Happy New Year | Pflicht bei Gesang | — | Experimentell | Textzeilen unter `[Intro]`, `[Verse]`, **`[Prechorus]`**, `[Chorus]`, `[Bridge]`, `[Outro]`. Stil separat als kommagetrennte Tags. [HeartMuLa-Beispiele](https://github.com/HeartMuLa/heartlib), [Instrumentaltest](#heartmula-instrumentaltest) |
| MuLaCover Q8_0 und F16 | Pflicht bei Gesang | — | Experimentell | `[Intro]`, `[Verse]`, `[Chorus]`, `[Interlude]`, `[Bridge]`, `[Outro]`. Beide Modi benötigen Referenz-Audio mit einer erkennbaren Gesangsmelodie und eine Stilbeschreibung. [MuLaCover](https://github.com/HeartMuLa/MuLaCover), [Instrumentaltest](#mulacover-instrumentaltest) |
| MiniMax-Music3 | Pflicht bei Gesang | — | Experimentell | Abschnittsmarken auf eigene Zeilen setzen. Die strukturierte Beschreibung trägt musikalische Anweisungen getrennt vom Liedtext. [Audio.cpp-Port](https://github.com/0xShug0/audio.cpp/blob/main/docs/community_models/minimax_music3.md), [MiniMax-Referenz](https://huggingface.co/spaces/MiniMaxAI/MiniMax-Music3/blob/7b66a0bee1103243bf4d9406edd735619d55568c/app.py), [Instrumentaltest](#minimax-instrumentaltest) |
| DiffRhythm 2 | Pflicht im Studio | — | Runner-Experiment | Englisch oder Mandarin. Abschnittsmarken auf eigene Zeilen setzen. Beispiele sind `[verse]`, `[chorus]`, `[hook]`, `[break]`, `[solo]` und `[inst]`. Der Runner ergänzt bei Bedarf `[start]` und überspringt unbekannte Marken. [Gepinnter Parser](https://github.com/ASLP-lab/DiffRhythm2/blob/7804f821b797b4f276090e1a9dcd37e97d9915d5/inference.py), [Runner-Experiment](diffrhythm2.md#instrumental-runner-experiment) |
| Stable Audio 3 Small Music, Medium und Small SFX | — | — | Music-Profile verwenden instrumentale Konditionierung | Music und Medium erhalten im Desktop einen Instrumental-Präfix. Small SFX erhält eine Soundbeschreibung. [Stable-Audio-Prompt-Leitfaden](https://github.com/Stability-AI/stable-audio-3/blob/790793b89ddceea612be9ce42ff6830d18f6fa57/docs/guides/prompting.md) |
| AudioCraft MusicGen Small und MAGNeT Small | — | — | Audio aus einer Beschreibung | Die Desktop-Runner nehmen eine Beschreibung entgegen. Der integrierte T5-Encoder kodiert den Prompt. [AudioCraft-Runner](../../scripts/desktop/audiocraft-runtime/audiocraft_synth.py) |
| Mimetic A0 | — | — | Kurze Musikclips | Die Beschreibung wird um BPM und Taktanzahl ergänzt. [Mimetic-Runner](../../scripts/desktop/mimetic-runtime/generate_clip.py) |
| Magenta RealTime 2 Small | — | — | Aufnahme aus einem Stil-Prompt | MusicCoCa kodiert den Stil. Das Training ist überwiegend instrumental, wortlose Stimmen können vorkommen. [Gepinnte Modellkarte](https://huggingface.co/google/magenta-realtime-2/blob/010aa0dcb0dfd27b24f0ad07b4dad63e8f9521cc/README.md) |
| Text2midi | — | — | MIDI-Komposition | Die Beschreibung geht an den FLAN-T5-Encoder, der Decoder liefert Musikereignisse. [Text2midi-Runner](../../src-tauri/resources/text2midi/text2midi.py) |

## ACE-Step und das Sprachmodell

1. **Automatisch schreiben lassen** verwendet Beschreibung, Stil und gewählte Lyrics-Sprache. Das aktuelle ACE-Step-Sprachmodell steht im Lyrics-Bereich. Im Modellbrowser lässt sich im Expertenmodus **Sprachmodell** für das gewählte DiT ändern. Der Katalog enthält 5-Hz-Modelle mit **0.6B, 1.7B und 4B** und passenden Präzisionen.
2. Der Song-Runner sendet bei automatischen Lyrics ein `/lm`-Request ohne `lyrics`. Er begrenzt dabei die LM-Temperatur auf 0,85. Der erzeugte Text steht in `result_meta.lyrics`.
3. **Eigener Text** geht als Text an `/lm` und `/synth`. Die Überarbeitung der Beschreibung in den erweiterten Einstellungen wirkt auf die Caption. **Instrumental** wird beim Einreihen als `[Instrumental]` gespeichert und so an den Runner weitergegeben.
4. **Remix** verwendet den Synthese-Endpunkt mit Referenzaudio. Wenn ein Bibliothekssong mit automatisch geschriebenen Lyrics als Vorlage dient, öffnet der Remix diese Lyrics als editierbaren Text. Stimmen im Referenzmaterial können bei hoher Referenzstärke im Remix erhalten bleiben.

[ACE-Step-Runnerpfad](../../src-tauri/src/engine/generation.rs), [Auswahl des Sprachmodells](../../frontend/react/models/ModelSelectFields.tsx)

## Modellabhängige Grenzen

- **YuE2** verwendet für Instrumental die Modi `full` oder `melody`. Studio übergibt leeren Text, ergänzt den Instrumental-Hinweis im Stil und verschiebt die Gesangsmelodie im ABC-Score zur Instrumentalstimme. Die Partiturplanung erzeugt Musiknotation. Die Desktop-Gesangspipeline erwartet eigenen Text. [YuE2-Score](../../src-tauri/src/engine/yue2/score.rs)
- **DiffRhythm 2** erwartet bei Gesang mindestens eine phonetisch lesbare Textzeile. Das Runner-Experiment verwendet `[inst]` zusammen mit weiteren Abschnittsmarken und übergibt keine Phoneme. [Desktop-Phonemisierung](../../scripts/desktop/diffrhythm2-runtime/runner.py)
- **Textgrenzen** für die nativen Desktop-Profile umfassen 8 KiB UTF-8 insgesamt für Beschreibung und Lyrics sowie die Ablehnung von NUL-Zeichen. Der ACE-Step-Leitfaden nennt 4096 Zeichen Lyrics als Richtwert. [Desktop-Validierung](../../src-tauri/src/generation_limits.rs), [ACE-Step-Tutorial](https://github.com/ace-step/ACE-Step-1.5/blob/ca1e85fe9430179831e6bc6be790c332190a3866/docs/en/Tutorial.md)
- Für **MiniMax-Music3** gilt hier der lokale audio.cpp-Pin. Instrumental- und Lyrics-Optimizer-Optionen der MiniMax-Cloud gehören zur Cloud-API. Die Datei `language_model_gguf` im lokalen Paket erzeugt Musikcodes. [Lokaler MiniMax-Adapter](../../src-tauri/src/engine/minimax_music3.rs)

## HeartMuLa-Instrumentaltest

**Instrumental (experimentell)** sendet `[Intro]`, `[Verse]`, `[Chorus]` und `[Outro]` auf eigenen Zeilen und ergänzt den Stil-Tag `instrumental`. Beim Wechsel zurück zu **Eigener Text** bleibt der Entwurf erhalten. [Vergleichbarer experimenteller Modus](https://github.com/weellio/waivepulse/blob/master/README.md)

Der gepinnte audio.cpp-Runner v0.9.5 hat fünf experimentelle Takes mit **HeartMuLa 3B HNY Q8_0** auf Metal erzeugt. Alle Takes hatten ein Budget von 16 Sekunden. HTDemucs schätzt die Energie der Stimmspur im Verhältnis zum Gesamtmix. Instrumente können in die geschätzte Stimmspur gelangen.

| Stil und Modus | Seed | Dauer | Geschätzte Stimmspur gegenüber dem Mix |
| --- | ---: | ---: | ---: |
| Jazz, Kontrolle mit Lyrics | 42 | 16,08 s | −1,2 dB |
| Jazz, experimentell | 42 | 16,08 s | −0,7 dB |
| Jazz, experimentell | 43 | 16,08 s | −3,1 dB |
| Jazz, experimentell | 44 | 16,08 s | −2,8 dB |
| Orchester, experimentell | 42 | 16,08 s | −2,6 dB |
| Orchester, experimentell | 43 | 9,84 s | rund 0 dB |

Die Stimmspur blieb bei beiden Stilen in der Größenordnung der Kontrolle. Das Experiment liefert damit keinen belastbaren Weg zu gesangsfreien Takes.

### Verständliche Wörter

Wortlose Stimmen zählen für diesen Test als akzeptabel. Whisper Base (Revision `e37978b`) hat sowohl den Originalmix als auch die von HTDemucs geschätzte Stimmspur jedes Takes lokal transkribiert. Pro Datei gab es je einen Durchlauf mit automatischer Spracherkennung und mit vorgegebenem Englisch. [Whisper Base](https://huggingface.co/openai/whisper-base/commit/e37978b90ca9030d5170a5c07aadb050351a65bb)

In der Kontrolle stimmen alle vier Durchläufe mit den ersten drei vorgegebenen Liedzeilen überein. Bei vier experimentellen Takes überwogen wiederholte Silben wie „da-da“ oder „ha-ha“. Bei **Jazz, Seed 44** tauchte „see you“ sowohl im Mix als auch in der geschätzten Stimmspur auf. Das ist ein Kandidat für verständliche Wörter. Die Transkription ist bei Gesang und wiederholten Silben fehleranfällig. [Grenzen laut Whisper-Modellkarte](https://github.com/openai/whisper/blob/main/model-card.md#performance-and-limitations)

## MiniMax-Instrumentaltest

**Instrumental (experimentell)** sendet `[Intro]`, `[Instrumental]`, `[Solo]` und `[Outro]` als Abschnittsgerüst und bittet im Prompt um höchstens wortlose Stimmen. Beim Wechsel zu **Eigener Text** steht der bisherige Entwurf wieder zur Verfügung. Die native Freigabe des Modells läuft über #129. [Abschnittsmarken](https://huggingface.co/MiniMaxAI/MiniMax-Music3/blob/46b1715d836d329819701fa92d78998bdfe1fb7f/README.md), [Lokale QA](../qa/issue-129/README.md)

Der gepinnte audio.cpp-Runner v0.9.4 erzeugte mit gesperrtem Netzwerk auf Metal zwei Jazz-Takes von je 13,98 Sekunden. Beide wurden aus der Bibliothek als Stereo-WAV (44,1 kHz, 16 Bit) exportiert. Whisper Base analysierte den Mix und die von HTDemucs geschätzte Stimmspur jeweils mit automatischer Spracherkennung und vorgegebenem Englisch. Der HeartMuLa-Kontrolltake mit bekannten Lyrics diente zur Prüfung der Worterkennung. [Gepinnte Runtime](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.4)

- **Seed 41**. Die geschätzte Stimmspur lag im Mittel 46,5 dB unter dem Mix. Whisper gab „Thank you for watching“ aus. Die Phrase ist als Whisper-Fehler bei Audio ohne Sprache dokumentiert. Zusammen mit dem schwachen Stimmsignal ist das kein belastbarer Hinweis auf Liedtext. [Barański et al., Tabelle III](https://arxiv.org/html/2501.11378v1)
- **Seed 42**. Die geschätzte Stimmspur lag im Mittel 29,6 dB unter dem Mix. Whisper gab im Mix „Ah“ und in der Stimmspur „Ha“ aus.

In diesen zwei kurzen Takes ergab der automatisierte Test keinen belastbaren Hinweis auf verständlichen Liedtext. Die Analyse verwendet geschätzte Stimmspuren und deckt einen Prompt ab.

## MuLaCover-Instrumentaltest

MuLaCover Q8_0 erzeugte mit audio.cpp v0.9.5 auf Metal bei gesperrtem Netzwerk zwei Takes mit `[Intro]`, `[Interlude]` und `[Outro]` ohne Liedzeilen. Beide Vergleichspaare verwendeten dieselbe gesungene HeartMuLa-Referenz. Innerhalb eines Paars blieben Stil, Seed und Generierungsbudget gleich. Die Gesangskontrolle erhielt drei neue englische Textzeilen. Der Runner extrahiert aus der Referenz musikalische Noten und Akkorde und nimmt die Lyrics separat entgegen. [Gepinnter Session-Code](https://github.com/0xShug0/audio.cpp/blob/61c7838baf1f7f34769b5b7bd369c0d78edf9535/src/models/mulacover/session.cpp)

- **Seed 42, 14 Sekunden**. Die von HTDemucs geschätzte Stimmspur des Abschnitts-Takes lag im Mittel 58,0 dB unter dem Mix. In der Gesangskontrolle lag sie 0,1 dB unter dem Mix. Whisper Base lieferte für beide Takes nur Varianten von „Thank you for watching“. Die Phrase ist als Fehltranskription bei Audio ohne Sprache dokumentiert. [Barański et al., Tabelle III](https://arxiv.org/html/2501.11378v1)
- **Seed 43, 24 Sekunden**. Die geschätzte Stimmspur des Abschnitts-Takes lag 61,1 dB unter dem Mix. Whisper Base gab dafür „Thank you very much“ aus. In der 3,7 dB unter dem Mix liegenden Stimmspur der Gesangskontrolle sowie im Mix erkannte es alle drei mitgegebenen Zeilen mit einer kleinen Abweichung.

Die Ergebnisse sprechen für Instrumental-Ausgabe mit diesem Abschnittsgerüst. Die Stichprobe umfasst eine Referenz und einen Stil. Studio sendet im Modus **Instrumental (experimentell)** genau diese drei Marken. Beim Wechsel zu **Eigener Text** steht der bisherige Entwurf wieder zur Verfügung.
