# Music Generator

Lokale Musikgenerierung als rahmenlose **Tauri-Desktop-App** für macOS, Windows und Linux. Rust verwaltet Modelle, Warteschlange und Bibliothek. ACE-Step und weitere lokale Engines übernehmen die Musikberechnung.

**Herunterladen und öffnen.** Windows bietet zusätzlich zum portablen ZIP einen MSI-Installer. Der Startassistent lädt die benötigten Modelle und prüft die Hardware. Danach funktioniert die Musikgenerierung offline. ACE-Step läuft ohne separat installiertes Python oder Node.js. Auch HTDemucs und HTDemucs 6s trennen Spuren ohne Python. Nur PyTorch, etwa für MVSep Mega 53, setzt unter Windows und Linux Python 3.12 voraus.

## Projektstatus

**Quellstand 0.6.0** · Stable **CyberTek**, veröffentlicht am 28. Dezember 2026.

[Stable-Downloads](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.5.2) · [Versionshinweise](https://rabbitfiremediacreation.github.io/music-generator-desktop/de/releases/0-5-0/) · [Interaktiver Studio-Rundgang](https://rabbitfiremediacreation.github.io/music-generator-desktop/de/#features)

Für Vorschauversionen gibt es zwei Kanäle. [Dev](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases?q=develop&expanded=false) folgt Änderungen auf `develop`, wo die nächste Version entsteht. [Nightly](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases?q=daily&expanded=false) erscheint täglich als **Daily**. Die Web-App wird im Repository [music-generator](https://github.com/rabbitfiremediacreation/music-generator) weiter gepflegt.

## Oberfläche

![Create im Classic-Theme mit Jazz-Prompt und lokaler Bibliothek](docs/screenshots/fairydust/create.webp)

*Create im Release-Frontend von 0.3.0 mit Beispieldaten. Über die Seitenleiste wechselst du zu Remix, Mix und Warteschlange.*

## Herunterladen und starten

| Plattform | Bundle |
| --- | --- |
| macOS 14+, Apple Silicon | DMG und ZIP mit `Music Generator.app` |
| Windows 10/11, x64 | MSI-Installer oder portables ZIP mit EXE, Engine und WebView2 |
| Linux x64, Ubuntu 22.04 oder kompatible neuere Distribution | AppImage mit Vulkan/CPU-Engine, separate CUDA-Ausgabe für NVIDIA |

**Installationsvideos (0.2.0):** [macOS](https://youtu.be/CmuYYZ2FmKg) · [Windows (MSI oder ZIP)](https://youtu.be/6hWMa5771I8)

**Video zu 0.3.0 „fairydust“:** [Remix, Spurtrennung und Mixer im Überblick](https://youtu.be/31z7_N-XWLc)

Für Intel-Macs bleibt [0.4.1](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.4.1) die letzte Version. Installierte Intel-Versionen laufen weiter und melden bei der Update-Prüfung 0.4.1 als aktuell.

Lokal gebaute Pakete liegen in `release/`. [Veröffentlichte Downloads und Vorschau-Builds](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases)

**Windows-Startfehler in 0.1.2:** Bei `state not managed for field startup` auf [v0.1.3](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.1.3) oder neuer aktualisieren. Dessen Windows-ZIP und MSI enthalten den Fix aus [PR #49](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/49), der den Startup-State vor dem Erzeugen der Fenster registriert. [Download-Anleitung, weitere Testbuilds und Abgrenzung zum schwarzen Hauptfenster](docs/desktop.md#windows-startup-error-in-012).

## Engines und Voraussetzungen in 0.5.2

Unter **Einstellungen → Modelle → Engines** kannst du Engines herunterladen, aktualisieren oder aus einer passenden ZIP installieren. Die Modellauswahl berücksichtigt die installierte Engine, die Plattform und die Hardware.

| Funktion | Plattform | Voraussetzungen |
| --- | --- | --- |
| ACE-Step 1.5 (`acestep.cpp`), Standard und XL | Apple Silicon, Windows x64, Linux x64 | Apple Silicon mit Metal/CPU, Windows mit Vulkan/CPU oder CUDA, Linux mit Vulkan/CPU oder separatem CUDA/CPU-Bundle. Das kleinste empfohlene Q8_0-Standardprofil mit 0.6B-Sprachmodell braucht laut App-Schätzung rund 7,1 GiB RAM, das entsprechende XL-Profil rund 10,4 GiB und für eine Grafikkarte mindestens 8 GiB VRAM. Integrierte Grafik wie die Radeon 780M rechnet deutlich langsamer, dort empfiehlt die App nur das kleinste Profil. [Empfehlungen je Hardware](docs/model-picker.md#ace-step-hardware-recommendations) Größere Modelle und längere Songs können mehr Speicher brauchen. |
| HeartMuLa, Stable Audio 3 und MuLaCover (`audio.cpp`) | Apple Silicon, Windows x64 und Linux x64 | Apple Silicon: Metal und je nach Modell und Präzision 16 bis 48 GiB gemeinsamer RAM (berechnet, auf kleineren Macs noch nicht getestet). Windows und Linux: Vulkan, 16 GB RAM und eine Grafikkarte mit 6 bis 24 GB VRAM, für HeartMuLa F32 zusätzlich 32 GB RAM. [Grenzen je Modell](docs/model-picker.md#windows-and-linux-targets) Je nach Modell für Gesang, Instrumentals, Soundeffekte oder Audio-Remixe. |
| YuE2 3B (`yue2.cpp`) | Apple Silicon, Windows x64 und Linux x64 | Apple Silicon: Metal und mindestens 16 GiB gemeinsamer RAM für die quantisierten Profile oder 20 GiB für BF16. Windows und Linux: Vulkan, 16 GB RAM und eine Grafikkarte mit 8 GB VRAM, für BF16 12 GB. |
| Mimetic A0 (PyTorch-Enginepaket) | Apple Silicon | Kurze Audioclips mit Metal und mindestens 16 GiB RAM. |
| Text2midi | Apple Silicon, Windows x64 und Linux x64 | Rechnet auf der CPU und braucht einen Rechner mit 8 GB RAM. Auf Apple Silicon gehört es zum PyTorch-Enginepaket, unter Windows und Linux ist es ein eigenes Enginepaket. |
| Magenta RealTime 2 (MLX) und AudioCraft (MusicGen Small, MAGNeT Small 30s) | Apple Silicon, optionale Vorschau-Engines | Mindestens 16 GiB gemeinsamer RAM (berechnet, auf kleineren Macs noch nicht getestet). Magenta verwendet MLX auf der GPU, AudioCraft die CPU. Die Desktop-CI baut beide Engines für Apple-Silicon-PRs und andere Vorschau-Builds. |
| DiffRhythm 2 (PyTorch CUDA) | Linux x64, optionaler Evaluationsbuild | NVIDIA-GPU mit funktionierendem CUDA und separat installiertem Evaluations-Enginepaket. Hardwareabnahme und belastbare RAM-/VRAM-Mindestwerte stehen aus. |
| Demucs und MVSep Mega 53 (Stem-Separation) | Apple Silicon, Windows x64, Linux x64 | HTDemucs und HTDemucs 6s laufen im Standardprofil mit dem Enginepaket audio.cpp, auf Apple Silicon über Metal, unter Windows und Linux auf der CPU. MVSep Mega 53 und eigene Einstellungen brauchen PyTorch: Apple Silicon nutzt dafür das gemeinsame PyTorch-Enginepaket mit Metal (MPS) und CPU, Windows und Linux benötigen Python 3.12 mit `venv` für die private CPU-Laufzeit. Eine optionale CUDA-12.8-Laufzeit setzt eine passende NVIDIA-GPU voraus. Die Hardwareabnahme für CUDA steht aus. [Hardware und Messwerte](docs/stem-separation.md#mvsep-mega-53) |
| Cover-Art (SDXS-512 DreamShaper) | Apple Silicon ab macOS 26, Windows x64, Linux x64 | macOS verwendet den mitgelieferten Helfer mit Metal oder CPU, Windows und Linux die mit dem Modell installierte Engine mit Vulkan oder CPU. Unter Linux sind glibc ab 2.43 und libstdc++ mit `GLIBCXX_3.4.32` erforderlich. Die App prüft Betriebssystem und Engine, der RAM-/VRAM-Bedarf hängt vom gewählten Backend ab. |

**Kaum auf echter Hardware getestet:** HeartMuLa, Stable Audio 3, MuLaCover, YuE2 und Text2midi sind unter Windows und Linux freigeschaltet. Die CI baut und startet die Engines dort, hat aber keine Grafikkarte. Die Speichergrenzen sind berechnet. Eine Rückmeldung bestätigt YuE2 3B Q8_0 und Stable Audio 3 Medium unter Windows auf einer RTX 4070. Weitere Rückmeldungen mit Betriebssystem, Grafikkarte und Log helfen uns, sie zu bestätigen.

ACE-Step ist die reguläre Musik-Engine auf Windows und Linux. Für CUDA unter Windows braucht das Enginepaket eine kompatible NVIDIA-GPU ab Compute Capability 7.5 sowie passende Treiber und CUDA-Bibliotheken. Die Linux-CUDA-Ausgabe braucht eine unterstützte NVIDIA-GPU und einen Treiber ab 570.124.06. [Backend-Details und Hardwaretests](docs/backend-status.md#untersuchter-windows-build) · [Linux-Buildvarianten](docs/desktop.md#linux-build-variants)

Der [Modellkatalog](models/catalog.json) enthält 25 zusätzliche Profile. 23 haben reguläre Apple-Silicon-Ziele mit Mindestwerten zwischen 8 und 48 GiB RAM, 19 davon zusätzlich Ziele für Windows x64 und Linux x64. DiffRhythm 2 hat ein separates Linux-Evaluationsziel. MiniMax-Music3 bleibt bis zur Lizenz- und Offline-CUDA-Abnahme gesperrt. Dazu kommen sieben Profile für ACE Music v1 Flash, vier für Apple Silicon, davon zwei mit einer experimentellen eigenen Engine, und drei für NVIDIA-Karten unter Linux. Unter Windows bietet die App Flash vorerst nicht an ([#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502)). Im [ModelPicker](docs/model-picker.md#ram-estimates-for-native-profiles) stehen RAM-Schätzungen für die Modellwahl. Die Plattformanforderungen in den Modellkarten geben die Grenzen für die Aktivierung an.

### ACE Music v1 Flash (optional)

Neu in 0.5.0. Das Modell stammt von [ACE Music](https://acemusic.ai) und rechnet vollständig auf deinem Gerät. Du stimmst in der App der Community License samt Acceptable Use Policy zu und lädst die Gewichte danach direkt aus dem [offiziellen Repository](https://huggingface.co/ACE-Music/ACE-Music-V1-Flash). Dieses Projekt verteilt sie nicht.

| Plattform | Stand |
| --- | --- |
| macOS, Apple Silicon ab 24 GiB RAM, mit der experimentellen Engine ab 16 GiB (auf einem solchen Mac noch nicht getestet) | Als signiertes Enginepaket vorgesehen. Ein Song aus dem signierten Paket ist noch nicht geprüft. |
| Linux x64, NVIDIA ab 7,5 GB VRAM | Implementiert, noch nicht auf echter Hardware getestet ([#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412)). |
| Windows x64 | Vorerst nicht verfügbar, weil die Windows-Sicherheit den Dienst des Herstellers meldet. Das wird geklärt ([#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502)). |

Für Apple Silicon gibt es zusätzlich eine [experimentelle Engine ohne Python](docs/ace-music-flash.md#experimentelle-engine-ohne-python) mit denselben Funktionen. Auf einem M5 Pro brauchte sie für denselben Song 42 % weniger Zeit ab Programmstart und 17 bis 18 % weniger bei geladenem Modell, bei 2 bis 4 GB mehr Speicher. Sie ist ein eigenes Enginepaket.

[Installation, Grenzen und Lizenzpflichten](docs/ace-music-flash.md)

## Funktionen

- Oberfläche in zwölf Sprachen, Bibliothek, Suche, Favoriten, Ordner und 1–10 Varianten pro Auftrag.
- Echtzeit-Fortschritt mit Modellladephasen, Sprachmodell, gemessenen DiT-Schritten und VAE-Decodierung.
- Länge, BPM, IT, VAR und Versionen bleiben beim nächsten Start erhalten, auch nach Songübernahme oder Audioanalyse. **Grundeinstellungen zurücksetzen** stellt 90 Sekunden, BPM Auto, die hardware- und modellabhängige IT-Empfehlung (CPU oder unbekannt: höchstens 30), VAR 0,85 und 2 Versionen wieder her. Titel, Prompt, Stil und Lyrics werden dafür nicht gespeichert.
- **IT und VAR (ACE-Step):** IT sind die Iterationen der Klangerzeugung im unterstützten Bereich 1–200 (auf CPU oder bei unbekanntem Rechengerät höchstens 30 als Standard, auf GPU die Modellempfehlung, bei Standard/XL 80), VAR die Varianz des Sprachmodells (Standard 0,85). Mehr Schritte brauchen mehr Zeit; höhere Varianz erzeugt freiere Ergebnisse, niedrigere hält sich enger an Stil und Prompt. Erfindet das Sprachmodell die Lyrics selbst, also bei leerem Textfeld, wird die Varianz für diesen Durchgang auf 0,85 begrenzt — bei 1,2 driftete es in Messungen zwischen Sprachen und Schriften. Für andere Modellfamilien zeigt der ModelPicker eine ausdrückliche Schritte-Empfehlung. Historische Songanfragen bleiben erhalten; für neue Aufträge, Varianten und Wiederholungen werden bis zu 200 Schritte tatsächlich ausgeführt. Gültige gespeicherte Formularwerte bleiben erhalten. Ältere Ergebnisse behalten die damals tatsächlich ausgeführten Schritte; eine frühere Begrenzung auf 100 wird nicht nachträglich als 120 oder 200 ausgegeben. Ab 30 Iterationen auf CPU oder bei unbekanntem Rechengerät werden der IT-Regler rot und Laufzeithinweise sichtbar. Über 30 erscheint standardmäßig ein Dialog mit „Mit 30 starten“, „Trotzdem starten“ und „Abbrechen“. „Diese Entscheidung merken“ speichert die automatische Begrenzung auf höchstens 30 oder den unveränderten Start ohne Rückfrage; unter Einstellungen → Generierung → Verhalten bei hohen CPU-Iterationen lässt sich das jederzeit ändern. Niedrigere Werte bleiben erhalten. Rote Markierung und Hinweise bleiben unabhängig von der gemerkten Antwort ab 30 sichtbar. Auch beim Wiederholen wird gewarnt; „Mit 30 starten“ erstellt dabei einen neuen Song. „Sprachmodell: Nur CPU“ allein ist kein CPU-Betrieb der Klangerzeugung. Für einen ersten CPU-Versuch empfehlen wir 10 Sekunden Musik.
- **Mastering auf Knopfdruck:** Der Button **Master** an jedem fertigen Song öffnet vier Presets, einen Spektralfilter und die Wahl zwischen Stereosumme und getrennten Spuren mit anpassbarem Mix. Original und Master lassen sich gleich laut vergleichen, das Original bleibt erhalten. [Ablauf und Speicherbedarf](docs/mastering.md)
- Mikrofonideen und Audioanalyse, Waveform-Player und native Audio-, Text- und ZIP-Exporte.
- Gewünschte Songlänge von 10 Sekunden bis 10 Minuten. Bibliothek und Player zeigen die aus der WAV-Datei gemessene Dauer; vorhandene WAVs werden ebenfalls geprüft, ohne die ursprünglichen Songanfragen umzuschreiben. Deutlich zu kurze Sprachmodell-Ausgaben und solche, die bei leerem Textfeld trotz gewünschtem Gesang ohne Text bleiben, erhalten vor der einmaligen Synthese höchstens einen zusätzlichen Sprachmodellversuch. Bleibt eine erhebliche Abweichung bestehen, zeigt der Song einen Hinweis mit Soll- und Ist-Dauer. Es werden keine Stille oder Audioschleifen angehängt. Oberhalb von fünf Minuten gibt es Hinweise auf hohen Zeit- und Speicherbedarf. Lange Songs sind auf Rechnern mit 8 GB noch nicht praktisch geprüft.
- Sprachmodell wahlweise automatisch oder nur auf CPU; die Synthese kann weiterhin die Grafikkarte nutzen.
- **Rechen-Backend sichtbar:** Im Studio steht das geprüfte verfügbare Backend (zum Beispiel Metal) schon vor der ersten Generierung kompakt neben der Sprache. Tooltip und zugänglicher Text unterscheiden Bereitschaft und später anhand aktueller Engine-Logs bestätigte Ausführung. Sprachmodell und Klangerzeugung bleiben getrennt, mit belegbaren Gründen für CUDA-Ausweichlösungen oder CPU-Auswahl. Noch ungetestete Komponenten bleiben ausdrücklich unbestätigt. Details und Windows-/GTX-1060-Buildnachweise: [Rechen-Backend und CUDA-Kompatibilität](docs/backend-status.md).
- **Musik aus Bildern** erzeugt aus ein bis fünf Bildern zwei bearbeitbare Vorschläge für ein Instrumentalstück. Unter **Einstellungen → Modelle → Text & Bild** kannst du das optionale Modell Qwen3-VL 2B mit **Installieren und aktivieren** herunterladen (rund 1,55 GB), deaktivieren oder löschen. Danach erscheint bei einem passenden Musikmodell in der Prompt-Zeile **Musik aus Bildern**. Dort wählst und ordnest du die Bilder und klickst auf **Musik vorschlagen**. Erst **Generieren** startet die Musikproduktion. Die Analyse läuft lokal, auch für das [DaVinci-Resolve-Plugin](https://github.com/rabbitfiremediacreation/music-generator-davinci-resolve-plugin) über [MCP](docs/mcp.md#musik-aus-bildern).
- **Automatische Songtitel:** Titel leer lassen; ein kleines gemeinsames lokales Textmodell benennt den fertigen Song für ACE-Step. Lyrics und deren Sprache haben Vorrang vor dem Prompt. Scheitert die Benennung nach erfolgreicher Audiogenerierung, wird ein kurzer Zufallstitel gespeichert und ein Hinweis angezeigt. Rund 640 MB zusätzlicher Download im Assistenten oder ModelPicker; danach offline. Eigene Titel und vorhandene Songs bleiben erhalten.
- **Modelle wählen:** Direkt in der Creator-Ansicht bietet ein Drop-down die Hardware-Empfehlungen für Standard und, bei ausreichendem Arbeits- und Grafikspeicher, XL. Bereits geprüfte lokale Modelle lassen sich dort ohne Download wechseln. Erweiterte Auswahl, Prüfung und Downloads stehen unter Zahnrad › **Modelle** › **Musikerzeugung** › **Modell hinzufügen** bereit. Installierte Modelle erscheinen mit Status und Speicherbedarf in derselben Ansicht. Das passende Sprachmodell wird automatisch zugeordnet. Unter Zahnrad › **Allgemeines** › **App-Einstellungen** › **Expert Mode** lässt sich der vollständige Katalog mit weiteren Familien, Turbo-Modellen, Sprachmodellgrößen und Quantisierungen freischalten. Die Einstellung ist standardmäßig aus, wird gespeichert und wirkt ohne Neustart. Fortsetzbare Downloads werden per SHA-256 geprüft. Details: [Modellauswahl](docs/model-picker.md).
- **Handy-Zugriff:** Die native iPhone-App oder die mobile Web-App/PWA steuert Bibliothek, Wiedergabe, Generierung und Audioanalyse im lokalen Netzwerk. Unter Zahnrad › **Handy-Zugriff** einschalten, das lokale Zertifikat prüfen und vertrauen und per QR-Code über HTTPS verbinden. Rechner und Desktop-App müssen aktiv bleiben. [Einrichtung und Grenzen](docs/phone-access.md).
- **Einstellungen nach Themen:** Die Kategorie **Modelle** bündelt Engines, Musikerzeugung, Text & Bild und Trennmodelle. Generierung, Bibliothek & Export, Darstellung, Handy-Zugriff, MCP & Integrationen, Problem melden und Über die App haben eigene Seiten. Modellwechsel und Verbindungen werden direkt angewendet; andere Änderungen über **Speichern** übernehmen.
- Übernahme einer alten Installation; Originaldaten bleiben erhalten.
- Modelle und Songs außerhalb der App, mit wählbaren Speicherorten. Updates durch Austausch des Bundles.
- macOS App Sandbox mit gespeicherten Ordnerfreigaben und vererbter Sandbox für die Engine.
- **Agentische Steuerung per MCP:** In den Einstellungen ein- und ausschaltbarer TCP-Dienst für diesen Rechner oder das lokale Netzwerk für Modellwahl pro Song, Generierung, Varianten, Qualitätsstufen, Mastering, Warteschlange, Bibliothek, Einstellungen, Audioanalyse, Stem-Separation, Mixer, Import und Export. Streamable HTTP mit Zugriffsschlüssel und kopierbarer HTTP-Client-Konfiguration nutzt denselben Zustand wie die Desktop-App; eine lokale stdio-Brücke bleibt optional. Einrichtung und Werkzeuge: [MCP-Anleitung](docs/mcp.md).
- **Problem melden:** Unter **Einstellungen → Problem melden** kopierst du eine Vorlage mit App-Version, Rechner, Einstellungen und den letzten Fehlern und fügst sie in ein [neues Issue auf GitHub](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/new) ein. Die App sendet nichts. Mit dem Schalter **Debug-Funktionen für MCP** unter **Labs** kann auch ein [Coding-Agent den Fehler untersuchen](docs/mcp.md#fehler-untersuchen-und-melden) und ein Issue entwerfen.

## Erster Song

1. Das passende Bundle herunterladen, entpacken und öffnen. Unter Windows EXE, `engine` und `WebView2` zusammenlassen. Unter Linux die AppImage zunächst ausführbar machen. Einzelheiten stehen in der [Desktop-Anleitung](docs/desktop.md#start).
2. Im Startassistenten Sprache, Modell- und Song-Ordner sowie ein Modellprofil auswählen. Optional eine bestehende Bibliothek importieren. Downloads und Prüfungen abschließen; spätere Starts öffnen das Studio direkt, die Engine startet bei Bedarf.
3. Im Modell-Drop-down der Creator-Ansicht zwischen den empfohlenen Standard-/XL-Profilen wählen; XL erscheint nur bei ausreichendem Arbeits- und Grafikspeicher und nicht bei integrierter Grafik. Das empfohlene Sprachmodell steht fest. Der vollständige Katalog ist im **Expert Mode** verfügbar.
4. **Prompt und Stil** eingeben, zum Beispiel „nächtliche Autofahrt durch eine Neonstadt, langsam und hypnotisch“ und „trip hop, dark, dub bass“. Die Würfel liefern Vorschläge. Einen eigenen Titel eingeben oder das Feld für einen automatisch erzeugten Titel leer lassen.
5. **Länge, BPM und Lyrics** festlegen. Standard ist Instrumental; im Lyrics-Bereich eigenen Text eingeben oder automatische Lyrics aktivieren. Unter **Erweitert** stehen unter anderem Iterationen, Varianz, Tonart und Takt bereit.
6. **Versionen** auswählen und **Generieren** drücken. Die Warteschlange verarbeitet die Songs nacheinander und zeigt die Berechnungsphasen an.

Bei ACE-Step legt ein fester Seed unter **Erweitert** die Seeds für Sprachmodell und Klangerzeugung fest. Für Wiederholungen dieselbe Eingabe, dieselben Modelle, dieselbe Engine-Version und dieselben Rechen-Backends verwenden. Auch dann kann das Audio abweichen. Bei leerem Feld erhält jede Version einen zufälligen Song-Seed. [Details zum Wiederholen einer Generierung](docs/desktop.md#repeat-a-generation-with-a-seed)

Beim Ausschalten des Expert Mode bleibt eine zuvor aktive erweiterte Modellauswahl erhalten. Neue Aufträge und Wiederholungen damit benötigen den Expert Mode oder eine ausdrücklich übernommene Hardware-Empfehlung. Es gibt keinen stillen Modellwechsel oder automatischen Download beim Umschalten. Bereits angenommene Aufträge werden fertiggestellt, auch nach einem Neustart. Heruntergeladene Modelle, vorhandene Songs, Wiedergabe und Export bleiben erhalten.

## Bibliothek, Vorlagen und Export

- Für **Cover-Art** installierst du unter **Einstellungen → Modelle → Cover-Art** das Bildmodell SDXS-512 DreamShaper (rund 883 MB). Dort kannst du alle fehlenden Cover der Bibliothek erzeugen. Ein abgebrochener Lauf lässt sich dort für die übrigen Tracks erneut starten. Für einen einzelnen Track findest du **Cover-Art erzeugen** unter **•••**. Automatische Cover für neue Tracks aktivierst du unter **Einstellungen → Generierung**. Die Liste zeigt Miniaturen. Beim Überfahren des Covers oder beim Tastaturfokus erscheint das 512 × 512 Pixel große Original. Die PNGs entstehen offline aus Titel und Beschreibung und liegen neben der Audiodatei.
- **Abspielen und verwalten:** Play startet den Waveform-Player. Mit dem Stern favorisieren, über die Suche filtern, Titel umbenennen und Songs in Ordnern organisieren.
- Unter **••• → Song verlängern** stellst du die zusätzlichen Sekunden ein. ACE-Step speichert die längere Version im selben Ordner und lässt das Original unverändert. [So wählst du den Übergang](#song-verlängern)
- **Varianten und Einstellungen:** **+** an einem Song erzeugt eine weitere Variante. Der Pfeil nach oben übernimmt dessen Vorgaben ins Formular; neue Songs speichern auch ihre Modellkombination.
- **Audio exportieren:** Die Bibliothek exportiert Songs ohne Umwandlung, als WAV sowie als MP3 mit 128, 192 oder 320 kbit/s über den mitgelieferten Encoder oder FFmpeg mit `libmp3lame`. AAC mit 192 kbit/s braucht FFmpeg mit AAC-Encoder oder den macOS-Systemencoder. Ogg/Opus mit 160 kbit/s benötigt FFmpeg mit `libopus`. Das Standardformat stellst du unter **Einstellungen → Bibliothek & Export** ein. **Alle laden** und der Ordnerdownload sammeln fertige Audiodateien im ZIP.
- **Lyrics und MIDI exportieren:** **TXT** zeigt vorhandene Lyrics mit Textdownload. Text2midi-Ergebnisse lassen sich als `.mid` speichern.
- **Audio als Anregung:** Eine Datei auf das Wellenform-Logo oben links ziehen oder das Logo anklicken. Die lokale Analyse liefert Vorschläge für Beschreibung, Stil, Tempo und weitere Songparameter.
- **Idee aufnehmen:** Den Mikrofonknopf für eine 5–30 Sekunden lange Aufnahme gedrückt halten und summen, pfeifen oder singen. Beschreibung, Tempo und Tonart dienen als Anregung; die Melodie selbst wird nicht übernommen. Stil und Länge bleiben frei wählbar.

### Song verlängern

Die experimentelle Funktion unterstützt Stereo-WAVs mit 48 kHz und 16 oder 24 Bit PCM. Die neue Version hat immer 16 Bit. Du kannst mindestens eine ganze Sekunde hinzufügen, bis die neue Version zehn Minuten lang ist. Auch wenn du das Ende neu erzeugen lässt, zählt die Verlängerung ab der ursprünglichen Länge. Aus einer Minute werden mit 30 zusätzlichen Sekunden also immer 1:30 Minuten.

- **Leises Ende automatisch kürzen** erkennt Schlussstille und leise Ausklänge. Die neue Version blendet standardmäßig über 200 Millisekunden in die Fortsetzung über.
- **Schnittpunkt wählen** legt fest, wo die Überblendung endet. Mit **Bis zum Schnitt anhören** hörst du beim ausgewählten Bibliothekstitel die letzten fünf Sekunden vor dieser Stelle. Für eine genaue Eingabe doppelklicke auf den Regler oder drücke die Eingabetaste. Du kannst die Überblendung zwischen 0 und 2.000 Millisekunden einstellen.
- **Original vollständig behalten** übernimmt die ganze Aufnahme einschließlich aller Pausen und setzt die Fortsetzung dahinter.

Wenn die Automatik eine gewollte Pause entfernt oder der Song noch hörbar ausklingt, wähle einen eigenen Schnittpunkt. Stimme und Takt können sich im neuen Teil ändern.

### Stem-Separation

Über **In Spuren aufteilen** in der Bibliothek und **Spurprojekte** lassen sich Titel und importierte Audiodateien lokal trennen. Die Laufzeit steht unter **Einstellungen → Modelle → Engines**. Unter **Trennmodelle → Modell hinzufügen** gibt es HTDemucs, HTDemucs 6s und MVSep Mega 53 für bis zu 53 einzeln auswählbare Spuren. [Bedienung, Plattformen und Tests](docs/stem-separation.md)

- **Spektralreparatur:** Im Stem-Mixer kannst du einen Zeit- und Frequenzbereich im Spektrogramm auswählen, isolierte Pfeiftöne suchen und die Bearbeitung vor dem Anwenden probehören. Die Reparatur läuft lokal auf der CPU und erzeugt eine Ersatzspur. Die Rohspur lässt sich wiederherstellen.
- **Spuren und Mix exportieren:** Der Mixer exportiert Einzelspuren und den Mix als WAV (16/24 Bit PCM oder 32 Bit Float, 44,1/48 kHz, mono oder stereo) und bei verfügbaren Encodern als MP3, AAC oder Ogg/Opus. Das Spurpaket enthält synchronisierte Roh-WAVs und ein Manifest im ZIP.

## Daten und Updates

Bibliothek und Einstellungen liegen in `music.db`; Modelle und Songs bleiben außerhalb des App-Bundles. Standardmäßig verwendet die App diese Datenordner:

| Plattform | Datenordner |
| --- | --- |
| macOS | `~/Library/Containers/de.alphatester.music-generator/Data/Library/Application Support/de.alphatester.music-generator/` |
| Windows | `%LOCALAPPDATA%\de.alphatester.music-generator\` |
| Linux | `$XDG_DATA_HOME/de.alphatester.music-generator/`, normalerweise `~/.local/share/de.alphatester.music-generator/` |

Hat eine Testversion unter Windows die optionale Runtime von ACE Music v1 Flash installiert, liegt sie zusätzlich in `%LOCALAPPDATA%\mg-flash\`, weil Windows die [Länge von Pfaden begrenzt](docs/ace-music-flash.md#kurzer-ordner-unter-windows). Unter **Einstellungen → Engines** lässt sie sich entfernen.

Modell- und Song-Ordner lassen sich separat wählen. Beim Wechsel des Song-Ordners werden bestehende Songs an den neuen Ort verschoben; den Hinweis im Assistenten vor dem Fortfahren beachten. Auf macOS externe Ordner über den Auswahldialog freigeben. Protokolle stehen unter `logs/`, insbesondere `desktop.log`, `ace-server.log` und bei separatem Sprachmodell `ace-lm.log`.

Während ein Song entsteht, liegt im Datenordner ein Ordner `music-job-…`. Bleibt er nach einem Absturz liegen, [entfernt ihn der nächste Start](docs/work-folders.md).

macOS-Pakete mit Sparkle können Updates des jeweiligen Kanals im Hintergrund laden und beim Beenden installieren. Installiere die erste Version mit Sparkle einmalig aus dem DMG in „Programme“ und wähle in den Einstellungen den Kanal des installierten Pakets. Im App-Menü startet „Nach Updates suchen“ die Prüfung direkt. Daily (Nightly) und Develop erscheinen auch ohne Apple-Notarisierung mit Update-Notes auf GitHub. Pakete ohne Sparkle, Kanalwechsel und Updates unter Windows und Linux laufen über den angebotenen Download. Für eine Sicherung die App schließen und den Datenordner sowie separat gewählte Song-Ordner kopieren; Modelle können zusätzlich gesichert oder erneut geladen werden. Beim Wechsel von älteren Installationen die Importfunktion verwenden, damit die ursprünglichen Daten erhalten bleiben. Details zu Ordnerfreigaben und Profilwechseln: [Daten und Updates](docs/desktop.md#data-and-updates).

## Erprobung und bekannte Grenzen

Automatisierte Frontend-, Rust- und Pakettests sowie native CI-Prüfungen sind im Projekt vorhanden. Die [Verifikationsdokumentation](docs/verification.md) hält die jeweiligen Teststände und tatsächliche Generierungsversuche auf Apple Silicon fest. Paket- und Engine-Starttests ersetzen keine vollständige Prüfung auf jeder Zielhardware.

- Echte Generierung mit allen Modellfamilien und Quantisierungen sowie mit der Linux-CUDA-Ausgabe auf unterstützter NVIDIA-Hardware bleibt gesondert zu prüfen.
- Zehn-Minuten-Songs auf Rechnern mit 8 GB sowie vollständige GUI-/Audio-Tests auf den Mindestversionen der Betriebssysteme stehen noch aus.
- Physische Mikrofonaufnahme und tatsächliche VoiceOver-/NVDA-/JAWS-Bedienung sind in der dokumentierten Abnahme noch offen.
- Ältere macOS-Testausgaben und PR-Builds können beim Start eine Prüfung durch macOS erfordern.

## Entwickeln und bauen

Node.js 24+, Rust und die nativen [Tauri-Bauvoraussetzungen](https://v2.tauri.app/start/prerequisites/) werden nur für die Entwicklung benötigt.

```sh
npm ci
npm run engine:prepare
npm run dev
```

Der Dev-Start lädt die Desktop-Oberfläche über Vite mit React Fast Refresh. Änderungen an React-Komponenten und CSS erscheinen direkt im App-Fenster.

```sh
npm run lint
npm run build
npm test
npm run test:desktop
cargo test --manifest-path src-tauri/Cargo.toml --locked
npm run bundle
```

Die plattformspezifischen Pipelines stehen in `.github/workflows/desktop.yml`. Build, Datenablage, Import, Signierung und manuelle Abnahme beschreibt [docs/desktop.md](docs/desktop.md).

React-Einstiegspunkte, Zustandsgrenzen, Event-Synchronisierung und Frontend-Tests beschreibt [docs/frontend.md](docs/frontend.md). Die bestehende typisierte Tauri-Schnittstelle bleibt die Grenze zum Rust-Backend; nach dem Modell-Download benötigt die Oberfläche keine Netzwerkverbindung.

## Dokumentation

Die eigenständige [Astro-/Starlight-Website](docs/site/README.md) unter `docs/site/` enthält die [Anleitung](https://rabbitfiremediacreation.github.io/music-generator-desktop/de/guides/) zur App auf Deutsch und Englisch sowie die Versionshinweise. Dort stehen auch Vorschau-Befehle und Hinweise, um Texte und Bilder echter Installationen per Pull Request zu ergänzen. Der separate Workflow `.github/workflows/docs.yml` prüft und veröffentlicht die Dokumentation über GitHub Pages; die einmalige Pages-Einrichtung ist in der Beitragsanleitung beschrieben.

## Aufbau

| Bereich | Inhalt |
| --- | --- |
| `frontend/` | React-Einstiege für Hauptfenster/Splash, Übersetzungen, Fachlogik und TypeScript-Tauri-Schnittstelle |
| `frontend/react/` | Fachlich gegliederte Komponenten/Hooks, Router, Query-/Event-Verwaltung und Tailwind-Styles |
| `src-tauri/` | Rust-Backend, SQLite, Queue, Download- und Engine-Verwaltung |
| `models/` | Versionierte Modell-/Engine- und WebView2-Downloadmanifeste |
| `scripts/desktop/` | Vorbereitung der Engine und fertige Plattformpakete |
| `static/` | Bilder, vendorter Waveform-Player und Lizenztexte |
| `assets/music-generator-overview.png` | Beispiel-Screenshot für diese README |
| `docs/legacy/` | Archivierter Ubuntu-Installer mit historischem Kontext, gilt nicht für Desktop |

In diesem Repository ersetzt der Desktopbetrieb den Python-Webserver und die Installations-/ON/OFF-Skripte. Die Web-App und ihre weitere Pflege bleiben im Repository [music-generator](https://github.com/rabbitfiremediacreation/music-generator) erhalten. Die alten Installationsanleitungen und PDF-Dokumentwerkzeuge wurden aus diesem Desktop-Repository entfernt.

## Lizenz

Der Anwendungscode steht unter [MIT](LICENSE). Die Figur des Observers, die Archivhalle und das Konzeptbuch sind davon ausgenommen. Für Modelle, Texturen, Animationen, Illustrationen und gerenderte Bilder gilt die [Lizenz für die Gestaltung](licenses/Observer.txt). Die [Hinweise zu Drittkomponenten](THIRD_PARTY_NOTICES.md) enthalten die Lizenzen für Schriften, Renderer, Engines und Modelle.
