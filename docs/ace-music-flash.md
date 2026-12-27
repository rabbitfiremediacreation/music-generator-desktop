# ACE Music v1 Flash

Optionale, lokal rechnende Engine mit dem Modell von [ACE Music](https://acemusic.ai). Sie ergänzt ACE-Step und die übrigen Engines. Ohne Auswahl und Zustimmung lädt, startet und installiert die App dafür nichts. Standardauswahl, Songs, Presets und installierte Modelle bleiben unverändert.

[Aufgaben vor einer Veröffentlichung und Zuordnung der Auflagen](ace-music-flash-release.md) · [Labs: Vulkan-Engine ohne Python](ace-music-flash-vulkan.md) · [Labs: acemusic.cpp](ace-music-flash-acemusic-cpp.md)

## Windows vorerst nicht verfügbar

Beim ersten Test unter Windows 11 hat Microsoft Defender den Dienst `acemusic.exe` aus dem offiziellen Release 0.3.2 als Trojaner eingestuft und unter Quarantäne gestellt. Ein Fehlalarm ist wahrscheinlich, aber nicht bewiesen. Bis das geklärt ist, bietet die App Flash unter Windows nicht an. Die einzigen Ausnahmen sind zwei Labs-Versuche in Develop-Versionen, die diesen Dienst nicht verwenden: [OpenNativeEngines](ace-music-flash-vulkan.md) und [acemusic.cpp](ace-music-flash-acemusic-cpp.md) ([#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502)):

- Modellauswahl, Modellmanager, MCP und Handy zeigen keine Flash-Variante zur Auswahl. Die App installiert und lädt nichts dafür.
- Unter **Einstellungen → Engines** steht der Grund.
- Eine früher installierte Runtime und die Zwischenergebnisse lassen sich dort weiter entfernen.
- Vorhandene Flash-Songs bleiben in der Bibliothek, abspielbar und exportierbar. Neu rechnen, eine andere Qualität, Retake und Verlängern mit Flash lehnt die App mit demselben Grund ab.

Der [kurze Ordner](#kurzer-ordner-unter-windows) und der Hinweis zum Neustart nach dem Installer bleiben im Code, damit Windows später leicht zurückkommt.

## Stand der Prüfung

| Nachweis | Stand |
| --- | --- |
| Automatisierte Tests mit nachgebildetem Dienst und erzeugten Audiosignalen | vorhanden |
| Vertragstest gegen das offizielle Programm `acemusic` 0.3.2 mit der synthetischen Testumgebung des Herstellers | auf Apple Silicon bestanden |
| Echte Gewichte auf Apple Silicon | Ein Song mit MLX 4-bit am 2026-12-19 auf einem M5 Pro mit 64 GB: 74,1 s Audio in 99,9 s einschließlich Modellstart. Lief über Warteschlange und Bibliothek, aber **nicht über die Oberfläche und nicht mit getrenntem Internet** |
| Experimentelle Engine ohne Python | Am 2026-12-19 auf demselben Mac (macOS 26.6.2) gemessen und mit der offiziellen Runtime verglichen, siehe [Messung](#messung). Ein 75-Sekunden-Song lief danach auch über Warteschlange und Bibliothek der App. In der App-Sandbox besteht sie den Selbsttest. Am 2026-12-20 lief sie mit 4-bit und 8-bit auch auf einem [M1 Pro mit 32 GB](#m1-pro), dort direkt im Worker ohne die App. **Oberfläche, ein Song aus dem signierten Paket und andere Macs als diese beiden sind nicht geprüft** |
| Linux auf NVIDIA-Hardware | **nicht geprüft**, Rückmeldungen in [#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412) |
| Release-Paket für macOS | Beide Enginepakete starten in der App-Sandbox einer lokal ad hoc signierten App (2026-12-19, macOS 26.6.2). Die offizielle Runtime erzeugte in einer Sandbox-Testapp einen Song mit dem synthetischen Testmodell des Herstellers. **Echte Gewichte aus dem signierten Paket, Notarisierung, externe Modellordner und macOS 14 und 15 sind nicht geprüft**, siehe [macOS](#macos-release-pakete) |

## Feste Versionen

| Bestandteil | Version | Lizenz |
| --- | --- | --- |
| [Dienst `acemusic`](https://github.com/ACE-Music/ACE-Music-V1-Flash/tree/9ceb015365da1b90dbeaab9e64f8e75ca6db1e83) | 0.3.2, Commit `9ceb015365da1b90dbeaab9e64f8e75ca6db1e83` | Apache-2.0 |
| [Modellrepository](https://huggingface.co/ACE-Music/ACE-Music-V1-Flash/tree/24af681c6be59f85cca8213a898de2e0b854ea04) | Revision `24af681c6be59f85cca8213a898de2e0b854ea04` | Community License |
| Lizenztext | SHA-256 `a1a67b8bb86ac2b13a203a5029acf119c79b72f6e7c8715d848d5fe1316a4f16`, AUP-Stand 2026-12-08 | |
| uv | 0.13.12 | MIT oder Apache-2.0 |

Downloadadressen, Größen und Prüfsummen der Programme stehen in `src-tauri/src/flash/release.rs`, die der Modelldateien in `models/catalog.json`. Es gibt keine Einstellung für andere Quellen. Die Python-Umgebung baut das offizielle Setup aus seiner eigenen `uv.lock`.

## Hardware und Downloadgrößen

| Variante | System | Mindestspeicher | Modell |
| --- | --- | --- | --- |
| MLX 4-bit | Apple Silicon | 24 GiB gemeinsamer Speicher, mit der [experimentellen Engine](#macs-mit-16-gb) 16 GiB | 10,87 GB |
| MLX 8-bit | Apple Silicon | 32 GiB gemeinsamer Speicher | 11,84 GB |
| INT4 | Linux x64, NVIDIA | 15 GiB RAM, 7,5 GiB VRAM | 8,60 GB |
| INT8 | Linux x64, NVIDIA | 15 GiB RAM, 9,5 GiB VRAM | 9,27 GB |
| BF16 | Linux x64, NVIDIA | 23 GiB RAM, 22,5 GiB VRAM | 10,55 GB |

Die App empfiehlt die kleinste passende Variante. Das entspricht der Vorgabe des Herstellers.

Nutzer müssen kein Python installieren. Die App legt einmalig eine eigene Python-Umgebung an: rund 0,2 GB unter macOS und 3,9 GB unter Linux.

Nicht angeboten werden:

- **Intel-Macs und Windows mit AMD-Grafik:** vom Hersteller nicht unterstützt.
- **Windows mit NVIDIA:** vorerst ausgesetzt, siehe [Windows vorerst nicht verfügbar](#windows-vorerst-nicht-verfügbar).
- **ROCm und MUSA:** hier nicht geprüft.
- **C++ mit Metal, Vulkan oder CPU:** Der Hersteller hat dafür eigene Programme, veröffentlicht aber keine fertigen GGUF-Gewichte. Nutzer müssten sie mit Python selbst umwandeln. Auch dieser Weg braucht Python-Worker, und die Klangerzeugung ist laut Hersteller auf derselben Karte mehrfach langsamer als mit PyTorch. [Beschreibung des Herstellers](https://github.com/ACE-Music/ACE-Music-V1-Flash/blob/9ceb015365da1b90dbeaab9e64f8e75ca6db1e83/acemusic/backend/README.md#run-the-c-backend)

## Experimentelle Engine ohne Python

`engines/flash-mlx` ist unsere eigene Umsetzung in Rust mit MLX und Metal. In der Modellauswahl heißt sie **ACE Music v1 Flash · Native MLX** und trägt die Kennzeichen **ONE** (Open Native Engines) und **Experimentell**. Im Katalog steht dafür `runtime.open_native`. Seit 0.5.1 empfiehlt die App auf dem Mac diese Engine statt der offiziellen Runtime, sobald sie installiert ist oder die App sie installieren kann. Wer die offizielle Runtime nutzt, behält sie; umgestellt wird nichts. ACE Music hat unsere Engine weder entwickelt noch geprüft.

Sie rechnet mit denselben offiziellen Dateien wie die offizielle Runtime, einschließlich Drafter, ohne Umwandlung. Lizenzdialog und Zustimmung gelten genauso, auch für MCP und Handyzugriff. Die App lädt dafür weder Python noch den Dienst.

Die Engine läuft wie der offizielle Dienst als eigener Prozess, der nur auf `127.0.0.1` lauscht und dieselben Adressen für Sessions anbietet. Die App nutzt für beide denselben Code für Warteschlange, Vorschau, Pause und Retake. Die Modelle bleiben zwischen zwei Songs geladen und werden nach zehn Minuten Leerlauf entladen.

| | Offizielle Runtime | Experimentelle Engine |
| --- | --- | --- |
| System | Apple Silicon, NVIDIA unter Linux | nur Apple Silicon |
| Vorhören, Pause, Fortsetzen, auch nach einem Neustart der App | ja | ja |
| Stoppen und Entwurf behalten | ja | ja |
| Retake ab Zeitposition | ja | ja, aber nur von Songs derselben Engine |
| Fertigen Song verlängern | nein | ja |
| Partitur transponieren | ja | ja |
| Gesangsoktave, Kreativität, Beschreibung im Songplan, Rechenverfahren | ja | ja |
| Eigene LoRA | ja | ja |
| Schnelleres Schreiben mit dem Drafter | ja | ja |
| Eigene Partitur, Tempo, Tonart, Takt, Sprache | ja | ja |
| Modell zwischen zwei Songs geladen | Sprachmodell und Klangerzeugung wechseln sich je Song ab | ja, alle Teile zugleich. Mit [Low VRAM](#dit-precision-und-low-vram) nein |

Bekannte Unterschiede:

- Eine Pause, während das Sprachmodell schreibt, ergibt nach dem Fortsetzen einen anderen Song als ohne Pause. Eine Pause während der Klangerzeugung ändert nichts.
- Die Vorschau beginnt mit dem ersten ganzen Fenster von 30,7 s. Der offizielle Dienst liefert davor ein kurzes Stück von 4,5 s.
- Jede Engine setzt nur ihre eigenen Songs fort. Die Zwischenergebnisse liegen getrennt in `flash/native-sessions/`.

### DiT precision und Low VRAM

Unter **Einstellungen → Modelle → Engines** steht unter der Tabelle der eingeklappte Bereich **ACE Music v1 Flash · Native MLX**. Er erscheint, sobald die Engine installiert ist. Mit den Voreinstellungen rechnet sie wie bisher.

| Einstellung | Werte | Wirkung |
| --- | --- | --- |
| `DiT precision` | `BF16` (Voreinstellung ab 24 GiB), `8-bit` (Voreinstellung [darunter](#macs-mit-16-gb)), `4-bit` | Genauigkeit des Diffusion Transformers (DiT), der aus der geschriebenen Musik den Klang macht. Bei gleichem Seed kann ein anderer Song entstehen. |
| `Low VRAM` | aus (Voreinstellung), an | Hält nur die Modellteile im Speicher, die gerade rechnen. |

Sprachmodell, Drafter und Text-Encoder rechnen weiterhin mit 4-bit oder 8-bit, je nach Modellauswahl.

**DiT precision**

- Die offiziellen Gewichte des DiT liegen in BF16 vor, und seine Schichten rechnen auch so. Normen, der Zustand der rekurrenten Schichten und die Guidance rechnen in FP32. Daran ändert die Einstellung nichts.
- Für `8-bit` und `4-bit` quantisiert die Engine beim Laden aus den offiziellen Dateien, in Gruppen zu 64 Werten. Eigene Modelldateien gibt es nicht.
- Quantisiert werden alle Matrizen ohne Bias in den 24 Schichten. Das sind rund 2,7 von 2,9 GB und dieselben Matrizen wie bei den Text-Encodern.
- Unverändert bleiben die Projektionen am Ein- und Ausgang, die Tabellen, die Refiner, Normen und Faltungen. Sie sind klein, und bei den Projektionen mit Bias kostet schon ein zusätzlicher Rundungsschritt hörbar Genauigkeit.
- `8-bit` spart rund 1,3 GB und `4-bit` rund 2,0 GB Spitzenspeicher.

Die Precision gehört zum Song. Er behält den Wert, mit dem er eingereiht wurde, auch beim Fortsetzen, bei einem neuen Versuch und in anderer Qualität. Retake und Verlängern übernehmen den Wert des Originals, auch wenn inzwischen etwas anderes eingestellt ist. Songs ohne Angabe gelten als `BF16`. Den verwendeten Wert nennen die **ⓘ Aufnahmedetails**. Der Dienst meldet seine Precision der App und lehnt es ab, einen Song mit einer anderen fortzusetzen.

**Low VRAM**

Das Sprachmodell schreibt die Musik immer vollständig, bevor der DiT anfängt. Mit `Low VRAM` lädt die Engine deshalb zuerst Sprachmodell und Drafter, gibt beide frei, lädt danach DiT und Audiodecoder und gibt nach dem Song alles frei. Vorschau, Pause und Fortsetzen bleiben. Dafür lädt jeder Song die Modelle neu, auch nach einer Pause. Ist die Musik schon fertig geschrieben, bleibt das Sprachmodell beim Fortsetzen weg. Beim Start des Dienstes prüft die Engine dann nur die LoRA. Fehlende oder beschädigte Modelldateien fallen erst beim ersten Song auf.

Am Ergebnis ändert das nichts. Deshalb gilt für alle Songs die aktuelle Einstellung, auch für ältere. Die Aufnahmedetails nennen `Low VRAM`, wenn es an war.

Eine geänderte Einstellung gilt ab dem nächsten Song. Der Dienst startet dann neu, ein laufender oder pausierter Song geht vorher im bisherigen Dienst zu Ende. MCP und Handyzugriff bieten keine der beiden Einstellungen an und rechnen mit denen des Desktops. Ein älteres Enginepaket kennt sie nicht. Mit den Voreinstellungen läuft es weiter, sonst meldet die App, dass die Engine aktualisiert werden muss.

**Downgrade der Engine:** Ein älteres Enginepaket schreibt gespeicherte Songs beim Öffnen neu und verliert dabei die Angabe zur Precision. Nach der Rückkehr zur neuen Version gelten solche Songs in der Engine als `BF16`. Wurden sie mit `8-bit` oder `4-bit` begonnen, lehnt die Engine Fortsetzen, Retake und Verlängern ab. Sie mischt nichts unbemerkt, der Song muss dann neu erzeugt werden.

**Geprüft** am 2026-12-23 auf einem M5 Pro mit 64 GB, Engine `7c9ee2f8`, Modellrevision `24af681c6be5`, Sprachmodell in 8 Bit, zwei Songs mit Gesang von rund 60 s:

| DiT precision | Low VRAM aus | Low VRAM an | Abweichung der Latents von `BF16` |
| --- | --- | --- | --- |
| `BF16` | 11,1 GB | 7,1 GB | – |
| `8-bit` | 9,8 GB | 6,4 GB | 1,9 % |
| `4-bit` | 9,1 GB | 6,4 GB | 16,7 % und 17,6 % |

- Die Voreinstellung ergibt dieselben Latents und dieselbe WAV-Datei wie die Engine davor (`5f88f6a7`).
- `Low VRAM` ergibt mit jeder Precision (geprüft mit einem der beiden Songs) dieselben Latents und dieselbe WAV-Datei wie ohne, mit `BF16` auch nach einer Pause.
- Die Token sind je Song in allen Läufen gleich. Die Precision ändert also nur die Klangerzeugung.

**Hier nicht geprüft:** Retake, Verlängern und LoRA. Das Sprachmodell in 4 Bit, einen langen Song am Stück und einen M1 Pro behandelt der [nächste Abschnitt](#macs-mit-16-gb). Die Prüfung führt `engines/flash-mlx/tests/precision.py` aus. Sie rechnet Song für Song, lässt sich jederzeit abbrechen und macht danach dort weiter. Fertige Läufe zählen nur, solange Engine, Modelle und Eingaben dieselben sind.

Welche Einstellungen eine Engine anbietet, steht in `engine_settings` ihres Eintrags in `models/catalog.json`.

#### Macs mit 16 GB

Die experimentelle Engine bietet MLX 4-bit ab 16 GiB an. Unter 24 GiB ist `Low VRAM` immer an, und der Schalter lässt sich nicht ausschalten. Die Grenze steht als `low_vram_below_ram_bytes` in `engine_settings`. Die `DiT precision` steht dort anfangs auf `8-bit` und bleibt frei wählbar. Ein schon gespeicherter Wert ändert sich nicht. Die offizielle Runtime verlangt weiter 24 GiB, MLX 8-bit weiter 32 GiB.

**Auf einem Mac mit 16 GB hat das noch niemand geprüft.** Die Grenze folgt aus Messungen auf einem M1 Pro mit 16 GPU-Kernen und 32 GB, macOS 27.2.1, am 2026-12-24: Engine auf Stand `17c87260`, gebaut für macOS 26.2, Sprachmodell in 4 Bit, `Low VRAM` an, je ein Lauf. Es wurde nichts zusätzlich ausgelagert. Der Speicherdruck war bei den kurzen Songs durchgehend normal und stand beim langen in einer von 125 Proben auf Warnung.

| Song | DiT precision | Höchster Speicherbedarf | Dauer mit Laden |
| --- | --- | --- | --- |
| 60 s Gesang, 16 Schritte | `BF16` | 9,5 GB | 156 s |
| 60 s Gesang, 16 Schritte | `8-bit` | 8,2 GB | 162 s |
| 583 s Instrumental am Stück, 4 Schritte | `BF16` | 9,8 GB | 627 s |

Zum Vergleich: Ohne `Low VRAM` brauchte derselbe Mac am 2026-12-20 für einen anderen Song 11,9 GB. Der M5 Pro kam mit `Low VRAM` und dem größeren Sprachmodell auf 7,1 GB, andere Chips können also deutlich mehr brauchen als er.

### Gleichheit mit der offiziellen Runtime

Auf einem Mac mit M5 und macOS 26.2 oder neuer schrieb die Engine für den Song der Tabelle dieselben Token für Plan, Partitur und Musik wie die offizielle Runtime, mit 4-bit und mit 8-bit. Das gilt **nicht für jeden Song**: Die Werte des Sprachmodells weichen durch Rundung um rund 0,05 % ab. Liegen zwei Token fast gleichauf, wählen die Runtimes verschieden, und ab dort entsteht ein anderer Song. Am 2026-12-19 traf das bei 3 von 4 Anfragen zu, zum Teil schon im Plan, zum Teil erst in der Musik. Der Audiodecoder rechnet mit den Metal-Kerneln des Herstellers und liefert bei gleicher Eingabe dieselben Samples. Der verbleibende Unterschied entsteht in der Klangerzeugung (DiT) durch Rundung: rund 1,4 % Abweichung im Zwischenergebnis.

| Vergleich der fertigen WAV-Dateien, 74 s, Seed 42 | 4-bit | 8-bit |
| --- | --- | --- |
| Länge | gleich | gleich |
| Abstand des Unterschieds zum Signal | 31,5 dB | 32,7 dB |
| Korrelation | 0,99965 | 0,99973 |
| Lautheit, Spitzenpegel | −16,0 LUFS und −1,5 dBTP in beiden | −16,0 LUFS und −1,3 dBTP in beiden |

Der Unterschied ist von der ersten Sekunde an vorhanden und bleibt über den Song gleich (28 bis 36 dB je 5 s). Ob er hörbar ist, hat noch niemand im Hörvergleich geprüft.

**Seit 0.6.0 ergeben manche Seeds mit der experimentellen Engine einen anderen Song als bisher.** Bis 0.5.1 zog sie das erste Token jedes Abschnitts (Plan, Partitur, Musik) mit einem anderen Verfahren als die offizielle Runtime. Der Vergleich oben stammt aus der Zeit davor. Ein Teil der 3 abweichenden Anfragen kann daran gelegen haben, nachgemessen ist das nicht. Die Korrektur beseitigt nur diese Ursache, volle Gleichheit verspricht sie nicht. Gemessen am 2026-12-27 auf einem M5 Pro mit 8-bit, 10 s und den Seeds 1, 7 und 42, je Build gegen die offizielle Runtime mit den passenden Kerneln: Bei gleicher Vorgabe stimmen jetzt in allen 6 Fällen alle 250 Musik-Token überein, vorher in 2. Der Plan weicht mit dem Build für macOS 26.2 bei Seed 7 und 42 weiter ab. Vorhandene Audiodateien bleiben unverändert, und auch [HQ](#songs-neu-rechnen) behält die Musik eines Songs: Es rechnet die gespeicherten Musik-Token neu, statt den Song noch einmal aus dem Seed zu schreiben.

MLX übersetzt seine Kernel für M5-Chips erst ab macOS 26.2 so wie die offizielle Runtime. Das Enginepaket enthält deshalb zwei Builds, und die App wählt nach der Systemversion. Auf älteren Systemen und älteren Chips rechnen beide Runtimes mit anderen Kerneln. Dort ist die Gleichheit **nicht geprüft**. Auf dem M5 ergab der Build für macOS 14 einen anderen Song als die offizielle Runtime.

### Messung

M5 Pro, 64 GB, macOS 26.6.2, MLX 0.32.5 in beiden Runtimes. Ein Auftrag mit Gesang, 75 s gewünscht, 16 Schritte, CFG 1,0, Seed 42. Ergebnis: 74,1 s Audio mit 4-bit und 74,6 s mit 8-bit. Je Zelle der Median, darunter die einzelnen Läufe. „Kalt“ zählt vom Start des Prozesses bis zur fertigen WAV-Datei, mit Modelldateien im Dateicache des Systems. „Warm“ ist ein weiterer Song im selben Prozess. Während der Messung liefen andere Programme des Nutzers mit einer Last von 1 bis 4 Prozessorkernen, aber keine andere Engine.

| | Offizielle Runtime | Experimentelle Engine | Unterschied |
| --- | --- | --- | --- |
| 4-bit kalt | 68,7 s (70,7 · 68,7 · 66,9) | 39,6 s (39,6 · 39,8 · 38,5) | −42 % |
| 4-bit warm | 45,0 s (46,1 · 43,2 · 45,0 · 46,7 · 44,3 · 44,9) | 37,1 s (36,5 · 36,3 · 38,2 · 37,0 · 40,2 · 37,1) | −18 % |
| 8-bit kalt | 76,2 s (76,2 · 76,2 · 78,5) | 44,1 s (46,5 · 44,1 · 43,8) | −42 % |
| 8-bit warm | 50,1 s (48,9 · 50,3 · 49,8 · 48,6 · 50,3 · 50,4) | 41,4 s (41,7 · 43,5 · 40,7 · 39,4 · 41,1 · 43,6) | −17 % |
| Rechenzeit je Sekunde Audio, 4-bit warm | 0,61 s | 0,50 s | |
| Erstes Audio, 4-bit warm | 20,3 bis 23,5 s | 18,6 bis 21,8 s | |
| Höchster Speicherbedarf 4-bit | 6,9 bis 7,3 GB | 9,0 bis 9,5 GB | |
| Höchster Speicherbedarf 8-bit | 7,2 bis 7,3 GB | 10,9 bis 11,3 GB | |

Sprachmodell, Klangerzeugung und Decoder rechnen in beiden Runtimes gleich schnell: rund 11 s, 18 bis 21 s und 6 s für diesen Song. Die Engine spart den Start von Python, das Nachladen der Modelle vor jedem Song und das Auffüllen des letzten Fensters. Sie braucht mehr Speicher, weil alle Modelle zugleich geladen bleiben.

Bauen braucht Rust, CMake und Xcode mit der Metal Toolchain:

```sh
node scripts/desktop/prepare-flash-mlx.mjs   # für die Entwicklung, nach src-tauri/resources/engine
MUSIC_GENERATOR_FLASH=1 npm run bundle        # beide Flash-Engines als Enginepakete
```

Ohne diese Variable enthält ein Release-Paket die Engine nicht, und die Modellauswahl zeigt sie nicht an. Das Enginepaket enthält das Programm, die MLX-Kernel und die Lizenztexte, aber keine Modelldateien. Als Plug-in mit der Sandbox-Brücke der App startet es in der App-Sandbox. `logs/flash-mlx.log` enthält Fehler, aber keine Liedtexte und Partituren.

#### M1 Pro

Gemessen am 2026-12-20 mit der experimentellen Engine direkt im Worker, Stand `f503e21a`, MLX 0.32.5. Derselbe Auftrag auf beiden Macs: Seed 42, Midpoint, 16 Schritte, CFG 1, Ergebnis rund 74,4 s Audio mit 4-bit und 74,8 s mit 8-bit. Angegeben ist der Median aus drei warmen Läufen.

| | M1 Pro (16 GPU-Kerne), 32 GB, macOS 27.2.1 | M5 Pro, 64 GB, macOS 26.6.2 |
| --- | --- | --- |
| 4-bit bis zur WAV-Datei | 182,50 s (182,50 · 182,53 · 182,07) | 34,44 s |
| 8-bit bis zur WAV-Datei | 184,09 s (183,74 · 184,09 · 184,52) | 37,24 s |
| Erstes Audio, 4-bit | 74,99 s | 17,43 s |
| Erstes Audio, 8-bit | 76,16 s | 20,14 s |
| Höchster Speicherbedarf | 11,9 GB (4-bit), 13,7 GB (8-bit) | 9,5 GB (4-bit), 11,3 GB (8-bit) |

Der Vergleich zwischen beiden Macs ist ein Richtwert: MLX war auf dem M1 Pro statisch und auf dem M5 Pro dynamisch eingebunden. Mit der Tabelle oben sind die Werte nicht vergleichbar, weil der Messaufbau ein anderer war.

- **Tempo:** Der M1 Pro rechnet rund 2,5-mal so lange, wie der Song dauert. Daraus folgt, dass die Wiedergabe beim Vorhören stocken kann. Gemessen ist das nicht.
- **Speicher:** Vor der ersten Messung war der Speicherdruck erhöht, bis andere Apps geschlossen waren. Danach war er zu Beginn aller Läufe normal und stieg mit 8-bit einmal vorübergehend auf die Stufe Warnung. Über Macs mit weniger als 32 GB sagt die Messung nichts.
- **Auf dem M1 Pro nicht geprüft:** signiertes App-Paket und Oberfläche, der Vergleich mit der offiziellen Runtime, ältere macOS-Versionen, Retake, Verlängern, LoRA, CFG über 1 und HQ am Stück. Andere M1-Modelle sind ebenfalls nicht geprüft.

## Ablauf

```text
Modellauswahl → Lizenzdialog → Zustimmung (Rust) → Runtime → Gewichte
Song-Formular → Warteschlange → Zustimmung prüfen → Dienst auf 127.0.0.1 starten → Identität prüfen
             → Session anlegen und der Job-ID zuordnen → Ereignisse und PCM-Vorschau
             → WAV abrufen und prüfen → Bibliothek
```

| Modul | Aufgabe |
| --- | --- |
| `src-tauri/src/flash/consent.rs` | Lizenztext, Zustimmung, zentrale Prüfung |
| `release.rs`, `runtime.rs`, `layout.rs`, `short_folder.rs` | Versionen, Installation, Ordner |
| `package.rs` | offizielle Runtime als signiertes Enginepaket für macOS |
| `environment.rs`, `service.rs` | abgeschottete Umgebung, Start, Identität, Beenden |
| `api.rs`, `options.rs` | typisierte Schnittstelle und Eingabeprüfung |
| `generation.rs`, `jobs.rs`, `live.rs`, `retake.rs` | Songerzeugung, Wiederanlauf, Vorschau, Retake |
| `score.rs`, `score/` | liest die ABC-Partitur, schreibt sie als MIDI, berechnet die Positionen der Songparts und stellt sie um |
| `../mlx_build.rs`, `precision.rs`, `engines/flash-mlx/` | experimentelle Engine ohne Python, Wahl ihres Builds und ihrer DiT precision |
| `frontend/flash/` | Dialog, Karte, Optionen, Vorschau, Songdetails |

## Installation und Offline-Betrieb

1. In der Modellauswahl **ACE Music v1 Flash** und eine Variante wählen.
2. Lizenz lesen, das Häkchen setzen und **Zustimmen und installieren** wählen.
3. Die App lädt den Dienst, uv, die Python-Umgebung und die Modelldateien. Ein Abbruch ist jederzeit möglich. Angefangene Dateien werden fortgesetzt.

Danach braucht die Songerzeugung kein Internet. Der Dienst startet erst bei Bedarf, bekommt `HF_HUB_OFFLINE=1` und entlädt sich nach zehn Minuten Leerlauf. Vor anderen Engines wird er beendet. Abgeschlossene Songs brauchen ihn nicht.

Unter **Einstellungen → Engines** lässt sich die Runtime prüfen, reparieren, aktualisieren und entfernen. Bei einem Update bleibt die alte Runtime erhalten, bis die neue vollständig installiert ist.

### Datenpfade

Alles liegt im [Datenordner der App](../README.md#daten-und-updates), die Gewichte im gewählten Modellordner. Nur die Runtime liegt unter Windows [in einem eigenen kurzen Ordner](#kurzer-ordner-unter-windows).

| Pfad | Inhalt |
| --- | --- |
| `flash/consent.json` | Lizenz- und AUP-Stand, Hash, Modellrevision, UTC-Zeitpunkt |
| `flash/runtime/0.3.2/` | Dienst, uv und Python-Umgebung. Im Mac-Paket ersetzt sie das Enginepaket `flash-runtime`, unter Windows liegt sie in `%LOCALAPPDATA%\mg-flash\0.3.2\`. |
| `flash/sessions/`, `flash/native-sessions/` | Audio und Zwischenergebnisse für Retakes, je Runtime |
| `flash/jobs/`, `flash/config/`, `flash/cache/`, `flash/work/` | Jobzuordnung und private Arbeitsordner |
| `<Modelle>/ace-music-flash/24af681c6be5/` | Modelldateien |
| `logs/flash.log`, `logs/flash-mlx.log`, `logs/flash-setup.log` | Diagnose ohne Songtexte und Audiodaten. `flash.log` enthält die Start- und Lademeldungen des Dienstes und alle Fehler. Die Python-Prozesse schreiben nur Fehler, weil sie sonst Songbeschreibungen und Token mitschreiben. Statt des Modellordners steht dort `<models>`. Andere Pfade, etwa von Programmdateien, können in Fehlermeldungen vorkommen. |

#### Kurzer Ordner unter Windows

Windows erlaubt ohne `LongPathsEnabled` nur Ordner bis 247 Zeichen. Im Datenordner kam das Setup des Herstellers auf rund 260 und brach ab. Die Runtime liegt deshalb in `%LOCALAPPDATA%\mg-flash\<Version>\`.

| Benutzername | Tiefster bekannter Ordner des Setups im Datenordner | im kurzen Ordner |
| --- | --- | --- |
| 5 Zeichen | 260 | 212 |
| 20 Zeichen | 275 | 227 |

Die Werte sind berechnet. **Eine Installation und ein Song mit `LongPathsEnabled` = `0` sind nicht geprüft.** Auch im kurzen Ordner haben bei einem Benutzernamen mit 5 Zeichen noch 321 installierte Dateien Pfade ab 260 Zeichen, alle aus vLLM. Ob `uv` damit zurechtkommt und ob eine davon beim Erzeugen fehlt, muss der Test zeigen.

- **Nur für den normalen Datenordner:** Läuft die App mit einem anderen Datenordner, etwa über `MUSIC_GENERATOR_DEV_DATA_DIR`, bleibt die Runtime dort. So teilen sich zwei Datenordner nie eine Runtime.
- **Vorhandene Installation:** Eine fertige Runtime im Datenordner wird weiter genutzt und nicht neu geladen. Erst **Reparieren** oder eine neue Version legt sie im kurzen Ordner an. Reste einer abgebrochenen Installation löscht die App vor der nächsten Installation.
- **Entfernen** löscht beide Orte. Die App erkennt ihren Ordner an der Datei `music-generator.txt`. Einen fremden Ordner namens `mg-flash` und Verknüpfungen rührt sie nicht an. Dann bleibt die Runtime im Datenordner.

### Deinstallation

1. **Einstellungen → Engines → ACE Music v1 Flash:** Runtime entfernen und bei Bedarf Zwischenergebnisse löschen.
2. **Einstellungen → Modelle:** Gewichte entfernen.
3. Auf Wunsch die Zustimmung zurücksetzen.

Wer unter Windows die ganze App von Hand entfernt, löscht neben dem Datenordner auch `%LOCALAPPDATA%\mg-flash`. Der Installer entfernt beide nicht.

Songs bleiben in der Bibliothek. Solange Flash-Songs in der Warteschlange stehen, ist das Entfernen der Runtime gesperrt.

## Funktionsumfang der angebundenen Version

| Funktion | Stand |
| --- | --- |
| Beschreibung, mehrsprachiger Text, Instrumental | unterstützt. Gesangssongs brauchen einen Text. |
| Länge | 5 bis 600 Sekunden oder vom Modell bestimmt |
| Seed und Schritte | unterstützt, 1 bis 100 Schritte |
| CFG | 1 bis 20 auf Apple Silicon. Mit NVIDIA rechnet die Runtime nur mit 1, deshalb fehlt der Regler dort. |
| Gesangsoktave, Kreativität, Beschreibung im Songplan, Rechenverfahren | unterstützt, siehe [Weitere Einstellungen](#weitere-einstellungen) |
| Qualitätsstufen | Schnell, Standard, Hoch und Extra hoch setzen 8, 16, 24 und 32 Schritte, bei anderen Rechenverfahren entsprechend mehr, siehe [Qualitätsstufen](#qualitätsstufen) |
| Fertigen Song in anderer Qualität neu rechnen | Standard, Hoch, Extra hoch und Ultra mit 100 Schritten, siehe [Songs neu rechnen](#songs-neu-rechnen) |
| BPM, Tonart, Takt, Sprache | Hinweise für die Planung. Das Modell kann davon abweichen. |
| Vorhören, Pause, Fortsetzen, Stoppen | unterstützt. Teilaudio lässt sich als Entwurf behalten. |
| ABC-Partitur | anzeigen, kopieren, einfügen, bearbeiten und neu erzeugen. Die App prüft die Grundform, der Dienst den Inhalt. |
| Partitur als MIDI | siehe [Partitur als MIDI](#partitur-als-midi) |
| Songparts in der Zeitleiste | siehe [Songparts](#songparts) |
| Songparts umstellen, wiederholen und entfernen | füllt das Formular vor, siehe [Songparts umstellen](#songparts-umstellen) |
| Akkordblatt mit Liedtext | Labs, standardmäßig aus, siehe [Akkordblatt](#akkordblatt-labs) |
| Notenblatt der Gesangsstimme | Labs, standardmäßig aus, siehe [Notenblatt](#notenblatt-labs) |
| Anderer Stil, neuer Liedtext zur Melodie | füllt das Formular vor, siehe [Neue Fassungen über die Partitur](#neue-fassungen-über-die-partitur) |
| Ab einer Stelle neu | neues Ende als verknüpfte Version. Braucht die Zwischenergebnisse derselben Modellrevision. |
| Fertigen Song verlängern | neue verknüpfte Version, nur für Songs der experimentellen Engine, siehe [Songs verlängern](#songs-verlängern) |
| Cover aus einer Audiodatei | nicht angeboten. Die Erkennungsmodelle SheetSage2 und MERT sind nur nichtkommerziell nutzbar. |
| Eigene LoRA für das Sprachmodell | eine zur Zeit, nur als lokale Datei, mit Stärke bis 2, siehe [Eigene LoRAs](ace-music-flash-lora.md) |
| LoRAs für ACE-Step, YuE2 oder den Klangteil, Zeitbereich-Neuberechnung und Audioreferenz | nicht kompatibel. Die App lehnt solche LoRAs ab und blendet den Rest aus. |
| Beschleunigung mit dem optionalen NVIDIA-Drafter | nicht installiert |

Die Vorschau gibt das rohe Signal wieder. Der gespeicherte Song ist auf −16 LUFS gebracht und kann deshalb etwas anders laut sein.

### Songdetails

Ein Klick auf den Titel öffnet die Details. Neben der aktiven **Qualität** findest du je nach Song **Neue Version**, **Lyrics**, **Partitur** und unter **ⓘ** die Aufnahmedetails. Bei einer neuen Fassung siehst du hier auch, von welchem Song sie stammt.

- **Neue Version** öffnet die passenden Möglichkeiten für diesen Song. Du erreichst sie auch über **••• → Neue Version …**. Die Auswahl allein startet keine Berechnung. Du kannst zwischen den Möglichkeiten wechseln, ohne deine Eingaben zu verlieren, solange die Songdetails offen bleiben.
- **Lyrics** und **Partitur** zeigen den gespeicherten Text. Ein Klick in den Text kopiert ihn vollständig. Mit der Tastatur geht das über die Eingabetaste oder die Leertaste. Wer nur einen Ausschnitt braucht, kann ihn markieren und wie gewohnt kopieren.
- **Esc** schließt den geöffneten Bereich und setzt den Fokus zurück auf den zugehörigen Knopf.
- Unter **••• → Nutzungsbedingungen** stehen bei jedem fertigen Song die Hinweise zur Nutzung und die verfügbaren Quellen. Die kurzen Lizenzhinweise bleiben in der Songzeile sichtbar. Beruht der Song auf einer Aufnahme eines anderen Modells, stehen dessen Bedingungen an beiden Stellen unter **Vorlage**.

### Songparts

Unter der Wellenform zeigt der Player die Abschnitte der Partitur. Ein Klick springt zum Abschnitt, **Songpart wiederholen** spielt ihn als Schleife. Songs ohne lesbare Partitur zeigen keine Abschnitte.

Unter **Neue Version → Ab einer Stelle neu** wählst du den Anfang eines Abschnitts, übernimmst die aktuelle Position des Players oder gibst die Sekunde selbst ein. Die erste Sekunde bleibt immer erhalten. **Neues Ende erzeugen** legt eine verknüpfte Fassung an. Das Original bleibt unverändert. Die Auswahl erscheint nur, solange die Zwischenergebnisse des Songs noch da sind.

Die App berechnet die Positionen aus Takten und Tempo. Das Modell lässt die Pause vor dem ersten Ton oder Akkord der Partitur meist weg, deshalb zieht die App sie ab. Alle Positionen sind als ungefähr gekennzeichnet.

Gemessen am 2026-12-19 an 15 Songs von 20 bis 180 s mit Tempi von 78 bis 186 BPM. Verglichen wurden Tonhöhen und Einsätze der Partitur mit denen im Audio, je Abschnitt in einem Fenster von 16 s und mit einem Suchbereich von ±4 s:

| | Abweichung |
| --- | --- |
| Verschiebung ohne Abzug der Pause | +0,1 bis −2,5 s, innerhalb eines Songs meist auf 0,1 s konstant |
| Mit Abzug der Pause | 14 von 15 Songs höchstens 0,5 s, ein Song 1,0 s |

Das Tempo der Songs stimmt also mit der Partitur überein, auch nach drei Minuten. In einzelnen Abschnitten mit Wiederholungen war der Vergleich mehrdeutig. Nicht gemessen sind Songs mit neuem Ende, mit eigener Partitur und die Genauigkeit nach Gehör.

### Partitur als MIDI

Öffne in der Songzeile das Downloadmenü mit dem Audioformat, etwa **WAV** oder **MP3**, und wähle **MIDI · Partitur**. Der Eintrag erscheint bei Songs mit gespeicherter Partitur. Fehlt die Audiodatei, bleibt der MIDI-Export verfügbar. Die Datei enthält die geplanten Noten und Akkorde. Die Aufnahme kann davon abweichen.

| Spur | Klang (General MIDI) | Inhalt |
| --- | --- | --- |
| Score | keiner | Tempo, Taktart, Tonart und die Songparts als Marker |
| Vocal | 54, Voice Oohs | der Gesang, eine Oktave tiefer als in der Partitur. Das Modell notiert ihn eine Oktave höher, als er in der Aufnahme klingt. |
| Ins | 1, Acoustic Grand Piano | die Instrumentalmelodie wie notiert |
| Chords | 49, String Ensemble 1 | die Akkordnamen als Dreiklänge und Mehrklänge ab C3, jeder bis zum nächsten Akkord. Die Partitur nennt nur die Namen, die Lage der Töne legt die App fest. |

Der Klang steht als Program Change am Anfang jeder Spur, hier ab 1 gezählt. Er macht die Spuren beim Abspielen unterscheidbar und sagt nichts über die Instrumente der Aufnahme: Die Partitur nennt für „Ins“ kein Instrument. Stimmen mit anderen Namen aus eigenen Partituren bekommen ebenfalls das Klavier. Kanal 10 bleibt für Schlagzeug frei.

Die App liest die Notation, die das Modell schreibt: zwei oder mehr Stimmen, Notenlängen, Vorzeichen, Haltebögen, Pausen über ganze Takte, Akkordnamen und Abschnitte als Kommentarzeilen. Vorzeichen gelten bis zum Taktende für dieselbe Oktave, wie beim Transponieren der offiziellen Runtime. Eigene Partituren können mehr enthalten, zum Beispiel Triolen, Wiederholungen, Auftakte, gleichzeitige Töne in einer Stimme oder einen Tonartwechsel. Die App exportiert sie dann nicht und nennt die Zeile, die sie nicht lesen kann. Auch ein Takt mit falscher Länge und ein Haltebogen zu einer anderen Note führen zu einer Meldung.

Die Pausen und Haltebögen bleiben erhalten. Die Gesangsoktave ist an fünf verschiedenen Partituren im Klang der Aufnahmen geprüft, dazu an acht Aufnahmen im [Versuch zur Erkennung](issue-422/README.md). Für die Instrumentalstimme ist sie nicht geprüft.

Songs ohne gespeicherte Partitur unterstützt die App nicht. Ein [Versuch zur Erkennung aus dem Audio](issue-422/README.md) ergab noch zu viele Fehler für einen Einbau.

### Qualitätsstufen

Die Stufen ändern nur die Schrittzahl der Klangerzeugung. Plan, Partitur und Musiktoken bleiben bei gleichem Seed gleich. Gemessen mit der experimentellen Engine, 4-bit, warm, auf einem M5 Pro am 2026-12-19, je ein Lauf mit einem Gesangssong (74 s) und einem Instrumental (59 s):

| Stufe | Schritte | Gesamtzeit | Abstand zum Ergebnis mit 100 Schritten |
| --- | --- | --- | --- |
| Schnell | 8 | 29,0 s und 23,0 s | 17,8 und 18,5 dB |
| Standard | 16 | 37,2 s und 32,9 s | 25,9 und 26,4 dB |
| Hoch | 24 | 45,4 s und 37,8 s | 31,0 und 30,6 dB |
| Extra hoch | 32 | 53,1 s und 42,5 s | 34,4 und 33,4 dB |

Höhere dB-Werte bedeuten einen kleineren Unterschied. 50 Schritte erreichten 35,6 und 35,2 dB bei 72,9 s und 59,7 s und sind deshalb keine eigene Stufe. Die Schrittzahlen gelten für das Verfahren Midpoint. Andere Verfahren stehen unter [Rechenverfahren](#rechenverfahren). Ob ein Unterschied hörbar ist, sagen diese Werte nicht.

### Textlänge

Beschreibung, Stil und Songtext dürfen zusammen höchstens **4.061 Zeichen** haben. Beide Engines schreiben vor dem Sprachmodell eigene Überschriften um die Texte (`# Caption`, `# Lyric`) und schneiden das Ergebnis bei 4.096 Zeichen ohne Hinweis ab. Die App zieht deshalb den längsten Rahmen ab, 35 Zeichen bei einem Song ohne Songtext. Mit Songtext bleiben so bis zu 14 Zeichen ungenutzt, dafür gilt immer dieselbe Grenze. Ersetzt eine eigene Songplan-Beschreibung den Prompt, gilt sie genauso für diese Beschreibung und den Songtext.

Gezählt wird, was im Formular steht, auch Leerzeichen am Zeilenrand. Die Engines entfernen sie zwar, der offizielle Dienst prüft die Länge aber schon vorher. Zusätzlich gilt die Grenze von 8 KiB für alle nativen Modelle. Auf Japanisch und Chinesisch ist sie nach rund 2.700 Zeichen erreicht, also vor der Zeichengrenze.

Ein vorhandener Song mit 4.062 bis 4.096 Zeichen lässt sich weder erneut versuchen noch ab einer Stelle neu erzeugen. Dafür müssen die Texte im Formular kürzer werden. Wer einen Song verlängert, behält seine Beschreibungen, auch eine Songplan-Beschreibung, die über MCP nicht noch einmal mitgeschickt wurde. Deshalb prüft die native Engine die Länge vor dem Rechnen mit den Texten, die wirklich gelten. Aufträge, die schon in der Warteschlange stehen, laufen wie bisher.

Das Klangmodell liest höchstens 512 Token der Beschreibung aus dem Songplan und 2.048 Token des Songtexts. Den Rest lässt es ohne Hinweis weg. Gezählt mit seinem Tokenizer und fortlaufend wiederholten Beispieltexten:

| Sprache | Songtext in voller Länge | Eigene Songplan-Beschreibung: 512 Token erreicht nach |
| --- | ---: | ---: |
| Deutsch | 1.070 Token | etwa 1.800 Zeichen |
| Englisch | 993 Token | über 2.048 Zeichen, also nie |
| Japanisch | 1.982 Token | etwa 790 Zeichen |
| Chinesisch | 1.749 Token | etwa 670 Zeichen |

### Weitere Einstellungen

Im Songformular findest du **Kreativität** direkt unter **Qualität**. Unter **Erweitert** kannst du [eigene LoRAs](ace-music-flash-lora.md) verwalten und die Einstellungen für Partitur, Songplan und Klangberechnung anpassen. Öffne einen Abschnitt und klicke auf **ⓘ**, um die Erklärungen einzublenden.

Sobald eine Partitur vorliegt, verschiebt **Transponieren** das gesamte Stück in Halbtonschritten. Mit **Gesangsoktave** kannst du unabhängig davon nur die Gesangsmelodie um bis zu zwei Oktaven anheben oder absenken.

Wer nichts ändert, bekommt bei gleichem Seed denselben Song wie ohne diese Einstellungen. Die App schickt nur geänderte Werte an die Engine. Beide Engines verstehen dieselben Werte.

| Einstellung | Wirkung auf den Song | Zeit | Feld und Grenzen |
| --- | --- | --- | --- |
| Gesangsoktave | verschiebt nur die Gesangsmelodie der Partitur, zusätzlich zum Transponieren. Nur mit Partitur. | gleich | `score_octaves`, −2 bis 2 |
| Kreativität | links bleibt das Modell beim Naheliegenden, rechts wagt es mehr und kann auch danebenliegen | gleich | `sampling`, siehe unten |
| Songplan → Eigene Beschreibung | ersetzt die Beschreibung, die das Modell sonst selbst in den Plan schreibt | gleich | `plan_caption`, höchstens 2048 Zeichen |
| Nur dieser Beschreibung folgen | Partitur und Musik sehen die Beschreibung oben im Formular nicht mehr | gleich | `plan_caption_prompt`, nur mit eigener Beschreibung |
| Verfahren | wie aus der fertigen Musik Klang wird, Melodie und Text bleiben gleich | je Qualitätsstufe etwa gleich | `sampler`: `midpoint`, `euler`, `ab3` |
| Überlappung | wie viel vom vorigen Abschnitt für den Übergang noch einmal gerechnet wird | kein messbarer Unterschied bei 45 s | `redo`: 12, 16 oder 32 |
| Am Stück rendern | der ganze Song entsteht auf einmal, ohne Übergänge und ohne Live-Vorschau. [HQ](#songs-neu-rechnen) rechnet immer so. | bei 45 s kürzer, braucht bei langen Songs [mehr Speicher](#speicherbedarf-am-stück) | `streaming: false` |

#### Kreativität

Der Regler **Kreativität** geht von −5 bis 5. Er multipliziert die Temperatur aller drei Stufen mit `1 + Wert / 10`. Bei 0 gelten die Temperaturvorgaben des Modells. Der gemeinsame Faktor erhält das Verhältnis der Stufen. Die Partitur bleibt vorsichtiger als die Musik.

Unter **Erweitert → Kreativität pro Stufe** lassen sich die Werte für Songplan, Partitur und Musik einzeln einstellen. Wenn du danach den Hauptregler bewegst, ersetzt er die drei Temperaturen. Die übrigen Einzelwerte bleiben erhalten.

| Wert | Plan | Partitur | Musik | Grenzen |
| --- | --- | --- | --- | --- |
| Temperatur (`temperature`) | 1 | 0,7 | 1 | 0,05 bis 2 |
| Top-K (`top_k`) | 30 | 30 | 100 | 1 bis 1000 |
| Top-P (`top_p`) | 0,9 | 0,9 | 0,95 | 0,01 bis 1 |
| Wiederholungsstrafe (`penalty`) | 1 | 1,005 | 1,2 | 1 bis 2 |
| Wiederholungsfenster (`window`) | 0 | 100 | 50 | 0 bis 100 |

Geprüft am 2026-12-19 mit der experimentellen Engine, 4-bit, ein Gesangssong mit 45 s: −5, −3, 0, 3 und 5 mit je drei Seeds. Alle 15 Songs wurden vollständig (39,9 bis 45,0 s), hatten eine Partitur und höchstens 4 s mit sehr leisem Ton, bei der Mittelstellung waren es bis zu 3 s. Angehört hat sie noch niemand.

#### Rechenverfahren

Midpoint rechnet je Schritt zweimal, Euler und AB3 einmal. Damit eine Stufe mit jedem Verfahren etwa gleich lange dauert, gehören zu ihr verschiedene Schrittzahlen. Beim Wechsel des Verfahrens bleibt die Stufe erhalten.

| Stufe | Midpoint | Euler | AB3 |
| --- | --- | --- | --- |
| Schnell | 8 | 16 | 15 |
| Standard | 16 | 32 | 31 |
| Hoch | 24 | 48 | 47 |
| Extra hoch | 32 | 64 | 63 |
| Ultra | 100 | 100 | 100 |

Gemessen am 2026-12-19 mit der experimentellen Engine, 4-bit, M5 Pro, ein Gesangssong mit 30 s, je ein Lauf. Verglichen wird mit Midpoint und 100 Schritten. Kleinere Werte bedeuten einen kleineren Unterschied:

| Stufe | Midpoint | Euler | AB3 |
| --- | --- | --- | --- |
| Schnell | 2,6 s, 0,113 | 2,6 s, 0,213 | 2,6 s, 0,120 |
| Standard | 4,9 s, 0,044 | 4,9 s, 0,126 | 4,7 s, 0,045 |
| Extra hoch | 9,9 s, 0,021 | 10,3 s, 0,067 | 9,3 s, 0,018 |
| Ultra | 29,1 s, Bezug | 15,6 s, 0,044 | nicht gemessen |

Die Zeit zählt nur die Klangerzeugung. AB3 liegt gleichauf mit Midpoint, Euler ist bei gleicher Zeit ungenauer. Midpoint bleibt die Vorgabe. Ob ein Unterschied hörbar ist, sagen die Werte nicht.

Beide Engines rechnen gleich: Bei gleichen Token unterscheiden sich die Zwischenergebnisse von Midpoint, Euler und AB3 um weniger als ein Millionstel. Ein Song mit 45 s hatte in beiden Runtimes eine Korrelation von 0,9999 (Midpoint, AB3 mit Überlappung 32), 1,0000 (Euler) und 0,9996 (am Stück).

Am Stück gerechnet dauerte ein Song mit 45 s 6,7 s statt 8,8 s. Er klingt dabei im Detail anders als in Abschnitten, nicht nur an den Übergängen. Eine andere Überlappung ändert dagegen wenig.

Ein weiterer Vergleich mit der experimentellen Engine, 8-bit, M5 Pro mit 64 GB, ein Song mit 179,9 s: 32 Schritte am Stück ergaben dieselbe Partitur wie 16 Schritte in Abschnitten. Das Seitensignal lag bei −30,0 statt −33,3 dB, das Stereobild war also breiter. 100 Schritte in Abschnitten lagen ebenfalls bei −33,3 dB. Das ist **nur ein Song** und sagt nichts über andere.

#### Speicherbedarf am Stück

Gemessen am 2026-12-20 mit der experimentellen Engine auf einem M5 Pro mit 64 GB, je ein Lauf mit einem Instrumental. Angegeben ist der höchste Speicherbedarf des ganzen Prozesses einschließlich WAV-Export. Die Schrittzahl (hier 4) ändert ihn nicht, weil jeder Schritt denselben Speicher wieder benutzt.

| Länge | 4-bit in Abschnitten | 4-bit am Stück | 8-bit in Abschnitten | 8-bit am Stück |
| --- | --- | --- | --- | --- |
| 3 Minuten | 8,7 GiB | 8,6 GiB | 10,4 GiB | 10,3 GiB |
| 10 Minuten | 8,8 GiB | 11,3 GiB | 10,5 GiB | 13,0 GiB |

Die App verlangt für 4-bit mindestens 24 GB und für 8-bit mindestens 32 GB Arbeitsspeicher, mit der experimentellen Engine reichen für 4-bit [16 GB](#macs-mit-16-gb). Für die offizielle Runtime und für NVIDIA-Karten ist der Bedarf am Stück **nicht gemessen**.

#### Wiederverwenden und neue Fassungen

- **Wiederverwenden, Varianten und Songparts umstellen** übernehmen alle Einstellungen. Wer die Partitur entfernt, verliert auch die Gesangsoktave. Bei einer aktiven HQ-Fassung kommt deren Schrittzahl mit, aber nicht **Am Stück rendern**: Das bleibt so, wie es beim Song eingestellt war, damit neue Songs ihre Live-Vorschau behalten.
- **Neue Version → Anderer Stil** lässt die Beschreibung im Songplan weg, weil sie noch den alten Stil beschreibt.
- **HQ** behält das Verfahren des Songs, bietet die dazu passenden Schrittzahlen an und rechnet am Stück.
- **Ab einer Stelle neu** und **Verlängern** rechnen mit den Einstellungen des Originals weiter. Ändern lassen sich nur Stelle und Seed, beim Verlängern auch Länge und Text. Die Einstellungen im Formular haben darauf keinen Einfluss. Nach einer am Stück gerechneten Fassung geht es in Abschnitten weiter: Ihre Zwischenergebnisse und ihr Audio bleiben bis zur gewählten Stelle erhalten.
- **Alte Songs mit CFG auf NVIDIA** öffnen sich weiterhin. Das Formular lässt den alten Wert weg.

#### Nicht angeboten

| Option der Runtime | Grund |
| --- | --- |
| `euler16`, `euler50` | Euler mit 16 oder 50 Schritten. Die Schrittzahl wählt man in der App selbst. |
| `fixed_window` | Startoption des Dienstes, betrifft nur die Größe des ersten Abschnitts der Vorschau |
| `loop_depth` | Startoption, braucht einen Neustart des Dienstes |
| `score_batch` | bestimmt nur, wie oft die entstehende Partitur angezeigt wird |
| `concurrency` | verteilt nur die Arbeit des Dienstes, der Song bleibt gleich |
| Negativ-Prompt | kennt das Modell nicht |

### Neue Fassungen über die Partitur

Unter **Neue Version** füllen beide Aktionen das Formular mit Partitur, Stil, Liedtext und Länge. Dort kannst du auch die ABC-Partitur bearbeiten und anschließend die Aufnahme starten.

| Aktion | Was du änderst | Fokus |
| --- | --- | --- |
| **Anderer Stil** | Stil, Instrumente, Stimme oder Partitur | Stil |
| **Neuer Liedtext** | den Liedtext zur vorhandenen Melodie | Liedtext |

- **Neue Aufnahme:** Das Modell folgt der Partitur, nimmt aber alles neu auf, auch die Begleitung. Der Hinweis steht neben dem Startknopf.
- **Länge und Seed:** Es gilt die geplante Länge des Originals. Der Seed ist wieder zufällig. Beim neuen Liedtext bestimmt das Modell auch die Gesangssprache neu.
- **Verknüpfung:** `params.flash.source_song_id` nennt das Original, wie bei Remixen anderer Engines. Die Details zeigen dessen Titel. Wird das Original gelöscht, bleibt die neue Fassung unverändert nutzbar. Wer die Partitur entfernt oder durch eine Datei ersetzt, löst die Verknüpfung.
- **Nicht angeboten** für Songs ohne Partitur. Instrumentals bekommen keinen neuen Liedtext, weil ihre Partitur keine Gesangsmelodie enthält.
- **••• → Remix aus der Aufnahme** verwendet die WAV-Datei als Vorlage für ACE-Step.
- **••• → Aufnahme mit ACE-Step verlängern** setzt die Aufnahme fort, auch bei Songs der offiziellen Runtime. Flash schreibt 24 Bit, die verlängerte Version hat 16 Bit. Die App wandelt dafür eine Kopie um, mit Dither und ohne ein Sample zu verschieben. Das Original bleibt unverändert.
- **Bedingungen der Vorlage:** Remixe und Verlängerungen mit ACE-Step nennen zusätzlich Modell, Lizenz und Bedingungen des Originals, siehe [Songs aus einer Flash-Aufnahme](#songs-aus-einer-flash-aufnahme).

### Mit dem anderen Modell neu aufnehmen (Labs)

**Einstellungen → Labs → Songs mit dem anderen Modell neu aufnehmen** ist ab Werk aus ([#633](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/633)). Eingeschaltet bieten Songs mit gespeicherter Partitur in ihren Details **Mit YuE2 3B neu aufnehmen** oder **Mit ACE Music v1 Flash neu aufnehmen** an. Beide Modelle lesen denselben ABC-Aufbau mit den Stimmen `Vocal` und `Ins`.

| Richtung | Quelle der Partitur | Grenzen des Ziels |
| --- | --- | --- |
| Flash → YuE2 | `result_meta.flash.score` | 16 KiB, 6 Minuten |
| YuE2 → Flash | `result_meta.planned_score`, sonst `result_meta.abc` | 32 KiB, 10 Minuten |

- **Übernommen** werden Partitur, Liedtext, Stil und Länge. Beschreibung und Stil landen zusammen im Stil. Einstellungen, LoRAs und Seed des ersten Modells bleiben weg. Der Start bleibt beim Nutzer.
- **Länge für Flash:** YuE2 hört an der eingestellten Länge auf, speichert aber die ganze Partitur. Deshalb gilt die Länge der Partitur, nicht die der Aufnahme. Die neue Aufnahme kann also länger sein als das Original. Kann die App die Partitur nicht lesen, nimmt sie die Länge der Aufnahme.
- **YuE2** bekommt `cot: "full"`, also Melodie und Akkorde. Bei Instrumentals wandert die Melodie nach `Ins`, auch wenn der Partitur die Stimme `Vocal` fehlt. Akkorde bleiben erhalten, auch wenn sie in `Ins` stehen.
- **Zu groß oder zu lang:** Die App nennt Größe oder Länge und die Grenze. Sie kürzt nichts.
- **Modell fehlt:** Die App führt zu den Modellen oder Engines. Gibt es das Modell für diesen Computer nicht, steht das da. Die Labs-Engines für Flash zählen hier nicht als eingerichtet.
- **Gesungene Songs von YuE2** haben den Knopf nur, wenn die App ihre geplante Partitur gespeichert hat ([#382](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/382)). Bei älteren Songs fehlt sie. Instrumentals und Songs mit selbst eingefügter Partitur haben ihn immer. Songs aus mehreren Teilen bekommen ihn nicht, weil nur die Partitur des ersten Teils gespeichert ist.
- **Hörprobe** am 26.12.2026 auf einem Mac mit Native MLX 4-bit und YuE2 Q8_0, je Richtung drei kurze Songs mit einem Seed:
  - Die Stimme blieb in beiden Richtungen in der Oktave des Originals.
  - Flash → YuE2 klang mit Akkorden besser als mit `cot: "melody"`. Mit Akkorden klangen alle drei Songs aus, nur mit der Melodie brach einer bei voller Lautstärke ab.
  - YuE2 folgt der Partitur nicht immer bis zum Ende: Ein Jazz-Trio endete nach 39 statt 45 Sekunden.
  - YuE2 → Flash brach mit der Länge der Aufnahme bei zwei von drei Songs mitten im Stück ab. Mit der Länge der Partitur klangen alle drei aus.
- **Verknüpfung:** `params.yue2.source_song_id` nennt das Original, wie `params.flash.source_song_id`. Der Runner bekommt die Angabe nicht. Modell und Bedingungen hinter der Partitur stehen in `params.score_origin`, siehe [Songs nach einer fremden Partitur](#songs-nach-einer-fremden-partitur).
- **Nicht geprüft:** Der Hörvergleich steht aus. Offen sind vor allem die Gesangsoktave, ein sauberes Ende und ob `full` oder `melody` besser klingt.

### Songparts umstellen

**Neue Version → Songparts umstellen** öffnet die Abschnitte der Partitur als Liste. Jeder Abschnitt lässt sich mit Knöpfen nach oben oder unten schieben, wiederholen und entfernen. **Ins Formular übernehmen** füllt das Formular wie eine [neue Fassung über die Partitur](#neue-fassungen-über-die-partitur), mit Verweis auf das Original. Gestartet wird von Hand.

Das Modell nimmt den ganzen Song neu auf. Auch unveränderte Abschnitte klingen danach anders.

- **Partitur:** Die App setzt die Abschnitte mit allen Stimmen neu zusammen. Reicht ein Haltebogen in einen Abschnitt, der nicht mehr folgt, endet der Ton an der Grenze. Beginnt ein Abschnitt noch unter dem Akkord des vorigen, schreibt die App diesen Akkord an seinen Anfang.
- **Prüfung:** Die App liest das Ergebnis erneut. Sie übernimmt es nur, wenn alle Stimmen gleich lang sind und jeder Abschnitt dieselben Noten enthält wie im Original. Sonst lehnt sie die Reihenfolge ab. Das betrifft zum Beispiel ein Vorzeichen, das nur über den Haltebogen in den nächsten Abschnitt reicht, und eigene Partituren, deren Stimmen sich nicht trennen lassen.
- **Länge:** Vorgeschlagen wird die geplante Länge des Originals, verändert um die Dauer der wiederholten und entfernten Abschnitte. Mehr als 600 Sekunden und mehr als 32 KiB Partitur lehnt die App ab.
- **Liedtext:** Er folgt der neuen Reihenfolge, wenn seine Abschnitte wie `[Verse 1]` und `[Final Chorus]` in Art und Reihenfolge zur Partitur passen. Nur Intro, Zwischenspiel und Outro dürfen ohne Text sein. Ein `[Outro]` ohne eigenen Abschnitt in der Partitur gehört zum letzten Abschnitt. Es bleibt am Ende, solange dieser Abschnitt am Ende steht. In allen anderen Fällen bleibt der Text unverändert, und die App sagt das.

Geprüft am 2026-12-19 mit der experimentellen Engine (4-bit) an einem Song: Aus Strophe, Refrain, Outro wurde Refrain, Strophe, Refrain, Outro. Verglichen wurden die Tonklassen der Partitur mit denen im Audio. Alle vier Abschnitte lagen innerhalb von 0,1 s an der geplanten Stelle, die Aufnahme dauerte 110,6 s statt geplanter 111 s. Ein Hörvergleich und weitere Songs fehlen.

### Akkordblatt (Labs)

Labs: Der Schalter **Akkordblatt mit Liedtext** unter **Einstellungen → Labs** ist standardmäßig aus. Eingeschaltet zeigen die Songdetails **Akkordblatt**, wenn der Song eine gespeicherte Partitur hat, die App sie lesen kann und Akkorde darin stehen. Bei anderen Songs fehlt der Knopf. Eine Erkennung aus dem Audio gibt es nicht, der [Versuch](issue-422/README.md) war dafür zu ungenau.

Das Blatt ist einfacher Text mit fester Zeichenbreite: Kopf mit Titel, Tonart, Tempo und Taktart, darunter Akkordzeilen über den Textzeilen. Es zeigt die geplanten Akkorde mit den Namen aus der Partitur. Die Aufnahme kann davon abweichen.

- **Zuordnung:** Die Partitur enthält keinen Liedtext. Die App ordnet die Abschnitte wie beim [Umstellen der Songparts](#songparts-umstellen) der Reihe nach über ihre Namen zu. Innerhalb eines Abschnitts verteilt sie die Takte gleichmäßig und in ganzen Takten auf die Textzeilen und setzt jeden Akkord nach seinem Anteil an der Zeilenlänge. Die Positionen sind deshalb ungefähr. Welche Silbe auf welchem Akkord liegt, weiß die App nicht.
- **Abschnitte ohne Text** wie Intro und Zwischenspiel und alle Teile eines Instrumentals stehen taktweise da, etwa `| C | Am F | G | G |`. Klingt ein Akkord weiter, steht er auch im nächsten Takt. `N.C.` heißt kein Akkord.
- **Passen die Abschnitte nicht zusammen,** verteilt die App nichts. Dann stehen die Akkorde des ganzen Songs taktweise über dem Abschnitt mit demselben Namen oder für sich. Hat der Liedtext gar keine Abschnittsnamen, steht er unter allen Akkorden.
- **Korrigieren und speichern:** Der Text lässt sich frei bearbeiten. Die App speichert Korrekturen nicht, dafür gibt es **Als PDF speichern**. Beim Schließen des Blatts oder der App fragt sie nach, wenn Änderungen noch in keinem PDF stehen. Drucken zählt nicht als Speichern.
- **Fußzeile:** Jede Seite nennt unten die App mit ihrem Logo, das Modell als Quelle der Akkorde und die Seitenzahl. Das gilt für PDF und Druck.
- **Seiten:** Die App bricht sie für PDF und Druck selbst um, mit 46 Zeilen zu 72 Zeichen. Das passt auf A4 und US Letter. Akkordzeile und Textzeile bleiben zusammen, eine Überschrift bleibt bei ihrer ersten Zeile. Zu lange Zeilen bricht sie mitsamt ihren Akkorden um.

Das PDF schreibt das Backend mit [krilla](https://github.com/LaurenzV/krilla) im Format A4, mit durchsuchbarem Text (`src-tauri/src/exports/sheet.rs`). Die Schrift kommt vom System: Menlo, Consolas, DejaVu Sans Mono oder eine andere mit fester Breite. Fehlen darin Zeichen, etwa für Japanisch oder Chinesisch, nimmt die App dafür die Schrift, die am meisten davon enthält. Farbige Emojis fehlen im PDF.

`window.print()` öffnet den Druckdialog des Systems. Unter macOS leitet Tauri den Aufruf an WebKit weiter. Dafür braucht das Fenster die Freigabe `core:webview:allow-print` und die App in der Sandbox das Recht `com.apple.security.print`. Unter Windows druckt WebView2, unter Linux WebKitGTK.

Der PDF-Export ist am 2026-12-26 unter macOS 26.6 geprüft, auch mit Japanisch, Chinesisch, Kyrillisch, Hebräisch und Hindi. Gedruckt wurde am selben Tag mit der Browser-Vorschau: ein zweiseitiges Blatt in einem WKWebView unter macOS 26.6 mit denselben Druckaufrufen wie in Tauri auf A4 und Letter und in Chromium auf A4. Nicht geprüft sind der Druckdialog der gebauten App, Windows, Linux und ältere macOS-Versionen.

### Notenblatt (Labs)

Labs: Der Schalter **Notenblatt mit Gesangsstimme** unter **Einstellungen → Labs** ist standardmäßig aus und unabhängig vom Akkordblatt. Eingeschaltet zeigen die Songdetails **Notenblatt**, wenn in der gespeicherten Partitur jemand singt. Es zeigt die Gesangsstimme mit Tonhöhen und Tonlängen, darüber die Akkorde und die Namen der Abschnitte. Bei Instrumentals fehlt der Knopf.

Die Noten sind geplant, nicht aus dem Audio erkannt. Der Gesang in der Aufnahme kann davon abweichen.

- **Kein Liedtext unter den Noten:** Die Partitur sagt nicht, welche Silbe auf welchem Ton liegt. Eine geratene Verteilung sähe genau aus und wäre oft falsch. Den Text zeigt das [Akkordblatt](#akkordblatt-labs).
- **Oktave:** Das Modell schreibt den Gesang eine Oktave höher, als er klingt. Tiefe Stimmen stehen deshalb im Violinschlüssel mit einer kleinen 8 darunter. Hohe Stimmen setzt die App eine Oktave tiefer in den normalen Violinschlüssel. Beides klingt so wie im [MIDI-Export](#partitur-als-midi).
- **Schreibweise:** Vorzeichen folgen der Tonart. Ob ein Ton Dis oder Es heißt, übernimmt die App aus der Partitur.
- **Takte:** Töne werden an Taktstrichen und Akkordwechseln geteilt und mit Haltebögen verbunden. In einer Zeile stehen vier Takte, bei vielen Noten zwei oder einer.
- **Triolen** kann die App nicht setzen. Kommt in der Gesangsstimme eine Länge vor, die sich nicht aus Noten, Punkten und Haltebögen ergibt, fehlt der Knopf.
- **Bearbeiten** geht nicht. Ändern lässt sich die Partitur selbst vor dem Rechnen eines Songs.

### Beide Blätter für YuE2

YuE2 3B plant seine Songs ebenfalls als Partitur, in derselben Schreibweise wie Flash. Deshalb gibt es Akkordblatt und Notenblatt mit denselben Labs-Schaltern auch dort. Die Fußzeile nennt das Modell, von dem die Partitur stammt. Folgt ein Song der [Partitur des anderen Modells](#mit-dem-anderen-modell-neu-aufnehmen-labs), steht dort also das andere.

- **Quelle:** `yue-synth` schreibt die geplante Partitur mit `--score`, die App speichert sie als `result_meta.planned_score`. Eine selbst vorgegebene Partitur und die von Instrumentals stehen wie bisher in `result_meta.abc`.
- **Neue Songs:** Bei gesungenen Songs ohne eigene Partitur hat die App den Plan früher nicht gespeichert. Dort fehlen die Knöpfe.
- **Planung:** Bei „melody“ können Akkorde fehlen, dann gibt es kein Akkordblatt. Bei „off“ entsteht keine Partitur.
- **Wiederverwenden:** Die geplante Partitur wandert nicht ins Formular. Ein neuer Song plant seine Melodie wie bisher selbst.
- **Nicht möglich:** Partituren, die mitten im Song Takt oder Tonart wechseln, kann die App nicht lesen. Songs aus mehreren zusammengesetzten Teilen haben keine gemeinsame Partitur.

Geprüft am 2026-12-26 mit den zehn Cover-Partituren aus dem Quellstand `e646d52` von yue2.cpp: sieben ergeben ein Notenblatt, drei wechseln Takt oder Tonart. Am 2026-12-27 kam ein echter Lauf in der App dazu (YuE2 3B BF16, macOS, 40 Sekunden, Seed 646): Die Partitur war gespeichert, beide Blätter ließen sich öffnen. Der Gesang steht darin zwischen A4 und A5. Ob YuE2 ihn wie Flash eine Oktave höher schreibt, als er klingt, ist noch nicht nachgehört.

### Notensatz

Den Notensatz zeichnet [abcjs](https://github.com/paulrosen/abcjs) in der Webansicht. Die App lädt es erst beim Öffnen eines Notenblatts. Vorschau, Druck und PDF nutzen dieselben gezeichneten Formen, das Backend setzt sie als Vektoren ins PDF (`src-tauri/src/exports/staff.rs`). Fußzeile, Seitenformat und Schrift sind dieselben wie beim Akkordblatt.

Geprüft ist eine dreiseitige Beispielpartitur am 2026-12-26 unter macOS 26.6: das PDF mit den Exportmodulen der App, der Druck mit der Browser-Vorschau in WebKit auf A4 und Letter und in Chromium auf A4. Nicht geprüft sind echte Flash-Songs, die gebaute App, Windows, Linux und ältere macOS-Versionen.

### Songs neu rechnen

Unter **HQ** in der Songzeile wählst du eine noch fehlende Qualitätsstufe. Während die App sie berechnet, bleibt der Song abspielbar. Den Fortschritt siehst du direkt am Song. Alle Stufen gehören zum selben Bibliothekseintrag.

- Nach dem Rechnen ist die Fassung mit den meisten Schritten aktiv. Sobald mehrere Stufen fertig sind, kannst du in den Songdetails am Regler **Qualität** zwischen ihnen wechseln. Ziehe den Regler und lass ihn los oder nutze die Pfeiltasten. Die Auswahl gilt für Wiedergabe, Audioexport, Stems und weitere Bearbeitung.
- **Gleiche Musik:** Die Musik eines Songs steht in seinen Musik-Token. Die experimentelle Engine nimmt sie aus den Zwischenergebnissen und rechnet nur den Klang neu. Das gilt auch für Songs aus älteren Versionen und für Songs, die beim Schreiben unterbrochen waren. Die offizielle Runtime kann das nicht und schreibt die Musik noch einmal aus dem Seed. Sind die Zwischenergebnisse gelöscht, macht die experimentelle Engine es ebenso.
- **Prüfung:** In jedem Fall vergleicht die App danach Musik-Token, Plan, Partitur und Länge mit dem Original. Weicht etwas ab, verwirft sie das Ergebnis und der Song bleibt, wie er ist. Den Fingerabdruck der Token speichert sie seit 0.6.0 in `result_meta.flash.music`. Bei älteren Songs liest sie ihn aus den Zwischenergebnissen. Fehlen auch die, lehnt sie HQ ab, weil niemand die Gleichheit prüfen kann.
- **Klang:** Noten, Gesang und Aufbau bleiben gleich, der Klang nicht nur in der Qualität. Neue Songs entstehen in Abschnitten und HQ am Stück, deshalb unterscheiden sich [Details und Stereobreite](#rechenverfahren).
- **Nicht angeboten** für Entwürfe und für Songs, die ab einer Zeitposition neu erzeugt wurden.
- **Am Stück:** HQ rechnet jede Stufe in einem Durchgang über den ganzen Song. Eine Live-Vorschau braucht es nicht, der Song ist ja schon da. Neue Songs entstehen weiter in Abschnitten. `result_meta.flash.streaming` hält für jede Fassung fest, wie sie gerechnet wurde. HQ-Fassungen von früher bleiben unverändert.
- **Fortschritt:** Bis zum Ende gibt es kein fertiges Audio, deshalb zählt die App die geschriebene Musik und dann die Rechenschritte. Prozent und Restzeit sind geschätzt. Die offizielle Runtime 0.3.2 meldet für Flash keine Rechenschritte. Dort bleibt die Prozentzahl während der Klangberechnung stehen, und statt der Restzeit siehst du die Phase mit laufender Uhr.
- **Abbrechen:** Die experimentelle Engine hält nach dem laufenden Rechenschritt an. Gemessen auf dem M5 Pro: 0,3 s bei einem Song mit 44 s, 6,8 s bei einem mit 10 Minuten. Die offizielle Runtime prüft einen Abbruch erst nach dem ganzen Durchgang. Bestätigt eine Engine das Ende nicht innerhalb von 10 s, beendet die App ihren Dienst und startet ihn für den nächsten Song neu. Die Zwischenergebnisse des abgebrochenen Laufs bleiben dann liegen, bis du sie in den Einstellungen löschst.
- **Zu wenig Speicher:** Lange Songs brauchen am Stück [mehr Speicher](#speicherbedarf-am-stück). Reicht er nicht, meldet die App den Fehler, und der Song bleibt, wie er ist. Sie wechselt nicht von selbst zu Abschnitten.
- **Voraussetzung** sind die Modelldateien und die Version der Runtime, mit der der Song entstanden ist. Die experimentelle Engine braucht außerdem das Paket ab 0.6.0. Ist es älter, nennt die App das Update unter **Einstellungen → Engines**.
- **Verfahren:** Jede Fassung nutzt das [Rechenverfahren](#rechenverfahren) des Songs.
- **Ultra** rechnet 100 Schritte. Gemessen unter den Bedingungen der Tabelle oben: 129,2 s für den Gesangssong und 99,1 s für das Instrumental, also rund dreimal so lange wie Standard. Damals rechnete HQ noch in Abschnitten. Auf der Skala oben ändert sich ab Extra hoch nur noch wenig.
- **Löschen** legt den Song mit allen Fassungen in den Papierkorb. Erst das endgültige Löschen dort entfernt ihre Dateien.

Die Fassungen stehen in der Tabelle `song_renditions` (Datenbankversion 4). Ältere App-Versionen öffnen eine so aktualisierte Bibliothek nicht mehr. Die App legt vor der Umstellung eine Sicherung an.

### Songs verlängern

Unter **Neue Version → Verlängern** wählst du die neue Gesamtlänge und kannst bei Songs mit Gesang am Ende Text ergänzen. Vorgeschlagen sind 30 s mehr, möglich sind mindestens 10 s mehr und höchstens 600 s insgesamt. **Song verlängern** startet die Berechnung.

- **Neue Version:** Das Original bleibt unverändert, die Verlängerung erscheint als verknüpfte Version. **Neuer Versuch mit neuem Seed** startet sie mit denselben Angaben noch einmal, solange das Original und seine Zwischenergebnisse noch da sind.
- **Letzte Sekunden neu:** Die App setzt 10 s vor dem Ende an, bei Songs unter 20 s in der Mitte. Ab dort ist alles neu, auch der alte Schluss.
- **Ergebnis schwankt:** Im Hörvergleich mit vier Songs fand der Maintainer manche Verlängerungen besser als andere. Ein zweiter Versuch kann sich lohnen.
- **Länge ist ein Ziel:** Die neuen Songs endeten in den Messungen unten bis zu 5,5 s früher.
- **Nur experimentelle Engine:** Der offizielle Dienst kann nicht über das Ende hinaus schreiben. Für seine Songs erscheint die Funktion nicht, und die App lehnt sie auch im Backend ab. Sie wechselt die Engine nicht von selbst. Die Zwischenergebnisse des Songs müssen noch da sein.

Die Verlängerung nutzt die Retake-Adresse des lokalen Dienstes mit einem zusätzlichen Feld:

```json
{"seconds": 49.9, "seed": 77, "extend": {"duration": 90, "lyrics": "Text des ganzen Songs"}}
```

`seconds` ist die Stelle, ab der neu geschrieben wird, `duration` die neue Gesamtlänge. `lyrics` ist optional. Die Engine trägt die neue Länge in den Plan ein, schneidet die Partitur an derselben Stelle und lässt das Modell erst die Partitur und dann die Musik weiterschreiben.

- **Eigene Partituren:** Eine oder mehrere Stimmen, Windows-Zeilenenden und Wechsel von Takt oder Tempo auf eigenen Zeilen werden richtig geschnitten. Fehlen Takt oder Tempo, oder enthält die Partitur Wiederholungen oder Wechsel mitten in einer Zeile, lässt sich die Stelle nicht berechnen. Das Modell schreibt dann nur die Musik weiter, und die neue Version hat keine Partitur.
- **Kein neuer Teil:** Beendet das Modell den Song, bevor er länger ist als das Original, bricht die Engine mit einer Meldung ab. Dasselbe gilt für einen Retake, der gar keine neue Musik enthält.

Gemessen am 2026-12-19 mit 4-bit auf einem M5 Pro: zwei Songs mit Gesang (Pop, Rock) und zwei Instrumentals (Lo-Fi, Klavier mit Streichern), je rund 60 s lang, Ziel 90 s.

| Versuch | Ergebnis |
| --- | --- |
| Nur die erlaubte Länge erhöhen, ab dem Ende oder 10 s davor | **Keine Verlängerung** in allen 8 Läufen. Der Song endet wieder bei rund 60 s, wie in Plan und Partitur vorgesehen. |
| Länge und Partitur ergänzen, ab dem Ende | 89 bis 90 s in allen 4 Läufen. Der alte Ausklang bleibt als Loch im Song: 0,5 bis 1,5 s Stille, beim ausgeblendeten Klavierstück rund 6 s. |
| Länge und Partitur ergänzen, ab 10 s vor dem Ende | 85 bis 90 s in allen 12 Läufen (je Song drei Seeds), ohne Stille am Übergang |
| Wie zuvor, Gesang ohne neuen Text | 85 s in einem Lauf |
| Verlängerte Songs noch einmal verlängern, Ziel 120 s | 114,6 s (Pop) und 115,0 s (Klavier) |
| Pausieren, Engine neu starten, fortsetzen | Vollständiger Song in beiden Läufen. Eine Pause während der Klangerzeugung ändert nichts, eine Pause während des Schreibens ergibt wie sonst auch einen anderen Song. |
| Eigene Partitur mit einer Stimme und Windows-Zeilenenden, Ziel 79 s | 78,6 s statt vorher 49,3 s |
| Eigene Partitur mit Wiederholungen, Ziel 84 s | 83,4 s statt vorher 54,2 s, neue Version ohne Partitur |
| 8-bit, Pop, Ziel 89 s | 88,8 s in einem Lauf |

- **Behaltener Anfang:** Token und rohe Samples sind in allen Läufen identisch. Die WAV-Datei wird als Ganzes auf −16 LUFS gebracht. Ihr Anfang war nach dem Verlängern deshalb bis zu 1,3 dB leiser oder 0,4 dB lauter als vorher (8 Läufe).
- **Übergang** ab 10 s vor dem Ende: Die ersten 3 s danach sind 0,4 bis 5,0 dB leiser als die letzten 3 s davor. Einen auffälligen Sprung zwischen den Samples gab es nicht. Wie beim Retake blendet das alte Ende bis zu 10 s lang in die neue Musik über.
- **Tempo** ab 10 s vor dem Ende: höchstens 1 % Abweichung zwischen altem und neuem Teil. Ob der Takt ohne Versatz weiterläuft, ließ sich nicht sicher messen.
- **Nicht angehört** sind mehrfach verlängerte und pausierte Songs, Verlängerungen eigener Partituren und 8-bit.

## Schutz der lokalen Schnittstelle

- Der Dienst lauscht nur auf `127.0.0.1` und einem freien Port, den die App bei jedem Start neu wählt.
- Vor jeder Eingabe prüft die App Identität, Version und Datenordner des Dienstes. Antwortet ein fremdes Programm, erhält es keine Songdaten und läuft weiter.
- Beide Dienste weisen Anfragen fremder Webseiten ab. Die experimentelle Engine beantwortet nur Anfragen an ihre genaue lokale Adresse ohne Browserherkunft.
- Die Oberfläche spricht nur über Tauri mit Rust. Adresse und Port des Dienstes bekommt sie nicht.

### MCP und Handyzugriff

Beide Wege steuern die laufende Desktop-App und reihen Songs in ihre Warteschlange ein. Gerechnet wird weiter nur auf diesem Rechner. Adresse und Port des Flash-Dienstes geben sie nicht weiter.

- **Schutz:** MCP ist standardmäßig aus und nur für diesen Rechner eingestellt, der Handyzugriff ist standardmäßig aus. MCP verlangt einen Zugangsschlüssel und im lokalen Netzwerk TLS. Das Handy braucht die Kopplung und HTTPS.
- **Lizenz:** Zustimmen kannst du nur im Dialog der Desktop-App. Ohne gespeicherte Zustimmung lehnt die App jeden Auftrag, jede Modellauswahl und jeden Download über MCP oder Handy ab und verweist auf den Rechner. Die Flash-Runtime lässt sich nur in der Desktop-App installieren.
- **MCP:** `generate_music` nimmt im Feld `flash` dieselben Optionen an wie das Songformular, mit denselben Prüfungen. Fertige Songs rechnet `rerender_song` in einer anderen Stufe neu. Beispiele stehen unter [Flash über MCP](mcp.md#ace-music-v1-flash) und [Song hochrechnen und mastern](mcp.md#song-hochrechnen-und-mastern).
- **Handy:** Das Formular bietet Beschreibung, Stil, Songtext oder Instrumental, Länge, Varianten und Seed. Alles Weitere entscheidet das Modell.

**Warum das zur Lizenz passt:** Ein „Hosted Service“ ist nach Abschnitt 1.8, das Modell anderen per API, Website, App oder auf anderem Weg aus der Ferne bereitzustellen. Hier steuerst du deine eigene App auf deinem eigenen Rechner. So lesen wir die Lizenz. Eine ausdrückliche Aussage von ACE Music zu MCP und Handyzugriff liegt diesem Dokument nicht zugrunde. Der Projektinhaber bestätigt den Umfang der Freigabe [vor dem Release](ace-music-flash-release.md#vor-der-veröffentlichung).

**Gib den Zugang nicht an andere weiter.** Flash anderen als Dienst anzubieten, braucht nach Abschnitt 4.3 eine eigene Lizenz von ACE Music. Die App zeigt diesen Hinweis bei gewähltem Flash neben dem Schalter für den Handyzugriff und beim MCP-Zugriff über das lokale Netzwerk.

## Lizenz und Umfang der Freigabe

Vier Rechtsbereiche bleiben getrennt:

1. Der Integrationscode steht unter der MIT-Lizenz dieses Projekts.
2. Der Dienst `acemusic` steht unter Apache-2.0.
3. Gewichte, Modellkonfiguration und Ableitungen stehen unter der ACE Music v1 Flash Community License.
4. Python-Pakete und uv behalten ihre eigenen Lizenzen.

ACE Music hat dem Projektinhaber schriftlich erlaubt, Flash nach Abschnitt 4.3 in dieser kostenlosen Open-Source-Desktop-App als optionale lokale Engine für macOS, Windows und Linux anzubieten. Sie schreibt keine bestimmte Runtime vor und setzt die Kennzeichnung nach Abschnitt 3 voraus. Der Nachweis ist beim Projektinhaber archiviert und liegt nicht im Repository.

Die Erlaubnis gilt für dieses Projekt. Sie gilt nicht automatisch für Forks, andere Apps, kommerzielle Ausgaben oder Plugins. Vor diesen Änderungen muss der Projektinhaber erneut mit ACE Music sprechen:

- kostenpflichtige Funktionen
- gehostete Generierung für andere (Abschnitt 4.3)
- eigene Verteilung der Gewichte, auch in umgewandelter Form

### Hinweise für Nutzer und Betreiber

- Lokale kommerzielle Nutzung ist unter den Lizenzbedingungen erlaubt. ACE Music beansprucht keine Rechte an den Ergebnissen. Exklusivität, Urheberrechtsschutz oder Rechtefreiheit sind nicht zugesichert.
- **Umsatzgrenze nach Abschnitt 4.2:** Maßgeblich ist der Bruttogesamtumsatz aller Quellen der letzten zwölf Monate, einschließlich verbundener Unternehmen. Übersteigt er erstmals 500.000 USD, ist binnen 30 Tagen eine schriftliche Meldung an support@acemusic.ai nötig. Laufende Nutzungen dürfen 90 Tage weitergehen, danach ist eine separate Lizenz nötig.
- Auch der Umsatz von Geschäftskunden kann zählen, wenn du das Modell für sie betreibst oder ihnen eine Kopie gibst. Wer nur fertige Ergebnisse liefert, löst diese Zurechnung nicht aus. Maßgeblich ist der Originaltext.
- Ergebnisse dürfen nach Abschnitt 5.3 keine anderen KI-Modelle trainieren oder verbessern. Die Ausnahmen stehen im Originaltext. Songs aus der Bibliothek kannst du in einen [Trainingsdatensatz](lora-training/datensaetze.md) aufnehmen. Die App merkt sich dabei ihre Herkunft und gibt einen Datensatz mit Flash-Aufnahmen oder darauf beruhenden Songs nur für das Training von Flash frei.
- Was die Lizenz für eigene LoRAs und Songs damit sagt, steht unter [Eigene LoRAs](ace-music-flash-lora.md#was-die-lizenz-dazu-sagt).
- Die App fragt keinen Umsatz ab und sendet keine Zustimmung.

Veröffentlichte Modellversionen behalten nach Abschnitt 11 ihren Lizenzstand. Ändert sich der Lizenztext oder die Modellrevision in einer neuen App-Version, fragt die App erneut. Einen Online-Abgleich beim Start gibt es nicht.

### Songs aus einer Flash-Aufnahme

Eine Verlängerung mit ACE-Step enthält die Flash-Aufnahme, ein Remix beruht auf ihr. Solche Songs zeigen deshalb neben den Bedingungen von ACE-Step auch die der Vorlage, mit dem Hinweis, sie ebenfalls zu beachten: Modell mit Link auf ACE Music, Lizenz, Bedingungen und Quellen. Dieselbe Regel gilt für Vorlagen aller anderen Modelle. Für Vorlagen von ACE-Step selbst kommt nichts hinzu, weil dessen Bedingungen schon am Song stehen.

- **Gespeichert** wird die Herkunft beim Einreihen in `params.remix.origin`: Engine, Modellauswahl und die am Original gespeicherten Bedingungen mit ihren Quellen. Titel, Texte und Pfade des Originals gehören nicht dazu. Die Angabe bleibt erhalten, wenn das Original gelöscht, der Auftrag wiederholt oder das Ergebnis weiterverarbeitet wird.
- **Zugeordnet** wird sie der Aufnahme, die der Auftrag verwendet. Das Backend ermittelt sie aus dem Quellsong oder aus einem vorhandenen Song mit derselben gespeicherten Aufnahme. Angaben von Clients, etwa über MCP, übernimmt es nicht.
- **Ältere Songs** ohne diese Angabe ergänzt die App beim Lesen über `params.remix.source_song_id`, solange das Original noch in der Bibliothek ist. Danach bleibt der allgemeine Hinweis auf die verwendete Aufnahme.
- **Importierte Aufnahmen** und ausgewählte WAV-Dateien bekommen keine Modellangabe. Das gilt auch für einen exportierten Flash-Song, den du wieder als Datei auswählst: Die App erkennt ihn nur, wenn ein vorhandener Song genau diese Datei schon verwendet.

### Songs nach einer fremden Partitur

Folgt ein Song der Partitur eines Songs von einem anderen Modell, zeigt er unter **Partitur** auch dessen Modell, Lizenz und Bedingungen. Das Backend speichert sie beim Einreihen in `params.score_origin`. Angaben von Clients übernimmt es nicht. Ein weiterer Song desselben Modells mit dieser Partitur erbt die Angabe, ein ACE-Step-Remix nennt sie zusätzlich zur Aufnahme. Ist das Original gelöscht, liefert ein anderer Song mit derselben Verknüpfung die Angabe.

**Training:** Die Flash-Lizenz zählt Partituren zu den Ergebnissen (1.7) und lässt mit Ergebnissen nur Flash trainieren (5.3). Ein YuE2-Song nach einer Flash-Partitur darf deshalb in der App ebenfalls nur Flash trainieren.

## macOS-Release-Pakete

Die Release-Pakete laufen in der App-Sandbox. macOS startet dort keine nachträglich geladenen Programme. Für Apple Silicon gibt es deshalb zwei signierte Enginepakete, gebaut mit demselben Schalter:

```sh
MUSIC_GENERATOR_FLASH=1 npm run bundle
MUSIC_GENERATOR_FLASH=1 node scripts/desktop/verify-bundle.mjs
```

| Paket | Inhalt |
| --- | --- |
| `flash-runtime` | offizielle Runtime (empfohlen). Download 229 MB, installiert 742 MB. |
| `flash-mlx` | [experimentelle Engine](#experimentelle-engine-ohne-python). Download 14 MB, installiert 50 MB. |

Die CI setzt den Schalter für Apple Silicon in Pull Requests, Vorschauversionen und Releases. Die native Engine braucht ein SDK ab macOS 26.2. `MUSIC_GENERATOR_MLX_XCODE` nennt dafür ein zweites Xcode. Es gilt auch für den [Trainer für ACE-Step](lora-training/ace-step-mlx.md), die übrigen Engines behalten den Standard.

### Offizielle Runtime als Paket

`scripts/desktop/prepare-flash-runtime.mjs` baut das Paket aus den Quellen in `scripts/desktop/flash-runtime/sources.json`. Jede Datei hat eine feste Prüfsumme, die Python-Pakete kommen aus der `uv.lock` des Herstellers.

| Teil | Aufgabe |
| --- | --- |
| `flash-service` | Dienst `acemusic` aus dem unveränderten Quelltext des Herstellers, als Bibliothek gebunden |
| `flash-python` | startet CPython 3.13 mit der Umgebung aus `python/` |
| `python/macos26/` | MLX für macOS 26.2 und neuer. Ältere Systeme nutzen den Build für macOS 14. |
| `licenses/` | Lizenztexte, dazu die Quellen und Buildskripte von libsndfile und aller darin enthaltenen Bibliotheken |

Beide Programme laufen im signierten Hilfsprogramm `music-engine-supervisor` der App. Der Dienst startet Python über `ACEMUSIC_PYTHON`. Das zeigt auf dasselbe Hilfsprogramm, und `MUSIC_PYTHON_PLUGIN` nennt ihm `flash-python`. Die Berechtigungen der App und des Hilfsprogramms sind unverändert.

Abweichungen von der Installation des Herstellers:

- Der Dienst ist selbst gebaut, nicht das fertige Programm des Herstellers.
- `datasets`, `mlx-audio`, `opencv-python`, `pandas`, `pyarrow` und `sounddevice` fehlen samt ihren eigenen Abhängigkeiten. Die Engine lädt sie nicht, und einige enthalten FFmpeg oder andere Bibliotheken mit eigenen Pflichten.
- `scipy.odr` fehlt. Nur dieser Teil braucht die Fortran-Bibliothek unter GPL mit Ausnahme.

`verify-bundle.mjs` startet beide Pakete in der App-Sandbox. Auf einem Mac mit aktivem Gatekeeper scheitert dieser Schritt bei lokalen Builds: macOS lädt ad hoc signierte Bibliotheken nicht, wenn eine App in der Sandbox sie ausgepackt hat.

Die App bietet die Runtime an, sobald ihre Version das Enginepaket enthält. Die Zustimmung zur Lizenz kommt weiterhin vor dem Download. Fehlt das Paket, meldet die App das vorher und lädt nichts. Eine selbst gebaute Version ohne Enginepakete nutzt den oben beschriebenen Weg.

### Song aus einem signierten Paket

Diesen Test macht eine Person, die der Lizenz selbst zustimmt:

1. Die signierte App der CI installieren und öffnen.
2. **Einstellungen → Engines → ACE Music v1 Flash → Installieren** wählen, die Lizenz lesen und zustimmen. In derselben Tabelle **MLX · ACE Music v1 Flash · Native MLX** installieren.
3. In der Modellauswahl **ACE Music v1 Flash** mit MLX 4-bit laden und einen kurzen Song erzeugen. Beide Engines nutzen dieselben Modelldateien.
4. Mit **ACE Music v1 Flash · Native MLX** denselben Song erzeugen.
5. Den Modellordner auf ein externes Laufwerk legen, in der App neu wählen und je einen weiteren Song erzeugen. Das prüft die Ordnerfreigabe für die Python-Prozesse.
6. Bei einem Fehler `logs/flash.log` oder `logs/flash-mlx.log` ansehen.

## Typische Fehler

| Meldung oder Symptom | Vorgehen |
| --- | --- |
| Zustimmung fehlt oder ist ungültig | Modellauswahl in der Desktop-App öffnen und die Lizenz erneut prüfen. Über MCP und Handy geht das nicht. |
| Runtime ließ sich nicht einrichten | `logs/flash-setup.log` ansehen, dann erneut installieren. Geladene Dateien werden weiterverwendet. |
| Dateipfad ist für Windows zu lang | [Kurzer Ordner unter Windows](#kurzer-ordner-unter-windows) lesen. Als Ausweg in einer PowerShell als Administrator `Set-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem" -Name LongPathsEnabled -Value 1` ausführen, Windows neu starten und erneut installieren. Ob das in jedem Fall reicht, ist nicht geprüft. |
| Windows hat eine Verknüpfung gesperrt (`os error 448`) | Music Generator beenden, über das Startmenü neu öffnen und erneut installieren. Hintergrund in der [Installationsanleitung](desktop.md#start). |
| Dateien fehlen oder sind verändert | Runtime unter **Einstellungen → Engines** reparieren. |
| Anderes Programm hat geantwortet | Erneut versuchen. Die App wählt einen neuen Port. |
| Zu wenig Grafikspeicher | Andere Programme schließen, kleinere Variante oder kürzeren Song wählen. |
| Song wurde nicht bestätigt | Bewusst wiederholen. Die App sendet ihn nicht von selbst ein zweites Mal. |
| **Ab einer Stelle neu** fehlt unter **Neue Version** | Die Zwischenergebnisse wurden gelöscht oder gehören zu einer anderen Modellrevision. Hat der Song auch keine Partitur, nennt **Neue Version** diesen Grund. |
| Song lässt sich nur mit derselben LoRA fortsetzen | LoRA und Stärke des Originals verwenden. Fehlt sie, die LoRA erneut hinzufügen. |
| Start mit LoRA schlägt fehl | Denselben Song ohne LoRA testen. Läuft er, ist die LoRA beschädigt. |
| **Verlängern** fehlt unter **Neue Version** | Der Song stammt von der offiziellen Runtime, ist ein Entwurf, seine Zwischenergebnisse fehlen oder er ist schon fast 600 s lang. |
| NVIDIA-Varianten rechnen ohne CFG | Der Auftrag enthält einen anderen CFG-Wert als 1. Song neu aus dem Formular starten, dort fehlt der Regler. |
| Modell hat den Song sofort beendet | Am Original noch einmal starten. Der neue Versuch bekommt einen neuen Seed. |

## Tests

Für eine Runde im Browser reicht `npx vite --port 1421` im Projektordner. Öffne [das Studio](http://localhost:1421/#/studio). Die sechs mit „Demo ·“ markierten Flash-Songs, das Hörbeispiel und der Fortschritt sind simuliert. Ein Neuladen setzt die Beispiele zurück. Die Vorschau zeigt die Lizenz, kann keine Zustimmung speichern und startet keine Modelle.

```sh
npm run build && npm test && npm run test:desktop
cargo test --manifest-path src-tauri/Cargo.toml --locked
```

Die Tests laden keine Gewichte und stimmen keiner echten Lizenz zu. Die Zustimmung in Tests betrifft nur temporäre Testordner ohne echten Download.

Der Vertragstest braucht ein Startskript für `acemusic` 0.3.2 mit der synthetischen Testumgebung aus dem Herstellerrepository:

```sh
cargo build --manifest-path src-tauri/Cargo.toml
FLASH_CONTRACT_PROGRAM=/pfad/zum/startskript \
MUSIC_ENGINE_QA_SUPERVISOR="$PWD/src-tauri/target/debug/music-generator" \
cargo test --manifest-path src-tauri/Cargo.toml --lib official_service_contract -- --ignored --nocapture
```

Der Test mit dem echten Modell lädt rund 11 GB. Er bricht ab, wenn im Testordner keine Zustimmung gespeichert ist. Diese entsteht nur im Lizenzdialog: Dafür die App einmal mit `MUSIC_GENERATOR_DEV_DATA_DIR=<Testordner>/data` starten.

```sh
FLASH_QA_ROOT=/pfad/zum/testordner \
FLASH_QA_VARIANT=ace-music-flash-mlx-4bit \
FLASH_QA_REQUEST='{"style":"warm indie pop","instrumental":true,"duration":30,"seed":42,"keep_caption":true}' \
MUSIC_ENGINE_QA_SUPERVISOR="$PWD/src-tauri/target/debug/music-generator" \
cargo test --manifest-path src-tauri/Cargo.toml --lib a_song_from_the_real_model -- --ignored --nocapture
```

Ein zweiter Test rechnet einen fertigen Song dieses Testordners in einer anderen Stufe. Die App darf dabei nicht laufen:

```sh
FLASH_QA_ROOT=/pfad/zum/testordner \
FLASH_QA_SONG=<Song-ID> \
FLASH_QA_STEPS=100 \
MUSIC_ENGINE_QA_SUPERVISOR="$PWD/src-tauri/target/debug/music-generator" \
cargo test --manifest-path src-tauri/Cargo.toml --lib a_finished_song_gets_another_quality -- --ignored --nocapture
```

### Manueller Test je Plattform

Voraussetzung ist eine Person, die die Lizenz selbst liest und ihr selbst zustimmt. Verwende ein frisches Benutzerkonto oder einen leeren Datenordner.

1. App starten und einen Song mit ACE-Step erzeugen. Im Datenordner darf kein Ordner `flash` mit Runtime entstehen und kein Prozess `acemusic` laufen.
2. Flash wählen und im Lizenzdialog **Abbrechen**. Es darf kein Download starten.
3. Erneut wählen, zustimmen und installieren. Den Download einmal abbrechen und fortsetzen.
4. Internetverbindung trennen und die App neu starten.
5. Einen Song mit Gesang und ein Instrumental erzeugen. Dabei vorhören, pausieren, fortsetzen und einmal mit Entwurf stoppen.
6. Während der Erzeugung die Bindung prüfen. Nur `127.0.0.1` darf erscheinen:

   | System | Befehl |
   | --- | --- |
   | macOS | `lsof -nP -iTCP -sTCP:LISTEN \| grep -i acemusic` |
   | Linux | `ss -ltnp \| grep -i acemusic` |
   | Windows (PowerShell) | `Get-NetTCPConnection -State Listen -OwningProcess (Get-Process acemusic).Id` |

7. Zwei Varianten erzeugen und die Seeds in den Songdetails vergleichen.
8. App während einer Erzeugung beenden und neu starten. Der Song darf nur einmal in der Bibliothek erscheinen.
9. Einen Song über **HQ** in einer anderen Stufe neu rechnen und am Regler **Qualität** mit Maus und Pfeiltasten zwischen den Fassungen wechseln.
10. Einen Song der experimentellen Engine verlängern, das Ergebnis mit neuem Seed wiederholen und die verlängerte Version noch einmal verlängern. Das Original bleibt gleich. Bei einem Song der offiziellen Runtime darf **Neue Version** die Option **Verlängern** nicht anbieten.
11. Unter **Neue Version** zuerst **Anderer Stil** und dann beim Original **Neuer Liedtext** ausprobieren. Beide Male die Partitur im Formular prüfen und die Aufnahme starten. Das Original bleibt gleich. Nach dem Löschen des Originals bleiben die neuen Fassungen abspielbar.
12. Songparts umstellen: einen Refrain wiederholen und einen anderen Abschnitt entfernen. Liedtext und Länge im Formular prüfen, den Song starten und den Aufbau nachhören.
13. Ergebnis abspielen, exportieren, in Stems trennen und im Mixer öffnen.
14. Im Downloadmenü **MIDI · Partitur** wählen, die Datei speichern und in einer DAW öffnen. Gesang, Instrumentalmelodie und Akkorde klingen verschieden, sofern die DAW General MIDI wiedergibt.
15. Auf dem gekoppelten Handy einen Song mit Gesang und ein Instrumental erzeugen. Der Link „ACE Music“ muss beim Erstellen und Abspielen sichtbar sein. Einen weiteren Song mit einem MCP-Client erzeugen.
16. Zustimmung unter **Einstellungen → Engines** zurücksetzen. Handy und MCP müssen neue Songs mit Verweis auf den Rechner ablehnen. Danach erneut selbst zustimmen.
17. Runtime und Gewichte entfernen. Der Song muss weiter abspielbar sein, ACE-Step muss weiter funktionieren.

Betriebssystem, Grafikkarte, Treiber, Variante, Songlänge, Dauer der Berechnung und höchsten Speicherverbrauch notieren.
