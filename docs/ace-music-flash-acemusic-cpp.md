# Labs: ACE Music v1 Flash mit acemusic.cpp

**HIGHLY EXPERIMENTAL.** Wir haben diese Engine noch nicht auf echten Windows- oder Linux-Grafikkarten geprüft. Sie kann abstürzen, mittendrin abbrechen oder statt Musik nur Rauschen erzeugen.

Die App startet dafür [`acemusic.cpp`](https://github.com/ServeurpersoCom/acemusic.cpp) von Serveurperso, eine eigenständige Umsetzung in C++ auf Basis von ggml. Sie rechnet mit Vulkan, ohne CUDA, Python oder Hintergrunddienst. [ACE Music](https://acemusic.ai) hat sie weder entwickelt noch geprüft. Der [Labs-Versuch mit der Engine von OpenNativeEngines](ace-music-flash-vulkan.md) besteht unverändert daneben.

## Herkunft und Lizenz der Gewichte

| | |
| --- | --- |
| Herkunft | **Angepasste Gewichte**: von Dritten umgewandelt, nicht vom Hersteller veröffentlicht oder geprüft |
| Umgewandelt von | [Serveurperso](https://huggingface.co/Serveurperso/ACE-Music-V1-Flash-GGUF/tree/ecafd84bdfeb3335ef97736c56b1cd21bada8000) |
| Format | GGUF, `BF16`, `Q8_0`, `Q6_K` oder `Q5_K_M` |
| Original | ACE Music v1 Flash von [ACE Music](https://acemusic.ai) |
| Lizenz | ACE Music v1 Flash Community License |
| Außerdem enthalten | Spracherkennung py3langid (BSD) in den DiT-Dateien |

**Offizielle Gewichte** sind dagegen Dateien, die der Hersteller selbst veröffentlicht hat. Die übrigen Flash-Varianten der App verwenden sie.

Diese Dateien sind nicht auf nichtkommerzielle Nutzung beschränkt. Es gelten die Auflagen der Community License. CC BY-NC 4.0 gilt im selben Repository nur für MERT und SheetSage2. Beide lädt die App nicht, ebenso wenig Encoder und Tokenizer.

Weder das Projekt noch seine Pakete enthalten Gewichte. Die App lädt sie nach der Zustimmung direkt von Hugging Face, mit fester Revision, Größe und Prüfsumme. `models/acemusic-cpp-models.json` nennt alle Dateien. Ein unterbrochener Download geht weiter, wo er aufgehört hat.

## Wo es die Funktion gibt

| Build | Windows x64 | Linux x64 | macOS (Apple Silicon) |
| --- | --- | --- | --- |
| Develop | ja, Engine im Paket | ja, Engine im Paket | nein |
| Daily, Stable | nein | nein | nein |
| Lokaler Entwicklungsbuild | ja, Engine selbst bauen | ja, Engine selbst bauen | ja, Engine selbst bauen |

Rust prüft Build und Schalter beim Einreihen und noch einmal beim Start jedes Songs. MCP und Handy sehen das Modell nicht und können den Schalter nicht setzen.

## Benutzen

1. **Einstellungen → Labs → ACE Music v1 Flash mit acemusic.cpp** einschalten und speichern.
2. Dort das Labs-Fenster öffnen.
3. Die Lizenz lesen und selbst zustimmen. Eine frühere Zustimmung zu ACE Music v1 Flash gilt weiter.
4. Die Modelldateien laden. Vorher sucht die Engine eine Grafikkarte mit Vulkan. Findet sie keine, lädt die App nichts.
5. Beschreibung eingeben und **Song erzeugen** wählen. Der Song läuft durch die normale Warteschlange und liegt danach in der Mediathek.

| Angabe | Umfang |
| --- | --- |
| Beschreibung und Songtext | zusammen höchstens 4.000 Zeichen und zugleich höchstens 8 KiB, der Songtext ist optional |
| Länge | 5 bis 600 ganze Sekunden |
| Tempo, Tonart, Takt, Sprache | vorgeben oder dem Modell überlassen |
| Seed | frei oder zufällig |
| Gewichte | `BF16`, `Q8_0`, `Q6_K` oder `Q5_K_M`, voreingestellt ist `Q8_0` |
| `Low VRAM` | hält immer nur ein Modell auf der Grafikkarte, voreingestellt ist aus |

Die 4.000 Zeichen setzt die Engine, die 8 KiB gelten in der App für alle nativen Engines. Umlaute belegen zwei Byte, chinesische, japanische und koreanische Zeichen meist drei. Davon passen also rund 2.700. Außerdem gilt die [gemeinsame Grenze aller Flash-Varianten](ace-music-flash.md#textlänge), die auch Leerzeichen und Leerzeilen am Rand mitzählt. Die App meldet in jedem Fall die Grenze dieser Engine. Übernimmst du die Einstellungen eines Labs-Songs in das normale Formular, zeigt es dieselbe Grenze an.

Die letzten beiden Angaben stehen im eingeklappten Bereich **Gewichte und Grafikspeicher**.

Vorschau, Pause, Partitur, Cover, LoRA, Retake, Varianten und Verlängern gibt es nicht. Aufträge mit solchen Optionen lehnt die App ab.

Die App zeigt den Fortschritt aus den Meldungen der Engine. **Abbrechen** beendet ihren Prozess und löscht seine Dateien. Nach dem Zeitlimit aus den Einstellungen, mindestens aber nach vier Stunden, beendet die App die Engine ebenfalls. In den Aufnahmedetails stehen Engine, Commit, Quantisierung und Low VRAM.

## Gewichte wählen

Zur Wahl stehen alle Fassungen, die Serveurperso für Sprachmodell und DiT veröffentlicht hat, unter ihren Originalnamen. Die App empfiehlt keine davon.

| Name | Sprachmodell | DiT | Vollständiger Download |
| --- | --- | --- | --- |
| `BF16` | 3,92 GB | 5,89 GB | 10,53 GB |
| `Q8_0` | 2,09 GB | 3,20 GB | 6,01 GB |
| `Q6_K` | 1,62 GB | 2,50 GB | 4,84 GB |
| `Q5_K_M` | 1,45 GB | 2,21 GB | 4,39 GB |

Sprachmodell und DiT haben immer dieselbe Quantisierung. `BF16` behält das Zahlenformat der offiziellen Gewichte, die anderen runden sie auf etwa 8, 6 und 5 Bit je Wert. Der Decoder ist immer `F32`. Ihn und die Lizenzen lädt die App nur einmal.

Fehlen die gewählten Gewichte oder scheitern sie, meldet die App das. Sie wechselt nie zu anderen. Wie sich die Fassungen anhören und wie viel Grafikspeicher sie auf Windows- und Linux-Karten brauchen, ist **ungeprüft**.

Im Modellmanager erscheinen diese Gewichte nicht. Zum Entfernen einer Fassung ihre beiden Dateien `ACE-Music-V1-Flash-lm-…` und `ACE-Music-V1-Flash-dit-…` im Modellordner unter `ace-music-flash-gguf` löschen. Der Decoder muss bleiben, solange eine andere Fassung installiert ist. Sollen alle weg, den ganzen Ordner löschen.

## Voraussetzungen

- eine Grafikkarte mit aktuellem Vulkan-Treiber. Wie viel Grafikspeicher nötig ist, ist **unbekannt**.
- 16 GB Arbeitsspeicher. Das ist eine Schätzung, keine Messung.
- freier Speicherplatz für die gewählten Gewichte

## Rechnen in FP32

Die App setzt bei jedem Start fünf Umgebungsvariablen für die Engine: `GGML_VK_DISABLE_F16`, `GGML_VK_DISABLE_COOPMAT`, `GGML_VK_DISABLE_COOPMAT2`, `GGML_VK_DISABLE_COOPMAT2_DECODE_VECTOR` und `GGML_VK_DISABLE_INTEGER_DOT_PRODUCT`. Damit bildet ggml seine Summen in voller Genauigkeit. Das gilt für jede Quantisierung und lässt sich nicht abschalten.

Der Grund ist eine Messung auf einem M5 Pro mit MoltenVK: `Q8_0` wich im Songtext-Encoder mit der Voreinstellung um 55,9 % ab, mit FP32 um 0,62 %. Über Windows- und Linux-Karten sagt das nichts. Langsamer kann es dort trotzdem sein.

Die App verlangt ausdrücklich die Karte `Vulkan0`. Gibt es sie nicht, bricht die Engine ab, statt still auf dem Prozessor zu rechnen. Einzelne Rechenschritte, die ein Treiber nicht beherrscht, kann ggml trotzdem auf den Prozessor legen. Bei mehreren Karten lässt sich noch keine auswählen.

## Ein Prozess je Song

acemusic.cpp bringt zwei Programme mit. Die App verwendet `am-synth`, das genau einen Song erzeugt und sich dann beendet:

- Es meldet jeden Schritt, daraus entsteht der Fortschritt.
- Das Ende des Prozesses ist ein verlässlicher Abbruch.
- Es öffnet keinen Port und liefert keine Weboberfläche aus.

`am-server` hört ohne Angabe auf allen Netzwerkadressen, liefert immer seine Weboberfläche mit und schreibt die ganze Anfrage samt Songtext in sein Log. Dafür behielte er das Modell zwischen zwei Songs im Speicher und könnte während der Erzeugung vorspielen. Beides fehlt hier.

## Änderung am Quelltext

`scripts/desktop/patches/acemusic-language.patch` ergänzt das Feld `language` in der Anfrage. Die Engine kann Tempo, Tonart, Takt und Länge vorgeben, die Sprache des Gesangs aber nicht, obwohl ihr Plan sie enthält. Der Patch reicht sie auf demselben Weg weiter wie die übrigen Werte. Er liegt der Engine als `PATCH.diff` bei.

## Testbericht

Nach jedem Song und nach jeder Prüfung der Grafikkarte zeigt das Labs-Fenster einen Bericht zum Kopieren, auch nach einem Fehler. Er enthält Ergebnis oder Fehlercode, Grafikkarten, Zeiten, Quantisierung, Low VRAM, Betriebssystem, Engine-Commit und App-Build. Beschreibungen, Songtexte, Pfade und Tokens gehören nicht dazu. Die App sendet ihn nicht.

Unter macOS und Linux steht nach einem Absturz der Engine der Exitcode 1 im Bericht, genau wie nach einem Fehler, den sie selbst meldet. Bei einem Song lässt der Bericht deshalb offen, was von beidem es war. Die Prüfung der Grafikkarte erkennt einen Absturz trotzdem.

## Selbst bauen

Gebraucht werden die üblichen [Werkzeuge für die Entwicklung](desktop.md#build), CMake und unter Windows Visual Studio 2022, sonst Ninja. Dazu kommt das Vulkan SDK. Auf dem Mac genügt einmalig:

```sh
brew install cmake ninja molten-vk vulkan-loader vulkan-headers spirv-headers shaderc
```

Dann im Projektordner:

```sh
npm ci
node scripts/desktop/prepare-acemusic-cpp.mjs
MUSIC_GENERATOR_DEV_DATA_DIR="$HOME/music-generator-labs" npm run dev
```

Der zweite Befehl legt die Engine nach `src-tauri/resources/labs/acemusic-cpp/`. Der dritte startet die App mit einer eigenen, leeren Bibliothek. Im Einrichtungsassistenten **Ohne Engines fortfahren** wählen.

Auf dem Mac verwendet das Programm MoltenVK und den Vulkan-Loader aus Homebrew. Es läuft deshalb nur auf dem eigenen Mac.

## Paket und Prüfungen

`models/acemusic-cpp-runtime.json` nennt den Commit der Engine. `prepare-acemusic-cpp.mjs` baut genau diesen Commit mit seinem ggml-Fork. Danach prüft es Inventar, Prüfsummen und Lizenztexte und startet das Programm ohne Gewichte. `verify-bundle.mjs` wiederholt das am fertigen Paket und stellt sicher, dass die Engine in allen anderen Paketen fehlt. Pull Requests bauen und starten sie unter Windows und Linux, sobald sich ihr Rezept ändert, packen sie aber nie ein.

| Teil | Aufgabe |
| --- | --- |
| `src-tauri/src/labs.rs` | Freigabe nach Build, System und Schalter, für beide Labs-Engines |
| `src-tauri/src/labs/acemusic_cpp/` | Anfrage, Prozess, Fortschritt und Testbericht |
| `frontend/labs/` | Schalter, Labs-Fenster und Texte |
| `src-tauri/tests/labs_acemusic_cpp.rs` | Tests mit einer Attrappe, die sich wie `am-synth` verhält |

**Ungeprüft:** ein echter Song mit dieser Anbindung, Klangqualität, Dauer und Speicherbedarf, jede Windows- und Linux-Grafikkarte sowie die Wirkung von `Low VRAM`.
