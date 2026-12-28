# Lokale Stem-Separation

Nach der Ersteinrichtung der Desktop-App öffnet **In Spuren aufteilen** in der Bibliothek den Assistenten für den gewählten Titel. Über **Spurprojekte → Neue Trennung** lassen sich Audiodateien auswählen oder per Drag-and-drop hinzufügen. Der Assistent bündelt den Ablauf in **Audioquellen**, **Trennziel** und **Ergebnisprojekt**. Trennziel enthält die Auswahl installierter Modelle, Ausgabespuren, erweiterte Qualitätseinstellungen und eine optionale Vorschau. Die Einstellungen öffnen sich direkt aus dem Assistenten, wenn die Laufzeit oder ein einsatzbereites Modell fehlt.

Für **Audioquellen** brauchst du weder Python noch die Trenn-Laufzeit. Du kannst einen Bibliothekstitel oder eine Datei vorhören und den Ausschnitt festlegen. Zum Trennen brauchst du eine passende Engine und ein installiertes Modell. Dafür genügen audio.cpp und HTDemucs oder HTDemucs 6s. In fertigen Projekten kannst du auch nach dem Entfernen der Laufzeit Spuren hinzufügen oder ersetzen, Mischungen speichern, wieder öffnen und exportieren.

Unterstützt werden Mono und Stereo von 8 bis 192 kHz. Die App liest klassische und erweiterte WAV-Dateien (WAVE_FORMAT_EXTENSIBLE) mit PCM oder 32- und 64-Bit-Float. Für A-Law, µ-Law, ADPCM und RF64 exportiere die Aufnahme vorher als PCM-WAV. Die App dekodiert MP3, FLAC und Ogg (Vorbis oder Opus) mit Symphonia. Für M4A nutzt sie wie bisher FFmpeg oder Core Audio, sofern verfügbar. Ohne Systemkonverter liest Symphonia AAC-LC und ALAC. Dateiimporte sind auf 60 MiB begrenzt. Die App bewahrt das Original samt SHA-256-Prüfsumme auf. Zusätzliche Spuren beginnen bei null und werden als Stereo-Float-WAV mit 44,1 kHz gespeichert. Kurze Aufnahmen ergänzt die App am Ende mit Stille. Längere Aufnahmen lehnt sie ab.

Das Ergebnisprojekt zeigt den geschätzten Speicherbedarf automatisch an. **Trennung einreihen** prüft Quelle, Modell, Parameter und freien Platz beim Einreihen. Ein Stapel erzeugt pro Quelle einen eigenen Auftrag und ein eigenes Spurprojekt. Eine Vorschau verarbeitet bis zu zwölf Sekunden ab der gewählten Position. Die Qualität des Ausschnitts kann sich vom Ergebnis der vollständigen Berechnung unterscheiden.

Sobald ein Titel ein abgeschlossenes Spurprojekt hat, öffnet **Mixer** in seiner Bibliothekszeile direkt das neueste Projekt. Über **Spurprojekte** oder den Zurück-Pfeil im Mixer lassen sich frühere Projekte öffnen und mit **Spurprojekt entfernen** nach Bestätigung löschen. Dabei entfernt die App die zugehörigen Spuren, Mischfassungen und internen Exporte. Der Bibliothekstitel und außerhalb der App gespeicherte Exporte bleiben erhalten. Nach dem Entfernen des letzten Projekts erscheint wieder **In Spuren aufteilen**.

**Neue Trennung** im Mixer öffnet den Assistenten mit der Audioquelle des aktuellen Projekts. Nach einer Vorschau führt **Zurück** in denselben Assistenten. Beim Schließen des Assistenten bleiben die Mischung und ihr Undo-Verlauf erhalten. Das neue Ergebnis kannst du nach Abschluss aus den Spurprojekten öffnen.

Ein fertiges Spurprojekt öffnet den **Stem-Mixer** in der Hauptansicht. **Zurück** öffnet wieder die Spurprojekte oder den Assistenten einer Vorschau. **Bibliothek** schließt den Mixer und den Projekteinstieg. Die Konsole füllt die Arbeitsfläche unter der Fensterleiste. Fader und Pegelanzeigen wachsen mit der Fensterhöhe. Die Kanalbank scrollt bei Platzmangel horizontal, während der Master daneben sichtbar bleibt. In niedrigen Fenstern lassen sich die Bedienelemente vertikal erreichen. Eine neue Trennung erzeugt ein eigenes Ergebnis, zu dem sich mehrere Mischfassungen speichern lassen. Zusätzliche und ersetzende Audiospuren beginnen am Projektanfang. Die App resampelt sie auf die Projektzeitbasis und füllt kürzere Dateien mit Stille auf. Fehlt die gespeicherte Quelldatei, lässt sie sich mit einer Datei desselben SHA-256-Digests neu zuordnen.

## Modelle und Laufzeit

