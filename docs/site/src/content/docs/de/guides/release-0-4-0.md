---
title: 0.4.0 · 4u
description: Alle Änderungen seit 0.3.0 an Studio, Musikmodellen, LoRAs, Spurtrennung, Darstellung und Labs.
draft: true
sidebar:
  order: 1
---

Seit 0.3.0 kannst du Songs verlängern, aus Bildern Musikvorschläge ableiten und LoRAs einsetzen. Dazu kommen eine Trennung in bis zu 53 Instrumentenspuren, ein Theme aus deinem eigenen Bild und der neue Bereich Labs für unfertige Funktionen.

[Alle Commits zwischen den Release-Tags](https://github.com/rabbitfiremediacreation/music-generator-desktop/compare/v0.3.0...v0.4.0)

## Studio und Generierung

- **Beispiele** neben dem Prompt-Feld setzt einen vollständigen Prompt mit passenden Stil-Tags ein: Indie Rock, Lo-Fi oder Acoustic Folk. Du kannst alles bearbeiten, bevor du generierst. Ersetzt ein Beispiel deine eigenen Eingaben, holt ein Symbol daneben sie zurück.
- **Der Würfel** liefert jetzt ausformulierte Musikbeschreibungen mit Groove, Besetzung, Ablauf und Klangbild. Instrumentale Prompts enthalten keine Gesangsanweisungen. Das gilt auch für Remix und die mobile Web-App.
- **Prompt und Stil** sind bei allen Musikmodellen getrennte Felder. **Einstellungen ins Formular übernehmen** im Songmenü stellt beide wieder her.
- **Erweiterte Einstellungen** richten sich nach dem gewählten Modell, mit passenden Voreinstellungen und Grenzen.
- **Negativprompts** beschreiben, was ein Modell vermeiden soll. ACE-Step nutzt sie bei der Planung durch das Sprachmodell, Stable Audio 3 und Mimetic A0 bei der Synthese. Sie wirken nur bei aktiver CFG-Führung.

![Studio mit eingesetztem Indie-Rock-Beispiel und passenden Stil-Tags.](../../../../assets/screenshots/0.4.0/examples.webp)

*Entwicklungsstand von 0.4.0 mit Beispieldaten.*

[#342](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/342) · [#343](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/343) · [#358](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/358) · [#391](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/391)

### Songs verlängern

**••• → Song verlängern** hängt mit ACE-Step eine Fortsetzung an einen vorhandenen Song an, bis zu einer Gesamtlänge von zehn Minuten. Das Original bleibt unverändert.

- **Leises Ende automatisch kürzen** sucht nach einer Schlussruhe und blendet dort in die Fortsetzung über.
- **Schnittpunkt wählen** legt den Übergang von Hand fest. Die fünf Sekunden davor kannst du anhören.
- **Original vollständig behalten** hängt die Fortsetzung direkt an.

Die Funktion ist experimentell. Eine gleichbleibende Stimme und ein taktgenauer Anschluss sind nicht garantiert. Unterstützt werden Stereo-WAVs mit 48 kHz und 16 Bit.

![Formular zum Verlängern eines Songs mit zusätzlichen Sekunden, Überblendung und Übergang.](../../../../assets/screenshots/0.4.0/song-extension.webp)

*Entwicklungsstand von 0.4.0 mit Beispieldaten.*

[#384](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/384)

### Musik aus Bildern

Wähle im Studio ein bis fünf Bilder einer Szene. Ein lokales Bildmodell betrachtet sie gemeinsam und schlägt zwei Instrumentalstücke vor. Musik entsteht erst, wenn du einen Vorschlag übernimmst und auf **Generieren** klickst.

Die Bildanalyse ist standardmäßig aus. Unter **Einstellungen → Modelle → Text & Bild** installierst du das optionale Modell (rund 1,55 GB). Die Bilder bleiben auf deinem Rechner und werden nicht in der Bibliothek gespeichert. MCP-Clients erreichen dieselbe Analyse über `suggest_music_from_images`.

![Fünf Szenenbilder und zwei daraus abgeleitete Musikvorschläge.](../../../../assets/screenshots/0.4.0/music-from-images.webp)

*Entwicklungsstand von 0.4.0. Die Vorschläge stammen aus einem lokalen Modelllauf.*

[#387](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/387)

### Audioanalyse

Die Analyse nimmt neben WAV und MP3 jetzt auch FLAC, M4A (AAC und ALAC) und Ogg Vorbis an, im Studio, über den Handy-Zugriff und über MCP. Zusätzliche Programme sind nicht nötig. Opus wird weiterhin abgelehnt. Dateien dürfen bis zu 60 MiB groß sein. Bei den neuen Formaten sind zudem gut elf Minuten Stereo bei 48 kHz das Maximum.

[#390](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/390)

## LoRAs

LoRAs sind kleine Zusatzgewichte, die den Klang eines Modells in eine Richtung lenken. Du suchst sie im Modellmanager auf Hugging Face, lädst sie herunter und stellst ihre Stärke pro Song ein. Die App prüft vor dem Einreihen, ob die LoRA zum gewählten Modell passt, und speichert Version und Stärke mit dem Auftrag.

- **ACE-Step 1.5** unterstützt LoRAs in Studio und Remix.
- Auf Apple Silicon kommen **YuE2 3B**, **HeartMuLa 3B**, **Stable Audio 3** (auch DoRA) und **MusicGen Small** dazu. YuE2 kann zwei LoRAs mit eigener Stärke für seine beiden Phasen kombinieren. HeartMuLa und Stable Audio 3 benötigen ein GGUF-Profil.
- Ein mitgelieferter Katalog zeigt geprüfte Vorschläge für das gewählte Modell, mit Lizenz, Version und Prüfdetails. Er ist noch klein, für manche Modelle gibt es keinen Vorschlag.
- **DiffRhythm 2** bleibt ein experimentelles Linux-CUDA-Profil. **MiniMax-Music3** ist für LoRAs vorbereitet und weiterhin gesperrt.

![LoRA-Vorschlag für ACE-Step Standard SFT mit Lizenz, Version und Suche.](../../../../assets/screenshots/0.4.0/lora-suggestions.webp)

*Entwicklungsstand von 0.4.0 mit dem mitgelieferten Katalog.*

[#359](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/359) · [#360](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/360) · [#361](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/361) · [#362](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/362) · [#363](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/363) · [#364](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/364) · [#365](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/365) · [#369](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/369)

## Spurtrennung und Mixer

- **MVSep Mega 53** trennt Aufnahmen in bis zu 53 Einzel- und Summenspuren, von Kick und Snare bis Saxofon und Lead-Gesang. Du wählst nur die Spuren aus, die du brauchst.
- Der Mixer fasst viele Spuren in aufklappbaren Gruppen mit eigenen Reglern zusammen. **Spuren aufräumen** wählt leise Spuren vor, **Spuren zusammenführen** macht aus mehreren eine.
- Auf Apple Silicon lassen sich HTDemucs und HTDemucs 6s wahlweise mit **audio.cpp** über Metal ausführen. PyTorch bleibt voreingestellt. Die Auswahl steht unter **Einstellungen → Modelle → Trennmodelle** und im Trenn-Assistenten.
- Unter Windows bricht die Einrichtung von Demucs nicht mehr nach 30 Sekunden ab. Nach einem Zeitlimit bleiben bereits geladene Pakete erhalten.

![Mixer mit aufgeklappter Drums-Gruppe aus einer Mega-53-Trennung.](../../../../assets/screenshots/0.4.0/mega-53-mixer.webp)

*Entwicklungsstand von 0.4.0 mit synthetischem Testaudio, englische Oberfläche.*

[#344](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/344) · [#346](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/346) · [#353](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/353)

## Eigenes Bild als Theme

Unter **Einstellungen → Darstellung** wählst du ein JPEG, PNG oder WebP als Hintergrund. Die App leitet daraus die Farben für Studio, Warteschlange und Mixer ab. Ein Regler verschiebt die Farben näher ans Bild oder zu mehr Kontrast.

![Einstellungen des Bild-Themes mit erkannten Bildfarben und Kontrastregler.](../../../../assets/screenshots/0.4.0/image-theme.webp)

*Entwicklungsstand von 0.4.0 mit einer mitgelieferten Illustration.*

[#370](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/370)

## Labs: neuer Text auf vorhandener Melodie

**Experimentell.** Die Ergebnisse entsprechen bisher noch nicht dem, was wir uns vorstellen. Oft passt entweder der Text oder die Melodie, selten beides.

- Der neue Bereich **Labs** in den Einstellungen enthält Funktionen zum Ausprobieren. **Neuen Text auf vorhandener Melodie singen** ist standardmäßig ausgeschaltet.
- Nach dem Einschalten bietet **KI-Spur erzeugen** im Mixer zusätzlich **Gesang mit neuem Text (Labs)** an. Wähle die Gesangsspur als Melodievorlage, gib den neuen Text ein und lege die Gesangssprache fest.
- Der neue Gesang kommt als eigene Spur in den Mix, die bisherige Gesangsspur wird stummgeschaltet. **Rückgängig** nimmt beides zurück.
- Die Funktion benötigt ACE-Step 1.5 SFT oder XL SFT.

![Labs-Einstellung mit eingeschaltetem Schalter und dem Hinweis auf den experimentellen Stand.](../../../../assets/screenshots/0.4.0/labs.webp)

*Entwicklungsstand von 0.4.0.*

[#392](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/392) · [Messwerte und Grenzen](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/main/docs/issue-253/README.md)

## Korrekturen

- **Einrichtung:** Der Assistent empfiehlt auf Macs mit Metal nicht mehr vorschnell zehn Sekunden Musik. Die Intel-Version erklärt, dass sie nur die CPU nutzt, und verweist Macs mit Apple-Chip auf die passende Version.
- **Warteschlange:** Nach dem Abbruch eines ACE-Step-Auftrags wartet die App auf dessen Ende, bevor der nächste startet. Der Verlauf zeigt auch fehlgeschlagene und abgebrochene Aufträge.
- **Updates:** Dev- und Nightly-Installationen bleiben auf ihrem Update-Kanal. **Über die App** zeigt Version und Kanal, und du kannst zu Stable zurückkehren. Unveränderte Engines werden nicht mehr als Update angeboten.
- **Bibliothek:** Die Löschbestätigung bleibt fünf Sekunden offen.
- **Instrumentals:** ACE-Step speichert bei Instrumentalstücken keine Gesangssprache mehr.
- **Aufräumen:** Beim Start entfernt die App Reste abgebrochener Engine-Installationen. Der Beenden-Dialog zeigt seine Knöpfe in der App-Sprache.

[#345](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/345) · [#347](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/347) · [#354](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/354) · [#355](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/355) · [#356](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/356) · [#357](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/357) · [#368](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/368) · [#383](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/383) · [#388](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/388)

## Builds und Dokumentation

Reine Doku- und CI-Änderungen lösen keine Paketbuilds mehr aus. Ein wöchentlicher Lauf prüft den LoRA-Katalog gegen Hugging Face. Dokumentation und Studio-Rundgang zu 0.3.0 wurden nach dem letzten Release veröffentlicht, ebenso der Link zum Video.

[#249](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/249) · [#338](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/338) · [#369](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/369) · [#375](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/375)