| Profil | Ausgabe | Hugging-Face-Revision |
| --- | --- | --- |
| HTDemucs | Gesang, Schlagzeug, Bass, übrige Begleitung | [cbc8a9b1a87023b7fd74e7b3412e6321c0eab003](https://huggingface.co/adefossez/HTDemucs/tree/cbc8a9b1a87023b7fd74e7b3412e6321c0eab003) |
| HTDemucs 6s | Zusätzlich Gitarre und Klavier | [3c5ee475be622df764938de97e4281a7b07ffa58](https://huggingface.co/adefossez/HTDemucs-6s/tree/3c5ee475be622df764938de97e4281a7b07ffa58) |

Beide Profile bieten Gesang und eine abgeleitete Instrumentalfassung. Die App summiert für das Instrumental die geschätzten Begleitspuren. Die Ergebnisse sind Rekonstruktionen aus der Mischung. Die Sechsspurvariante enthält laut Demucs eine experimentelle Klaviertrennung. [Demucs v4.0.1](https://github.com/facebookresearch/demucs/tree/v4.0.1)

**Mehrere Instrumente** wählt beim Modellwechsel alle vier oder sechs nativen Spuren und die **Rekonstruktionsdifferenz** aus. Auch bei Gesang oder Instrument mit Begleitung ist die Differenzspur vorausgewählt. Du kannst sie unter **Ausgabespuren** abwählen. Sie speichert für jeden Stereokanal das Projektaudio abzüglich der Summe aller nativen Spuren. Spiele sie solo, um die Abweichung zu hören. Zusammen mit allen nativen Rohspuren bei neutralem Pegel rekonstruiert sie das auf 44,1 kHz ausgerichtete Original bis auf Float-Rundung. Die Differenz bezieht sich auch bei einer Teilauswahl auf alle nativen Spuren. **Instrument und übrige Spuren** liefert ein frei gewähltes Instrument und die Summe der übrigen Schätzungen.

Mit PyTorch kannst du unter **Erweiterte Einstellungen** die Segmentlänge (1 bis 7,8 Sekunden), die Überlappung (0 bis 0,99) und den Exponenten der Überblendung (1 bis 4) ändern. Das Standardprofil verwendet 7,8 Sekunden, das Schnellprofil 4 Sekunden. Zeitversetzte Durchläufe (0 bis 10) mitteln mehrere Schätzungen. Auf der CPU lassen sich Segmente mit bis zu vier Workern parallel verarbeiten. Bei Metal-Beschleunigung ignoriert Demucs diese Einstellung. Beide Optionen stehen zunächst auf 0. Für kurze Ausschnitte ist eine Trennung in einem Zeitfenster möglich, bis 7,8 Sekunden oder 7,3 Sekunden mit Zeitversatz. [Demucs-Inferenz](https://github.com/facebookresearch/demucs/blob/v4.0.1/demucs/apply.py)

Installiere unter **Einstellungen → Modelle → Engines** das Paket **audio.cpp** oder die **Laufzeit für Quelltrennung** mit PyTorch. audio.cpp genügt für das Standardprofil von HTDemucs und HTDemucs 6s. Unter **Einstellungen → Modelle → Trennmodelle** listet die App die installierten Modellrevisionen mit Status, Speicherbedarf und verfügbaren Aktionen. **Modell hinzufügen** öffnet den Katalog mit Modellkarten, Prüfsummen und Hugging-Face-Suche. Laufende Downloads erscheinen auch in der Übersicht. Ein Trennmodell umfasst seinen Checkpoint und seine Konfiguration. Der Downloadservice setzt Dateien mit HTTP Range fort, prüft vor der Aktivierung beide SHA-256-Digests und lädt den Checkpoint probeweise in den festgelegten Adapter. Revisionen mit identischen Dateien verwenden dieselben gespeicherten Artefakte. Bereits eingereihte Aufträge verwenden weiterhin die beim Einreihen gewählte Revision.

Eine Hugging-Face-Modell-URL oder Repository-ID öffnet die Detailprüfung. Bei den kuratierten Repositories kann der Adapter neue Revisionen prüfen, sofern Checkpointformat, Konfiguration und Modellarchitektur unterstützt werden. Spiegel und private Repositories sind installierbar, wenn das bekannte Gewicht exakt übereinstimmt und die zugehörige Konfiguration vorliegt. Andere Treffer bleiben als unbestätigt gekennzeichnet. Die App sendet ein gespeichertes Lese-Token ausschließlich an den HTTPS-Hub-Ursprung. Die Tokenverwaltung unter **Einstellungen → Allgemeines → App-Einstellungen** legt die Zugangsdaten separat von SQLite im privaten Anwendungsdatenverzeichnis ab. Entfernen der Zugangsdaten oder Modellpakete hat keinen Einfluss auf berechnete Projekte. [Hugging Face Tokens](https://huggingface.co/docs/hub/security-tokens) · [Downloads mit Revision](https://huggingface.co/docs/huggingface_hub/guides/download)

| Plattform | Engine |
| --- | --- |
| macOS auf Apple Silicon | audio.cpp mit Metal für das Standardprofil oder Demucs 4.0.1 im separaten PyTorch-Enginepaket der App mit CPython 3.11.14 und PyTorch 2.7.1, beschleunigt über Metal (MPS) |
| Windows x64 und Linux x64 | audio.cpp auf der CPU für das Standardprofil. Für alles andere installiert die App Demucs 4.0.1 und PyTorch 2.8.0 in einer privaten virtuellen Umgebung auf Basis eines vorhandenen Python 3.12 |
| macOS Intel und weitere Architekturen | Der Trennadapter steht dort nicht zur Verfügung |

Bei Auswahl von PyTorch auf Apple Silicon rechnet der Adapter über das Metal-Backend von PyTorch (MPS) auf der GPU. Die vollständige Audiodatei bleibt im Arbeitsspeicher der CPU, Demucs überträgt nur die einzelnen Segmente. PyTorch 2.7.1 liefert auf MPS bei großen Reduktionen gelegentlich falsche Werte, etwa in GroupNorm. Der Adapter berechnet daher jedes Segment zweimal und übernimmt es nur bei bitgleichem Ergebnis. Weichen die Durchläufe ab, entscheidet ein dritter Durchlauf. Stimmt auch dieser mit keinem überein, berechnet die CPU das Segment neu. Scheitert ein Metal-Lauf, etwa an einem nicht unterstützten Operator oder an fehlendem Grafikspeicher, wiederholt der Adapter die Trennung mit demselben Zufallszustand auf der CPU. Das verwendete Gerät, die Zahl der geprüften und neu berechneten Segmente sowie ein eventueller Wechsel stehen in `logs/stem-separation.log`. Windows und Linux verwenden standardmäßig die CPU. Mit der optionalen CUDA-Laufzeit können sie auch die GPU nutzen. Die Umgebungsvariable `MUSIC_STEM_DEVICE=cpu` wählt bei automatischer Gerätewahl die CPU für Vergleichsläufe. Die Modellkarten zeigen das bevorzugte Gerät an. Quellenanalyse, Trennung, Mixer und Export laufen lokal. Die App verwendet Demucs mit festen Modellkonstruktoren und lädt Safetensors-Daten ohne Remote-Code oder Python-Pickle. Die Laufzeit verwendet für die Trennung gemeinsamen Arbeitsspeicher für Quelle und Ergebnisse. Eine lange Audiodatei benötigt entsprechend mehr Speicher.

Demucs-Code steht unter MIT. Die Modellkarten der beiden geprüften Revisionen weisen keine separate Gewichtelizenz aus. Die veröffentlichte Demucs-Lizenz und die Lizenzdateien der eingebetteten Python-Abhängigkeiten bleiben im PyTorch-Paket erhalten. [Demucs LICENSE](https://github.com/facebookresearch/demucs/blob/v4.0.1/LICENSE) · [HTDemucs-Modellkarte](https://huggingface.co/adefossez/HTDemucs/blob/cbc8a9b1a87023b7fd74e7b3412e6321c0eab003/README.md) · [HTDemucs-6s-Modellkarte](https://huggingface.co/adefossez/HTDemucs-6s/blob/3c5ee475be622df764938de97e4281a7b07ffa58/README.md)

## MVSep Mega 53

**Modell hinzufügen → MVSep Mega 53** bezieht BS-RoFormer v1.0.21 direkt von ZFTurbos GitHub-Release. Gewichte und Konfiguration umfassen zusammen 1.368.924.071 Bytes. Die App prüft die SHA-256-Digests des Releases und lädt ausschließlich Tensoren über PyTorch `weights_only=True`. Der Adapter prüft Architektur, Spurreihenfolge und alle Tensorformen vor der Aktivierung. ZFTurbo stellt Code und Modellgewichte unter MIT bereit und gibt keine Zusicherung zu Rechten an den Trainingsdaten. Neue Revisionen werden im App-Katalog nach Prüfung von Architektur und Prüfsummen freigegeben. [Originalrelease](https://github.com/ZFTurbo/Music-Source-Separation-Training/releases/tag/v1.0.21) · [Code-Lizenz](https://github.com/ZFTurbo/Music-Source-Separation-Training/blob/v1.0.21/LICENSE) · [Erklärung zur Gewichtelizenz](https://github.com/ZFTurbo/Music-Source-Separation-Training/issues/245#issuecomment-5834608838)

Unter **Trennziel** lassen sich alle 53 Modellspuren einzeln wählen, etwa Leadgesang, Hintergrundgesang und Saxofon. Die App berechnet die gemeinsamen Modellschichten und anschließend nur die benötigten Ausgabeköpfe. Lange Aufnahmen laufen in bis zu 20 Sekunden langen Fenstern mit 50 Prozent Überlappung. Die Instrumentalfassung entsteht aus der Originalquelle abzüglich des geschätzten Gesamtgesangs.

Die Mehrspurauswahl kennzeichnet Modellspuren wie Gesamtgesang, Schlagzeug, Streicher und Holzbläser als **Summenspur**. **Alles ohne Summenspuren** wählt die Detailspuren. **Nur Summenspuren** wählt die gekennzeichneten Spuren. Die Rekonstruktionsdifferenz bleibt bei jeder Auswahl aktiv. Für die Trennung ist zusätzlich mindestens eine Modellspur erforderlich.

Sind zugleich Gesang und Lead- oder Hintergrundgesang ausgewählt, startet der Gesamtgesang stumm. Dieselbe Regel gilt für weitere überlappende Summenspuren. Die Rekonstruktionsdifferenz enthält die Quelle abzüglich der anfangs hörbaren Spuren. Das ergibt bei neutralen Einstellungen den Originalmix. Stummgeschaltete Schätzungen bleiben als einzelne WAVs exportierbar.

### Spuren aufräumen und gruppieren

**Spuren aufräumen** zeigt alle Wellenformen und schlägt leise, aktive Modellspuren vor. Die automatische Vorwahl prüft den gesamten Spurpeak gegen −60 dBFS und gegen 40 dB unter dem Quellpeak. Die Rekonstruktionsdifferenz bleibt aus der Vorwahl heraus. Passe die Auswahl an und höre einzelne Rohspuren mit **S** ab. **Auswahl zusammenführen** summiert die ausgewählten Audiodateien ab Projektanfang und fügt standardmäßig **Reste** in die aktuelle Mischung ein.

**Spuren zusammenführen** verwendet dieselbe Auswahl später für beliebige Spuren und einen eigenen Namen. Beide Aktionen verwenden das Roh-Audio der aktuellen Spur oder ihrer Ersatzdatei. Mixer-Effekte und Fader werden dabei nicht eingerechnet. Rückgängig stellt die vorherige Mischung wieder her. Speichere die Mischung, um die neue Spur zu behalten. Im normalen Wellenformbereich ändern **M** und **S** dieselben Mute- und Solo-Zustände wie die Kanalzüge.

Mega-53-Projekte mit Detailspuren öffnen mit den Gruppen **Drums**, **Bass**, **Lead**, **Harmonie & Flächen**, **Vocals** und **FX & Reste**. Projekte mit reinen Summenspuren und der Rekonstruktionsdifferenz zeigen standardmäßig die einzelnen Kanalzüge. Die Gruppenzuordnung basiert auf den Instrumentnamen. Ein Klick auf eine Gruppe klappt ihre Einzelspuren im Mixer und in der Wellenformansicht auf. Über **Nach Instrumentengruppen sortieren** lassen sich Gruppen manuell aktivieren. Gruppensummen haben eigene Fader, Balance, Mute, Solo, EQ, Filter und Dynamik. Der Mixexport nutzt dieselben Gruppeneinstellungen. Die Effekt-Sends einzelner Spuren laufen vor der Gruppenbearbeitung. Einzelspur-Exporte richten sich nach der gewählten Roh- oder Kanalbearbeitung.

| Backend | Laufzeit |
| --- | --- |
| CPU | Apple Silicon mit dem gemeinsamen PyTorch-Enginepaket. Windows und Linux x64 mit der privaten Python-3.12-Umgebung. |
| Metal | Apple Silicon über PyTorch MPS. FFT und WAV-Rekonstruktion laufen auf der CPU, Transformer und Maskenköpfe auf Metal. |
| CUDA | Windows und Linux x64 mit NVIDIA-GPU und zur CUDA-12.8-Laufzeit passendem Treiber. **CUDA 12.8 installieren** legt ein eigenes PyTorch-Paket an und prüft die GPU bei der Installation. Die Hardwareabnahme steht aus. |
| Vulkan | Die für dieses Modell benötigten Operatoren werden von der verwendeten PyTorch-Vulkan-Laufzeit nicht abgedeckt. [PyTorch Vulkan Operatoren](https://docs.pytorch.org/tutorials/unstable/vulkan_workflow.html) |

Im Auftragsassistenten bevorzugt **Automatisch** ein verfügbares GPU-Backend und wiederholt einen fehlgeschlagenen GPU-Lauf auf CPU. Eine ausdrückliche Geräteauswahl macht ein fehlendes Backend als Auftragsfehler sichtbar. Im Projekt und in `logs/stem-separation.log` steht das tatsächlich verwendete Backend. ZFTurbos Empfehlung von mindestens 16 GB VRAM bezieht sich auf den Upstream-Lauf. Der App-Adapter verteilt die Verarbeitung auf CPU und GPU und begrenzt die gleichzeitig gehaltenen Ausgabefenster. RAM, gemeinsamer Speicher und diskreter VRAM werden unterschiedlich gemessen. [Upstream-Speicherempfehlung](https://github.com/ZFTurbo/Music-Source-Separation-Training/releases/tag/v1.0.21)

### Hardwaretest

**Three-Tone Pulse 21.25s.wav** ist ein synthetisches Stereo-Signal mit Akkord, modulierter Melodie und Kick-Impulsen, 48 kHz und 16 Bit PCM. SHA-256 `741c180435704fd447e581809c5d570960f48cab155af8df3f644fec9447a932`. Gemessen auf Apple M5 Pro mit 64 GB gemeinsamem Speicher, macOS 26.6.2 und dem vorbereiteten PyTorch-Enginepaket mit PyTorch 2.7.1. `time -l` misst Prozesslaufzeit und Spitzen-Speicherbedarf einschließlich Metal-Zuweisungen. Die Messung enthält den Start des Runners und die WAV-Ausgabe.

| Ablauf | Backend | Laufzeit | Prozess-Spitzenspeicher |
| --- | --- | ---: | ---: |
| 3 Sekunden ab Sekunde 1, Lead-, Hintergrund- und Gesamtgesang, Saxofon, Differenz | CPU | 4,7 s | 0,99 GiB |
| 21,25 Sekunden, dieselben Spuren | CPU | 29,3 s | 3,44 GiB |
| 21,25 Sekunden, dieselben Spuren | Metal | 11,9 s | 5,59 GiB |
| 1 Sekunde, alle 53 nativen Spuren | Metal | 7,5 s | 4,13 GiB |

Der Integrationstest `separates_and_exports_mega53_with_overlapping_outputs` prüft das gepackte Modul über den Rust-Worker. Er installiert die Originalrevision, öffnet wartende Aufträge nach einem Neustart, trennt Vorschau und vollständige Aufnahme mit gesperrtem Netzwerk, bricht einen laufenden Auftrag ab und vergleicht die Mixer-Rekonstruktion samplegenau bis auf Float-Rundung. Nach Modell-Deinstallation und erneutem Neustart entspricht der Saxofon-WAV-Export der Projektspur bytegenau. Der numerische Vergleich eines einzelnen Fensters mit ZFTurbos v1.0.21-Code ergab für Lead-, Hintergrund- und Gesamtgesang sowie Saxofon eine maximale Abweichung von 1,7 × 10⁻⁸. Die Bewertung der Trennqualität an Musikaufnahmen und die Paketabnahme unter Windows und Linux stehen aus.

Bei Änderungen an der Stem-Engine prüft der Desktop-Workflow die entpackten Windows- und Linux-Programme mit `--stem-separation-probe`. Der Test installiert die private CPU-Laufzeit und das gepinnte Modell in einem temporären Profil. Er prüft eine Vorschau und eine vollständige Zweitonaufnahme auf CPU sowie Spurzuordnung, Zeitbezug und gültige Stereo-WAVs.

`MUSIC_STEM_MEGA53_QA` verweist auf den Ordner mit der Testaufnahme und beiden Dateien unter ihren Originalnamen aus dem GitHub-Release. Für das Apple-Silicon-Paket gelten dieselben Ressourcen- und Supervisor-Variablen wie im Abschnitt **Prüfen**. `MUSIC_STEM_MEGA53_BACKEND` wählt `cpu` oder `mps`. Der Lauf mit `MUSIC_STEM_MEGA53_RESUME=1` hat die fehlenden letzten 2 MiB des Checkpoints am gespeicherten Offset 1.366.822.735 vom Originalrelease bezogen und die Revision nach Prüfsummen- und Ladeprüfung aktiviert.

```sh
MUSIC_STEM_MEGA53_QA=/path/to/mega53-fixtures MUSIC_STEM_MEGA53_BACKEND=mps \
  cargo test --manifest-path src-tauri/Cargo.toml --lib \
  separates_and_exports_mega53_with_overlapping_outputs -- --ignored --nocapture
```

## Labs: neuer Text auf vorhandener Melodie

**Experimentell. Die Ergebnisse entsprechen bisher noch nicht dem, was wir uns vorstellen.** Oft passt entweder der Text oder die Melodie, selten beides. Messwerte und Hörproben stehen im [Bericht zu #253](issue-253/README.md).

Die Funktion ist standardmäßig aus. Schalte sie unter **Einstellungen → Labs** ein. Danach bietet **KI-Spur erzeugen** im Mixer zusätzlich **Gesang mit neuem Text (Labs)** an. Wähle die Gesangsspur als Melodievorlage und gib den neuen Text ein. Die Originalspur wird nach der Generierung stummgeschaltet, **Rückgängig** stellt sie wieder her.

Die App nutzt ACE-Step 1.5 SFT oder XL SFT im Modus `cover` mit Referenzstärke 0,5 und 50 Schritten. Als Quelle dient die unbearbeitete Gesangsspur. Stammt sie aus einem Bibliothekssong, gehen dessen Tonart, Tempo und Taktart mit an das Modell. Das Backend lehnt die Generierung ab, solange der Schalter aus ist. [Anfrage](../src-tauri/src/stems/new_lyrics.rs) · [Eingabefelder](../frontend/react/stems/NewLyricsFields.tsx)

## Labs: Gesang mit eigener Stimme

**Experimentell. Bisher nur wenig und nur auf einem Mac mit Apple Silicon erprobt:** RVC-Stimmen mit Ausschnitten von rund 15 Sekunden, Stimmen aus einer Aufnahme zusätzlich mit einem ganzen Stück von 90 Sekunden. Unter Windows mit Vulkan ist die Funktion ungeprüft.

Eine Stimme ist entweder eine kurze Aufnahme, die SoulX-Singer nachahmt, oder eine fertig trainierte RVC-Stimme. Die Aufnahme braucht kein Training, RVC rechnet dafür rund dreimal so schnell.

Die Funktion ist standardmäßig aus. Schalte sie unter **Einstellungen → Labs** ein. Danach bietet der Mixer **Stimme ändern (Labs)** an. Importiere eine oder mehrere eigene Stimmen. Beim ersten Mal bietet der Dialog das Modell für diese Art von Stimme zum Laden an: 1,59 GB für eine Aufnahme, 353 MiB für RVC. Dann wählst du Stimme, Gesangsspur und Tonhöhe und startest. Das Ergebnis ist eine neue Spur mit dem Namen der Stimme. Das Original bleibt unverändert und wird im Mix stummgeschaltet, **Rückgängig** stellt es wieder her. Jede weitere Stimme ergibt eine weitere Spur zum Vergleichen. Projekte dürfen höchstens zehn Minuten lang sein, eine Vorschau lässt sich nicht umwandeln.

### Stimmen

Die App liefert keine Stimmen mit und lädt auch keine. Der Import nimmt eine Audiodatei mit gesungener oder gesprochener Stimme. Die App überspringt Stille am Anfang, speichert höchstens 15 Sekunden als `voice.wav` und lehnt weniger als 8 Sekunden ab. Die Aufnahme verlässt den Rechner nicht. Sie sollte nur eine Stimme und möglichst wenig Hall und Rauschen enthalten.

Alternativ nimmt der Import eine fertige Stimme für RVC v1 oder v2 als `.pth` (höchstens 512 MiB) und optional ihren Index als `.index` (höchstens 1 GiB). Vor der Dateiauswahl musst du bestätigen, dass du die Stimme verwenden darfst. Das Backend lehnt den Import sonst ab. Die Kopien liegen in den App-Daten unter `stems/voices/`. **Stimme entfernen** löscht nur diese Kopien, bereits erzeugte Spuren bleiben. Mit Index mischt die Engine die gefundenen Merkmale fest zur Hälfte ein.

Eine `.pth`-Datei ist ein ZIP-Archiv mit einem Python-Pickle. Python liest sie nie. Der native Leser der Engine führt keinen Code daraus aus und kennt nur fünf feste Namen, etwa `torch.FloatStorage`. Bei der Prüfung mit AddressSanitizer fielen aber drei Schwächen auf:

- Er vergleicht keine Prüfsummen, beschädigte Gewichte fallen also nicht auf.
- Eine präparierte `.pth` kann mehrere Hundert GB Speicher anfordern oder den Prozess durch tiefe Verschachtelung beenden.
- Eine präparierte `.index` lässt ihn über das Ende seines Speichers hinaus schreiben.

Deshalb prüft die App beide Dateien beim Import und vor jeder Umwandlung selbst in Rust. Bei der `.pth` prüft sie alle Prüfsummen, erlaubt nur die Befehle und Namen, die der Leser der Engine kennt, und begrenzt die Größen. Bei der `.index` rechnet sie den gesamten Aufbau mit Überlaufprüfung nach. Sehr tief verschachtelte Pickles erkennt sie nicht. Sie beenden schlimmstenfalls den Engineprozess, und die Umwandlung schlägt fehl. [Prüfung der Stimme](../src-tauri/src/stems/voice/checkpoint.rs) · [Prüfung des Index](../src-tauri/src/stems/voice/index.rs)

### Modell für Aufnahmen

[SoulX-Singer SVC](https://huggingface.co/audio-cpp/SoulX-Singer-GGUF/tree/ded36295f789661e590e4bf6ad49a25470cf830d/SoulX-Singer-SVC-GGUF) steht unter Apache-2.0. Die App lädt die 8-Bit-Fassung mit fester Revision und Prüfsumme nach `stem-separation/soulx-singer/`. Laut [Veröffentlichung](https://arxiv.org/abs/2602.07803) wurde das Modell mit über 42.000 Stunden Gesang trainiert. Woher die Aufnahmen stammen und ob sie dafür lizenziert waren, steht dort nicht. Der Dialog nennt das vor dem Download, die Entscheidung liegt beim Nutzer. [Modell](../src-tauri/src/stems/voice/singer.rs) · [Aufnahme](../src-tauri/src/stems/voice/recording.rs)

Auf einem M5 Pro brauchen 15 Sekunden Gesang 11 bis 15 Sekunden, das Stück von 90 Sekunden 106 Sekunden. Der Prozess belegt dabei bis zu 2,3 GB. In diesem Stück, einer mit HTDemucs getrennten Gesangsspur, lagen 85 % der gesungenen Stellen höchstens 50 Cent neben der Vorlage, einzelne deutsche Wörter wurden undeutlich. Mit einer sauberen Aufnahme war das Ergebnis der Zielstimme deutlich ähnlicher (0,52) als mit einer verhallten und verrauschten (0,28, dabei zwei Halbtöne höher). Der Wert ist die Kosinus-Ähnlichkeit der Stimmprofile, die Vorlage selbst kam auf 0,11.

Lange Projekte auf langsameren Macs können das Zeitlimit aus den Einstellungen erreichen.

### Basismodelle für RVC

Jede RVC-Stimme braucht HuBERT für die Sprachlaute und RMVPE für die Tonhöhe. audio.cpp veröffentlicht beide nur zusammen mit vier Stimmen, deren Herkunft und Lizenz nicht belegt sind, in einem GGUF von 1,26 GB. Darin liegen die Basismodelle als zusammenhängender Block. Die App lädt per HTTP-Range nur diesen Block aus einer festen Revision und stellt ihm einen eigenen Safetensors-Kopf voran. Die fremden Stimmen erreichen den Rechner nie. Prüfsumme und Größe der fertigen Datei sind fest hinterlegt, ein abgebrochener Download läuft weiter. Sie liegt im Modellordner unter `stem-separation/rvc-base/`.

Der Lader der Engine verlangt trotzdem vier mitgelieferte Stimmen. Die App füllt diese Plätze mit Verweisen auf vorhandene Modelldaten, die nie verwendet werden. Das Ergebnis war bitgleich mit dem des vollständigen Pakets. [Zusammenbau](../src-tauri/src/stems/voice/base.rs) · [Kopf erzeugen](../scripts/desktop/rvc-base-header.py)

### Verarbeitung und Plattformen

Die Umwandlung nutzt `audio.cpp` über Metal oder Vulkan mit der Aufgabe `vc` für RVC und `svc` für Aufnahmen. Unter macOS läuft sie in der App Sandbox. Wie **KI-Spur erzeugen** belegt sie die gemeinsame Ausführungssperre, zeigt Fortschritt im Mixer und in der Aktivitätsliste und lässt sich abbrechen. Sie wartet nicht hinter anderen Aufträgen, sondern startet nur, wenn gerade nichts läuft. Die Engine liefert Mono mit der Abtastrate der RVC-Stimme oder mit 24 kHz, die App rechnet auf die Projektzeitbasis um.

Angeboten wird die Funktion auf Macs mit Apple Silicon und unter Windows x64. Das Enginepaket muss beide Aufgaben, `model_specs/rvc.json` und `model_specs/soulx_singer.json` enthalten, sonst verweist der Dialog auf die Engine-Einstellungen. Das Linux-Paket wird ohne beide Modellfamilien gebaut, dort ist der Schalter ausgeblendet. Dafür müssten `rvc` und `soulx_singer` in `linux_x64_vulkan.models` in `models/audio-cpp-runtime.json` stehen, das Paket neu gebaut und Linux in `supported()` sowie in der Paketprüfung `--check-conversion` freigegeben werden.

### Hardwaretest

Je ein Test pro Art von Stimme wandelt eine echte Spur um, bricht einen laufenden Auftrag ab und vergleicht das Original. Der Ordner enthält `vocals.wav` (Float, 44,1 kHz, Stereo), für die Aufnahme `soulx-singer-svc-q8_0.gguf` und `voice.wav`, für RVC `rvc-base.safetensors`, `voice.pth` und `voice.index`. Die Ressourcen- und Supervisor-Variablen entsprechen dem Abschnitt **Prüfen**.

```sh
MUSIC_VOICE_QA=/path/to/voice-fixtures MUSIC_VOICE_QA_RESOURCES=/path/to/resources \
  MUSIC_STEM_QA_SUPERVISOR=/path/to/music-engine-supervisor \
  cargo test --manifest-path src-tauri/Cargo.toml --lib \
  converts_a_real_track -- --ignored --nocapture
```

## Zeitbasis, Mix und Export

Die Architektur verwendet einen Sample-Zähler für sämtliche Spuren. Die Quellgrenzen werden auf native Frames gerundet. Demucs resampelt den ausgewählten Bereich auf 44,1 kHz und dupliziert Mono auf zwei Kanäle. Alle Ausgaben besitzen denselben Zeitoffset, dieselbe Framezahl und Stereo. Die überlappenden Modellsegmente werden durch Demucs zusammengeführt. Der Adapter verwendet vor der Trennung gemeinsamen Mittelwert und Standardabweichung und stellt den gemeinsamen Pegelbezug anschließend wieder her. Die gespeicherten IEEE-Float-WAVs behalten Spitzen außerhalb ±1.0. Die App prüft Header, Framezahl und endliche Samples vor der Übernahme.

Im Kanal durchläuft das Signal zuerst den [VST3-Effekt der Spur](#vst3-effekt-je-spur), falls sie einen hat, bei Gesangsspuren danach DETUNE, dann den bipolaren Filter, drei EQ-Bänder, den Kompressor, die Stereobreite, Balance und Fader einschließlich der Spurfades, den Limiter und das Mute/Solo-Gate. Das Kanal-Meter misst in dBFS hinter dem Gate. Die Mastersumme durchläuft Kompressor, Fader, Limiter und den optionalen Maximizer. Das Master-Meter misst diese bearbeitete Stereosumme vor dem Abhörzweig. Das Meter zeigt echte Sample-Peaks je Seite, hält Spitzen für eine Sekunde und kann die gespeicherte Clip-Markierung per Klick zurücksetzen.

- **DETUNE** verstimmt eine Gesangsspur um bis zu ±100 Cent, ohne Tempo oder Länge zu ändern. Den Regler haben nur die Rollen der Gruppe **Vocals**. Er ist keine Tonhöhenkorrektur und verschiebt die Formanten mit. Der Mixer liest die Spur dafür etwas schneller oder langsamer. Ist die Leseposition 12 ms vom Original entfernt, sucht er auf der anderen Seite die ähnlichste Stelle und blendet in 12 ms dorthin über. Der Einsatz weicht deshalb höchstens um rund 12 ms ab, und es gibt keine Latenz. Beide Stereoseiten springen gemeinsam. Bei 0 bleibt das Signal bitgenau unverändert, und die Mischfassung speichert keinen Wert. Für den Export rechnet `stems/dsp/detune.rs`, für die Wiedergabe `dsp-detune.ts`. Die Sprungstellen hängen davon ab, wo die Wiedergabe beginnt.
- **EQ und Filter** verwenden Biquads. LOW ist ein 100-Hz-Shelf, MID ein 1-kHz-Bell mit Q 0,7 und HIGH ein 10-kHz-Shelf. Der Filter hat eine OFF-Zone von ±3 % und blendet aus ihr weich ein. Die logarithmischen Grenzfrequenzen reichen auf der LP-Seite von bis zu 20 kHz bis 80 Hz und auf der HP-Seite von 20 Hz bis 5 kHz. Aktive Frequenzen bleiben unter 45 % der Samplerate.
- **COMP** verwendet bei Amount `a = Amount / 100` eine Schwelle von `−36 × a dBFS` und eine Ratio von `1 + 7 × a`. Attack beträgt 10 ms, Release 120 ms und das Soft Knee 6 dB. Die Pegelreduktion folgt dem höheren der beiden Kanalpegel und enthält kein Makeup-Gain.
- **LIMIT** liegt jeweils hinter dem Fader und verwendet ab dem ersten aktiven Sample ein Ceiling von −1 dBFS. Der Amount erhöht den geglätteten Input-Drive um bis zu 12 dB. Die beiden Seiten teilen eine sofortige Pegelreduktion mit einer Release-Zeit von 80 ms. Das Verfahren arbeitet ohne Lookahead und ist ein Sample-Peak-Limiter.
- **MAXIMIZER** liegt als letzte Stufe auf der Mastersumme. Er hebt den Mix um 0 bis 12 dB an und hält die Spitzen von Musik unter −1 dBTP ([Spitzengrenze](mastering.md#spitzengrenze)). Adaptiv, Soft-Clip und Mehrband sind dieselben Verfahren wie im [Mastering](mastering.md#maximizer). Für den Export rechnet `mastering/maximizer.rs`, für die Wiedergabe `dsp-maximizer.ts`. Bei einem Export mit anderer Abtastrate arbeitet er erst nach der Umrechnung, weil diese die Spitzen sonst wieder anheben würde. Der Export entfernt die Verzögerung der Verfahren. Bei der Wiedergabe sind alle Verfahren und das Original zum Vergleich gleich verzögert, bei 44,1 kHz um 14 ms. Ein Wechsel des Verfahrens blendet in 20 ms über, sobald das neue eingeschwungen ist, und löscht deshalb nichts aus. Ohne Maximizer gibt es keine Verzögerung. Wird er während der Wiedergabe eingeschaltet, liest der Mixer kurz schneller voraus, bis sie erreicht ist. An der Loop-Grenze läuft der Maximizer als einzige Stufe weiter, und ohne Loop spielt der Mixer nach dem letzten Frame noch aus, was er zurückhält. So bleibt das Ende hörbar.
- **STEREO und BALANCE** wirken unabhängig. STEREO skaliert das Seitensignal in Mid/Side von 0 bis 200 %. BALANCE dämpft linear die jeweils gegenüberliegende Seite. In der Mitte arbeiten beide Seiten mit Unity-Gain.

Der Audiothread glättet Regleränderungen. Der Original/Mix-Schalter blendet auf derselben Transportposition über etwa 8 ms um. MONO mittelt erst im Abhörzweig nach dem Vergleich und betrifft ausschließlich die Wiedergabe. Beim Springen oder am Loop-Anfang werden die Filter- und Dynamics-Historien neu begonnen. Echtzeit und Export verwenden dieselben Definitionen und gemeinsame numerische Referenzsignale. Gibt das Ausgabegerät eine andere Samplerate vor, liest der Player den gemeinsamen Projektzeitindex interpoliert.

Das Spurmenü **⋯** enthält die Reparaturwerkzeuge: Spektralreparatur, Spektralfilter, De-Click, De-Crackle und den dynamischen EQ. Außer dem EQ berechnen sie eine Ersatzspur mit Hörvergleich, die Rohspur bleibt erhalten. Der **Spektralfilter** ist der Resonanzfilter aus dem [Mastering](mastering.md#spektralfilter) in den Stärken Sanft und Stark. Er senkt schmale Resonanzen und scharfe Höhen nur dort, wo sie hervorstechen. Die Stufe gegen dröhnende Töne fehlt hier mit Absicht: Auf einer einzelnen Spur ragt der Grundton immer heraus.

Regler lassen sich vertikal ziehen, mit Shift feinfühliger bedienen und doppelklicken, um sie auf ihren Neutralwert zu setzen. Pfeiltasten ändern den fokussierten Regler. Das Zahlenfeld unter dem Regler nimmt direkte Eingaben an. Eine Faderstellung von −∞ ergibt Gain null. Rückgängig und Wiederholen gruppieren einen Reglerzug als eine Änderung. Eine Mischfassung der Version 2 enthält kompatible neutrale Defaults für ältere Fassungen und behält bestehende Gain-, Balance-, Mute- und Solo-Einstellungen. Frühere Gain-Werte oberhalb von +6 dB bleiben erhalten, bis der Fader geändert wird. Abhörmodus und Pegelanzeigen bleiben flüchtig.

- **Einzelne Spuren exportieren** verwendet markierte Kanalzüge unabhängig von Mute und Solo. Rohspuren und bearbeitete Spuren übernehmen standardmäßig denselben Mixerbereich. Eine vollständige Stereo-Float-WAV kann bei übereinstimmendem Format kopiert werden. Bearbeitete Exporte verwenden die Kanalverarbeitung einschließlich Ersatzspuren.
- **Mix exportieren** rendert die anhand von Mute und Solo hörbaren Kanäle über die Mastersumme. Export-Häkchen und die aktuelle Abhöre ändern den Mixexport nicht.
- **Spurpaket exportieren** erzeugt ein ZIP mit synchronen Roh-WAVs der ausgewählten Spuren, eindeutigen Spurzuordnungen und der versionierten Mischfassung im Manifest. Das Original und ein Mix sind optional. Im Bereichsexport kann die Auswahl am Projektanfang beginnen oder mit Stille bis zur ursprünglichen Position ausgegeben werden.

Jeder Export verwendet einen unveränderlichen Snapshot. Fehlende oder unlesbare Dateien erscheinen am betroffenen Kanal, und Exporte, die diese Dateien benötigen, melden einen Fehler. Die Mischfassung bleibt bearbeitbar.

WAV ist als 16 oder 24 Bit PCM sowie als 32 Bit Float möglich. Ausgaben unterstützen 44,1 oder 48 kHz und Stereo oder Mono. MP3, AAC und Opus werden bei vorhandenen Encodern über die bestehende Exportpipeline angeboten. Der Exportverlauf zeigt den Spitzenpegel und Übersteuerung vor der Quantisierung. Fertige Exporte sind über **Im Ordner speichern** als Gruppe in einem frei gewählten Zielordner ablegbar.

Die Dateinamen beginnen mit dem Songtitel und dem Buchstaben der Version, etwa `Regenlied B - Mix.wav`, `Regenlied B - 01-vocals-Gesang.wav` und `Regenlied B - Stems.zip`. Im Paket heißen die Dateien weiter `01-vocals-Gesang.wav` und `mix.wav`, passend zum Manifest. Importierte Aufnahmen, Songs ohne Titel und gelöschte Songs behalten die Namen ohne Titel. Gibt es den Zielordner schon, bricht das Speichern ab und überschreibt nichts.

### VST3-Effekt je Spur

Labs: Bisher nur mit Beispiel-Plug-ins geprüft, noch mit keinem gekauften. Unter Windows sind Fenster und Ton noch an keinem echten Rechner geprüft. Nur auf Macs mit Apple Silicon und unter Windows x64, mit demselben Schalter wie im Mastering: **Einstellungen → Labs → VST3-Effekte in Mastering und Mixer**. Suche, Fenster und Schutz vor fremdem Code beschreibt [VST3-Effekt](mastering.md#vst3-effekt).

Jede Spur kann einen Effekt haben, Gruppen, FX-Wege und Mastersumme nicht. Der Knopf **VST3** oben im Kanal öffnet die Auswahl.

1. **Fenster öffnen** spielt die lautesten 20 Sekunden der einzelnen Spur in Schleife, ohne die Regler des Kanals.
2. Nach dem Schließen rechnet der Host die ganze Spur einmal durch, mit Fortschritt und **Abbrechen**. Mit unveränderten Einstellungen rechnet er nichts. Bis das Ergebnis fertig ist, gilt das bisherige, auch wenn das Rechnen scheitert.
3. **Kein Effekt** und **Effekt entfernen** stellen die Spur wieder her, wie sie vorher war, samt einer Reparatur.

Der Mixer spielt und exportiert das fertige Ergebnis. Die Regler im Kanal lösen deshalb kein neues Rechnen aus. **Live** wie im Mastering gibt es hier nicht. Wie eine Reparatur beginnt das Rechnen erst, wenn kein anderer Auftrag läuft. Solange es läuft, lässt sich der Ordner für Spuren und Flash-Dateien nicht verschieben. Der Effekt arbeitet mit dem Tempo und der Stelle im Song, ohne bekannten Song mit 120 BPM. Liegt der Song im Papierkorb, bleiben Effekte, Einstellungen und Tempo erhalten. Nachklang über das Projektende hinaus fällt weg.

**Reparaturen** arbeiten immer auf der Spur vor dem Effekt. Danach wird der Effekt mit seinen Einstellungen neu gerechnet, und beides ändert sich in einem Schritt. Dasselbe gilt für **Durch zeitgleiches Audio ersetzen** und **Rohspur wiederherstellen**. Wer dieses Rechnen abbricht und den Dialog schließt, behält die Spur ohne die neue Reparatur. Der dynamische EQ, das Zusammenführen, die Stimmänderung und KI-Spuren verwenden die Spur mit Effekt.

**Fehlt das Plug-in oder ist Labs aus**, spielt und exportiert der Mixer das fertige Ergebnis weiter. Der Kanal nennt den Grund, und die Werkzeuge, die den Effekt neu rechnen müssten, fehlen im Menü. Entfernen geht immer.

Technisch ist das Ergebnis eine Ersatzspur wie bei einer Reparatur, die Mischfassung nennt nur ihre Rolle in `replacement`. Woraus sie entstand und die Einstellungen des Plug-ins stehen in der Spalte `stem_layers.effect`, die nur `stems/effect.rs` beim Rechnen schreibt. Eine Mischfassung von Agenten, vom Telefon oder aus einem anderen Projekt kann deshalb keinen Effekt mitbringen oder starten. Ergebnisse, die keine gespeicherte Mischfassung und kein wartender Export nennt und aus denen kein anderes Ergebnis entstand, löscht die App beim Schließen des Mixers und beim Start. Solange der Mixer offen ist, bleiben sie für Rückgängig und Wiederholen erhalten.

## Daten und Schnittstellen

SQLite speichert Quell-Hash, Quellbereich, Engineversion, Modellrevision, Parameter, Ergebnisstatus, Spuren, Mischfassungen und Exportverlauf. Die zugehörigen Dateien liegen unter `stems/` im Anwendungsdatenverzeichnis. Projektordner in der Bibliothek dienen zur Ablage der Metadaten. Die Modelle liegen im konfigurierten Modellordner unter `stem-separation/`. Die gemeinsame Warteschlange verarbeitet Generierung, Trennung und Export nacheinander. Beim Neustart bleiben wartende Aufträge erhalten. Unterbrochene, fehlgeschlagene und abgebrochene Trennungen lassen sich in der Projektliste wiederholen oder entfernen. Beim nächsten App-Start werden nicht mehr referenzierte Importkopien freigegeben.

Die gekoppelte Smartphone-Oberfläche startet Trennung für Bibliothekstitel, zeigt Aufträge, spielt Stems ab und lädt Exporte. Die authentifizierte API verwendet `/api/stems/` mit verwalteten Song-, Projekt- und Export-IDs. Über MCP lassen sich Trennmodelle einrichten, Ausschnitte von Songs oder lokalen Dateien trennen, Kanäle mischen und gespeicherte Fassungen exportieren. [MCP-Ablauf mit Beispielen](mcp.md#vom-song-zum-stem-mix)

## Prüfen

Reguläre Tests verwenden synthetische Signale. Die explizit aktivierte Rust-Prüfung führt echte Trennungen durch und benötigt die vier Modelldateien der oben angegebenen Revisionen sowie eine vorbereitete Laufzeit. Für die separate Python-Umgebung wird das Verzeichnis `runtime` neben den Modelldateien erwartet. Für Apple Silicon verweist `MUSIC_STEM_QA_RESOURCES` auf das Verzeichnis oberhalb von `engine/pytorch` oder `engine/providers/audio.cpp`. Setze für den rein nativen Test `MUSIC_STEM_QA_NATIVE=1` und verwende einen Ressourcenordner, der nur audio.cpp enthält. `MUSIC_STEM_QA_SUPERVISOR` enthält den absoluten Pfad zur gebauten Supervisor-Binärdatei.

```sh
MUSIC_STEM_QA=/path/to/stem-fixtures \
  cargo test --manifest-path src-tauri/Cargo.toml --lib \
  stems::tests::offline_separation -- --ignored --nocapture
```

Mit `MUSIC_STEM_QA_DOWNLOAD=1` setzt der Test einen echten Hub-Download ab einer lokalen Teildatei fort. Mit `MUSIC_STEM_QA_MODEL=htdemucs-6s` prüft derselbe Test die Sechsspurvariante. Der Test lädt die Gewichte aus dem lokalen Modellordner, startet die gemeinsame Warteschlange, prüft die Zeitbasis und exportiert nach einem Neustart und Entfernen der Modelle. Die allgemeinen Testläufe benötigen keine Modellgewichte. Die Geräteauswahl und die Segmentprüfung des Adapters testet `python3 -m unittest discover -s scripts/desktop/stems-runtime` ohne PyTorch.

`npm run test:vst3-mixer` schickt auf Macs mit Apple Silicon und unter Windows x64 eine Spur durch den echten [VST-3-Host](../engines/vst3-host/README.md), ohne Fenster und Ton. Zweimal gerechnet ergibt dieselbe Datei. Das gilt für das verwendete Beispiel-Plug-in `mda DubDelay`, nicht für jedes Plug-in. Die normalen Tests in `stems/effect/tests.rs` ersetzen den Host.

### Geprüfte Ergebnisse

Auf macOS 26.6.2 auf Apple Silicon wurden das PyTorch-Enginepaket und der Demucs-Plug-in-Build geprüft. HTDemucs lief mit dem Schnellprofil, HTDemucs 6s mit dem Standardprofil. Die reale Quelle war ein synthetisches Monosignal bei 48 kHz. Beide Läufe prüften Stereo bei 44,1 kHz sowie die originale Quellposition, Framegleichheit, die unveränderten Rohspuren und den Export nach Neustart und Modell-Deinstallation. Die Läufe prüften außerdem Abbruch während der Inferenz, ein unveränderliches Export-Snapshot, Hinzufügen einer ausgerichteten Spur, Hash-basierte Neuzuordnung, Revisionswechsel bei einem aktiven Auftrag, 24-Bit-PCM in Mono bei 48 kHz, MP3 und das ZIP-Manifest. Der Downloadtest mit Hugging Face setzte bei einem 2-MiB-Teilstück an und prüfte Konfiguration und Gewichte.

Die Rust-Tests decken unter anderem beschädigte Teil-Downloads, fehlende oder nicht ausgerichtete Ausgaben, gemeinsame Modellartefakte, die Wiederherstellung nach Unterbrechungen sowie die Authentifizierung für Smartphone und MCP ab. Die Frontend-Tests prüfen den Batch-Assistenten sowie den gemeinsamen Takt für Start, Pause, Seek, Loop und A/B. Sie prüfen auch Mehrfach-Solo und Vorrang von Stumm.

#### Metal-Beschleunigung (MPS)

Gemessen wurde am 28.11.2026 auf einem MacBook Pro mit Apple M5 Pro, 64 GB RAM und macOS 26.6.2. Grundlage war das installierte PyTorch-Enginepaket von Build 292 mit PyTorch 2.7.1 und Demucs 4.0.1. Der Runner lief über den Plug-in-Einstiegspunkt `stem-runner` ohne App-Sandbox. Quelle war derselbe 200 Sekunden lange generierte Song mit Gesang (48 kHz, Stereo, 16 Bit), Überlappung 0,25, ohne Zeitversatz. Alle Läufe verwendeten die geprüften Gewichte aus dem App-Modellordner.

- **Operatoren:** HTDemucs und HTDemucs 6s laufen ohne `PYTORCH_ENABLE_MPS_FALLBACK` vollständig auf MPS, einschließlich STFT und iSTFT.
- **Unveränderter CPU-Pfad:** Mit `MUSIC_STEM_DEVICE=cpu` sind die Ausgaben bitgleich zum ausgelieferten Runner.
- **Fehler im Metal-Backend:** Ohne Prüfung waren einzelne Segmente sporadisch verfälscht, mit Abweichungen bis 0,012 gegenüber der CPU. Wiederholte Forward-Durchläufe eines 7,8-Sekunden-Segments lieferten in bis zu 12 % der Fälle falsche Werte. Isoliert trat der Fehler bei `GroupNorm` und bei `mean` über etwa 8 Millionen Werte auf, mit relativen Fehlern bis 94 %. Unter paralleler GPU-Last der Oberfläche stieg die Fehlerrate.
- **Mit Segmentprüfung:** In 24 vollständigen Läufen wichen alle Spuren höchstens 4,4 · 10⁻⁶ von der CPU-Referenz ab, bei einem Signal-Rausch-Abstand von mindestens 90 dB. Framezahl und Zeitbasis waren identisch.
- **App-Pfad:** Die explizit aktivierte Rust-Prüfung lief mit dem angepassten Paket über die Supervisor-Binärdatei und die gemeinsame Warteschlange. Beide Modelle bestanden sie auf MPS und mit `MUSIC_STEM_DEVICE=cpu`, mit Zeitversatz, eigener Segmentlänge und Trennung in einem Zeitfenster.

| Profil (200 s Quelle) | CPU, ausgelieferter Runner | MPS mit Segmentprüfung |
| --- | --- | --- |
| HTDemucs, Standard | 62 bis 67 s | 18 bis 32 s |
| HTDemucs, Schnell | 89 bis 95 s | 31 bis 76 s |
| HTDemucs 6s, Standard | 47 bis 55 s | 22 bis 42 s |

Die Zeiten umfassen Modellstart, Trennung und das Schreiben der Spuren. Der Gewinn hängt davon ab, wie viele Segmente die Prüfung verwirft. Ohne Prüfung brauchte MPS 11 bis 18 Sekunden. Das Schnellprofil ist bei langen Titeln langsamer als das Standardprofil, weil es mehr und kürzere Segmente verarbeitet. Nicht geprüft wurden der Lauf in der signierten App-Sandbox, andere Apple-Chips wie der M4 aus dem Testbericht, Macs mit 16 GB RAM, ältere macOS-Versionen und lange Titel mit Zeitversatz.

#### HTDemucs über audio.cpp und Metal

Mit dem Paket **audio.cpp** kannst du beide HTDemucs-Modelle ohne Python und PyTorch installieren und offline nutzen. Auf Apple Silicon rechnet es über Metal, unter Windows x64 und Linux x64 auf der CPU. Das Standardprofil verwendet Fenster von 7,8 Sekunden und 25 Prozent Überlappung. Damit funktionieren auch Vorschau und eine neue Vier-Spur-Trennung beim Mastern.

Ist nur audio.cpp installiert, zeigt der Assistent das Standardprofil an. Für andere Segmentlängen, Überlappung, Zeitversatz, Überblendung, Worker oder Gerätewahl brauchst du PyTorch. Die App lädt es bei einer Trennung nie automatisch nach. Scheitert audio.cpp ohne PyTorch, erhältst du den Fehler des nativen Laufs.

Mit beiden Paketen gilt auf Apple Silicon deine gespeicherte Wahl unter **Einstellungen → Modelle → Trennmodelle**. Die Voreinstellung ist PyTorch. Unter Windows und Linux ist immer PyTorch voreingestellt, weil audio.cpp auf der CPU langsamer rechnet. Du kannst im Assistenten für jeden Auftrag anders wählen. Scheitert audio.cpp, übernimmt das installierte PyTorch. Die Projektliste zeigt den Wechsel an. Das Ergebnis enthält die verwendete Engine und das Backend. Die App protokolliert den Grund in `logs/stem-separation.log`.

Ältere Versionen haben die gewählte Engine auch dann im Auftrag gespeichert, wenn das Modell oder die Einstellungen PyTorch brauchten. Bei wartenden Aufträgen und **Erneut versuchen** verwendet die App in diesem Fall das installierte PyTorch. Das gilt auch, wenn du audio.cpp inzwischen entfernt hast. Neue Aufträge mit einer ausdrücklich unpassenden Engine lehnt die App vor dem Einreihen ab.

audio.cpp v0.9.7 enthält die Korrektur für Metal-Normalisierung bei unvollständigen SIMD-Gruppen und die Korrektur für den F32-Matmul-Opt-in auf GPUs mit Metal-Tensor-API. HTDemucs verwendet den F32-Opt-in upstream derzeit nicht. [Release v0.9.7](https://github.com/0xShug0/audio.cpp/releases/tag/v0.9.7) · [Normalisierung #1373](https://github.com/0xShug0/audio.cpp/pull/1373) · [F32-Matmul #1437](https://github.com/0xShug0/audio.cpp/pull/1437)

Die App prüft Größe, SHA-256 und Konfiguration vor der Aktivierung. Ohne PyTorch prüft Rust im Safetensors-Kopf auch die Konstruktorparameter sowie Namen, Typen, Formen und Bytebereiche der Tensoren gegen die beiden geprüften Revisionen. Dann trennt audio.cpp ein 250 ms langes Testsignal. Jede Rolle muss eine lesbare, endliche und nicht stumme Stereo-Float-WAV in der erwarteten Länge liefern. Erst danach wechselt die aktive Revision. Mit PyTorch bleibt dessen strikte Ladeprüfung erhalten.

Rust schneidet die Quelle an den gewählten Frames zu und rechnet wie beim Spurimport auf 44,1 kHz Stereo um. Der Filter unterscheidet sich bei anderen Eingangsfrequenzen von torchaudio. Der Launcher schreibt alle benannten Spuren als 32-Bit-Float-WAV. Rust verteilt den gemeinsamen Gleichanteil auf alle Modellspuren und bildet daraus blockweise Instrumental, `no_*` und Rekonstruktionsdifferenz. Auch bei einer Teilauswahl zählen alle Modellspuren.

##### Test ohne PyTorch am 28.12.2026

Debug-App auf einem M1 Pro mit 32 GB, macOS 27.2.1, audio.cpp aus Build 996. Die synthetische Stereoaufnahme mit unterschiedlichen Gleichanteilen, Tönen und Impulsen hat 432.003 Frames bei 48 kHz. Die Zeit umfasst Einreihen bis Abschluss samt allen Ausgaben, ohne Installation. Der Speicherwert ist der höchste vom System gemeldete physische Speicherbedarf des Engine-Prozesses (`ri_lifetime_max_phys_footprint`).

| Modell | 3 s Vorschau | Ganzes Projekt | Spitze der Engine | SNR je Modellspur zum bisherigen Metal-Weg |
| --- | ---: | ---: | ---: | ---: |
| HTDemucs | 1,75 s | 2,82 s | 438 MiB | 41,51 bis 60,34 dB |
| HTDemucs 6s | 2,78 s | 4,94 s | 526 MiB | 42,18 bis 63,32 dB |

Alle Rollen haben 396.903 Stereo-Frames. Beim Vergleich mit der bisherigen Vor- und Nachbereitung auf demselben Metal-Backend lag der beste Versatz jeder Spur bei 0 Frames. Die leise Klavierspur erreichte einschließlich Gleichanteil 42,86 dB und ohne Gleichanteil 21,41 dB. Die größte absolute Sampleabweichung beim Klavier betrug 0,0000972. Die Summe aller Modellspuren und der Differenz wich um höchstens 9,32 × 10⁻⁸ vom jeweiligen Projektaudio ab. Beide Rohspur-Exporte nach Neustart waren bytegleich mit den gewählten Spuren. Geprüft sind auch Abbruch und eine neue Vier-Spur-Trennung beim Mastern. Das Testprofil enthielt kein PyTorch, die Ladeprotokolle zeigten nur den nativen Trennadapter.

Bei einem zweiten synthetischen Test mit HTDemucs 6s und 44,1 kHz entfiel die Umrechnung. Alle 176.400 Stereo-Frames des Originals und aller 13 Ausgaben stimmten Sample für Sample mit dem bisherigen Metal-Weg überein. Nach einer Unterbrechung während der Trennung ließ sich der Auftrag nach dem Neustart wiederholen. Die Messungen prüfen das Rechenergebnis. Sie sagen wenig darüber aus, wie gut sich ein echtes Klavier isolieren lässt.

##### Früherer Vergleich mit dem Python-Runner

Am 1.12.2026 auf einem M5 Pro mit 64 GB und macOS 26.6.2 gemessen. Eingang war der 20 Sekunden lange Mix „Falcon 69“ von The Easton Ellises (CC BY-NC-SA), als 48-kHz-Stereo-WAV dekodiert. Die Zeit umfasst Plug-in-Start, Zuschnitt, Resampling, Modelllauf und WAV-Ausgabe. Verglichen wurde mit PyTorch 2.7.1 auf CPU und mit Segmentprüfung auf MPS. [Demucs-Hörbeispiele](https://ai.honu.io/papers/htdemucs/index.html)

| Modell | PyTorch CPU | PyTorch MPS | audio.cpp Metal | SNR der nativen Modellspuren zur PyTorch-CPU |
| --- | ---: | ---: | ---: | ---: |
| HTDemucs | 6,01 s | 3,39 s | 2,57 s | 55,9 bis 60,9 dB |
| HTDemucs 6s | 5,72 s | 3,22 s | 3,60 s | 21,3 bis 60,6 dB |

Alle drei Wege lieferten 882.000 Stereo-Frames bei 44,1 kHz. Die gespeicherten Original-Samples waren identisch. Die Summe der nativen Spuren und der Rekonstruktionsdifferenz wich um höchstens 1,3 · 10⁻⁷ vom Original ab. Die Klavierspur von HTDemucs 6s hatte die größte relative Abweichung. Das gesonderte Hardware-Integrationstest-Szenario lief für beide Modelle über den App-Worker und Supervisor mit einem synthetischen Testsignal. Es prüfte Modellinstallation, Wiederaufnahme der Warteschlange, Abbruch, ausgerichtete Ausgaben und Export. Für die native Variante wird der Test mit `MUSIC_STEM_QA_NATIVE=1` und dem vorbereiteten audio.cpp-Paket in `MUSIC_STEM_QA_RESOURCES` aktiviert. Ein weiterer Lauf mit absichtlich defektem Launcher bestätigte den Rückfall auf PyTorch CPU. Mit abgeschalteter Tensor-API lieferte HTDemucs auf dem M5 ebenfalls alle vier Spuren. Die Messung auf einem M4 und der Lauf in einer vollständig signierten App stehen aus.

Die Laufzeitprüfung auf Windows und Linux, manuelle Hör- und Dauertests mit musikalischen Referenzaufnahmen und die Prüfung eines vollständigen notarisierten macOS-Pakets stehen aus. Die zwölf Oberflächensprachen enthalten die zentralen Bedienelemente und Spurrollen. Technische Detailtexte stehen vollständig auf Deutsch und Englisch zur Verfügung.
