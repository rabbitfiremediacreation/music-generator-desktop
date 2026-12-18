---
title: 0.3.0 · fairydust
description: Alle Änderungen seit 0.2.0 an Studio, Musikmodellen, Mixer, Bibliothek, MCP und Plattformen.
sidebar:
  order: 2
---

**29. November 2026.** Seit 0.2.0 sind Remix, lokale Spurtrennung und ein Mehrspurmixer hinzugekommen. Weitere Engines erzeugen Gesang, Instrumentals, kurze Audioclips oder MIDI.

[Alle 242 Commits zwischen den Release-Tags](https://github.com/rabbitfiremediacreation/music-generator-desktop/compare/v0.2.0...v0.3.0)

**Video:** [0.3.0 „fairydust“ im Überblick auf YouTube](https://youtu.be/31z7_N-XWLc) (Deutsch)

## Studio, Generierung und Wiedergabe

- **Create, Remix, Mix und Queue** haben eigene Ansichten. Öffne einen fertigen WAV-Song über sein Bibliotheksmenü in Remix oder wähle eine WAV-Datei. Mit einem neuen Prompt, Stil oder Text erzeugst du eine weitere Fassung. Die gemeinsame Warteschlange unterscheidet Songs, Trennungen, Exporte und Downloads. Das Studio bleibt während der Remix-Vorbereitung bedienbar.
- Bei ACE-Step bestimmt ein fester Song-Seed auch den Seed des Sprachmodells. Für Wiederholungen müssen Eingabe, Modelle, Engine-Version und Backends übereinstimmen. Ohne installiertes Titelmodell läuft die Musikgenerierung offline weiter. Ein Abbruch kann einen gerade fertiggestellten Song nicht mehr versehentlich löschen.
- Beim Zuklappen der Lyrics bleibt der Gesangsmodus erhalten. Auch bei einem erneuten Versuch aus der mobilen Web-App bleibt ausdrücklich gewünschter Gesang aktiv. Die Stilvorschläge umfassen jetzt *funky house*, *groovy bassline* und *disco strings*.
- Der Audioknopf zeigt je nach Modell Analyse oder Referenzaufnahme an. Die Analyse akzeptiert WAV und MP3. Vor der Verwendung externer Aufnahmen fragt die App nach der Berechtigung. Binäre Audiodaten werden bei Analyse und Synthese mit weniger Kopien übertragen.
- Der Player lässt die Leertaste an fokussierten Bedienelementen funktionieren und benennt Wiedergabe und Pause korrekt. Unter Linux nutzt das Springen in der Wellenform dekodiertes Audio. Dekodierfehler werden angezeigt und Web-Audio-Ressourcen freigegeben. Ein Darstellungsfehler in einem Arbeitsbereich lässt die übrige Oberfläche bedienbar.

[#82](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/82) · [#107](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/107) · [#108](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/108) · [#109](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/109) · [#111](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/111) · [#112](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/112) · [#114](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/114) · [#116](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/116) · [#118](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/118) · [#149](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/149) · [#153](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/153) · [#154](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/154) · [#162](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/162) · [#171](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/171) · [#174](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/174) · [#192](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/192) · [#197](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/197) · [#239](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/239) · [#241](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/241) · [#244](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/244)

## Engines, Modelle und Speicher

- **ACE-Step** bleibt auf macOS, Windows und Linux verfügbar. Engines lassen sich separat installieren, aktualisieren und aus passenden ZIP-Dateien importieren. Bereits installierte Engines bleiben während verfügbarer Updates nutzbar. Der Modellkatalog zeigt Modellfamilie, kompatible Quantisierungen, Plattform und erforderlichen RAM. Für unterstützte Hugging-Face-Downloads lässt sich ein Token hinterlegen.
- **Apple Silicon:** HeartMuLa erzeugt Gesang aus Lyrics, Stable Audio 3 Instrumentals und Soundeffekte, MuLaCover Remixe aus Referenzaudio. Diese audio.cpp-Profile benötigen mindestens 64 GiB gemeinsamen Speicher. YuE2 3B unterstützt editierbare Arrangements und benötigt je nach Präzision mindestens 16 oder 20 GiB. Mimetic A0 erzeugt kurze Audioclips ab 16 GiB. Text2midi erzeugt exportierbare MIDI-Dateien auf der CPU ab 8 GiB und funktioniert mit der Ordnerfreigabe der macOS-Sandbox.
- **Vorschau und Evaluation:** Magenta RealTime 2 und AudioCraft (MusicGen und MAGNeT) gehören zu den optionalen Apple-Silicon-Vorschau-Builds. DiffRhythm 2 ist ein separates nichtkommerzielles Linux-CUDA-Evaluationsprofil. MiniMax-Music3 ist im Katalog erfasst und bleibt bis zur Klärung der Lizenz und zur Offline-CUDA-Abnahme gesperrt.
- Der Modellordner lässt sich direkt in den Einstellungen wechseln. Ein vorhandener Bestand kann ohne erneuten Starter-Download verwendet werden. Verwaltete Modelle lassen sich in einen gewählten Zielordner verschieben.

[#135](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/135) · [#136](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/136) · [#137](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/137) · [#138](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/138) · [#139](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/139) · [#141](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/141) · [#142](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/142) · [#143](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/143) · [#144](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/144) · [#145](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/145) · [#148](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/148) · [#156](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/156) · [#175](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/175) · [#193](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/193) · [#194](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/194) · [#223](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/223) · [#228](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/228) · [#229](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/229)

## Spurtrennung, Mixer und Export

- Demucs trennt Bibliothekstitel und importierte Aufnahmen lokal mit HTDemucs (vier Spuren) oder HTDemucs 6s (zusätzlich Gitarre und Klavier). Bereich, Segmentlänge, Überlappung und Ausgabespuren sind einstellbar. Die Differenzspur ist standardmäßig dabei, damit sich die Quelle rekonstruieren lässt. Die Umrechnung der Framezahl beim Resampling wurde korrigiert. Apple Silicon kann die GPU über PyTorch MPS nutzen, Windows und Linux verwenden die CPU.
- Im Mixer stehen Solo, Mute, Panorama, Stereobreite, EQ, Dynamik, Effektwege, Loop und Original/Mix-Vergleich zur Verfügung. Du kannst zusätzliche Audiospuren oder KI-Instrumente einfügen. Spektralreparatur, De-Click und De-Crackle erzeugen vorhörbare Ersatzspuren. Die Rohspur bleibt erhalten.
- Mischfassungen lassen sich speichern. Beim Verlassen fragt der Mixer nach ungespeicherten Änderungen. Zurück schließt auch den Trenndialog. Änderungen an der Spurliste verwenden bereits dekodierte Audiodaten weiter. Exportiere einzelne Spuren, die Stereosumme oder ein synchronisiertes ZIP-Paket mit Manifest. WAV unterstützt 16/24 Bit PCM und 32 Bit Float bei 44,1 oder 48 kHz.

![Vier Spuren und Master-Fader im Classic-Mixer.](../../../../../../screenshots/fairydust/mix.webp)

*Aufnahme aus 0.3.0 mit Beispieldaten.*

[#158](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/158) · [#160](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/160) · [#161](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/161) · [#162](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/162) · [#177](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/177) · [#191](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/191) · [#224](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/224) · [#230](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/230) · [#238](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/238) · [#240](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/240) · [#246](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/246)

## Bibliothek, Cover und Nutzungsbedingungen

- Die Desktop-Bibliothek lädt große Sammlungen seitenweise. Jede Songzeile zeigt ein Cover mit Wiedergabesteuerung, das verwendete Modell und die bekannten Nutzungsbedingungen. Mit dem optionalen lokalen SDXS-Modell kannst du Cover einzeln, für fehlende Bilder oder automatisch für neue Songs erzeugen.
- Vor dem Modelldownload zeigt die App Lizenz und Nutzungsbedingungen. Vor dem Audioexport kannst du die Angaben für den einzelnen Song prüfen. Unterstützte Audioformate übernehmen Modellherkunft und Nutzungsbedingungen als Metadaten. Neben Original und WAV stehen MP3 sowie bei verfügbarem Encoder AAC und Ogg/Opus zur Wahl.
- Die Bibliotheksdatenbank verwendet versionierte SQLite-Migrationen. Vor einer Schemaänderung legt die App eine Datenbanksicherung an. Gleichzeitiges Öffnen der Datenbank behandelt sie beim Aktivieren des Write-Ahead-Logs mit einem erneuten Versuch.

[#115](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/115) · [#170](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/170) · [#172](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/172) · [#173](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/173) · [#176](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/176) · [#181](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/181) · [#182](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/182) · [#237](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/237)

## Handy-Zugriff und MCP

- Gekoppelte Handys und MCP-Clients nutzen im LAN verifiziertes HTTPS. Die App bevorzugt für die Handy-Kopplung eine erreichbare lokale IPv4-Adresse und hilft bei der MCP-Adressauswahl. Die HTTP-Einrichtungsseite erhält keinen Zugriffsschlüssel. Die mobile Web-App fragt Änderungen an der Bibliothek kompakt ab und zeigt auch Trennungen und Exporte in der Warteschlange.
- MCP-Clients können Modelle pro Auftrag wählen, Stems trennen, Mischfassungen speichern, KI-Spuren erzeugen, Reparaturen vorhören und MP3 exportieren. Der implementierte MCP-Protokollstand `2026-07-28` ergänzt Rückfragen, Tasks, Skills und Cache-Hinweise. Exportziele und Bibliotheksordner wählt die Desktop-App im Backend aus.

[#113](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/113) · [#117](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/117) · [#119](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/119) · [#123](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/123) · [#151](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/151) · [#161](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/161) · [#183](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/183) · [#226](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/226) · [#227](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/227)

## Darstellung, Plattformen und Updates

- Studio und Mixer unterstützen umschaltbare Themes, darunter Feenwald, das Theme dieses Releases. Die Desktop-Texte und die Rückfrage zu ungespeicherten Mischungen sind in allen zwölf Oberflächensprachen verfügbar. Auf macOS gibt es ein lokalisiertes App-Menü.
- Unter Windows wird die gespeicherte Fensterposition auf dem Zielmonitor wiederhergestellt. Bleibt das Hauptfenster beim Start schwarz, kann die App die native Fensteranzeige erneut anstoßen, ohne den Fokus zu verlieren.
- Stable, Dev und Nightly (Daily) haben getrennte Update-Kanäle. Stable-Updates auf macOS verwenden signierte, notarisierte Pakete und Sparkle. Vorschau-Builds können mit optionalem Sparkle-Update erscheinen. GitHub behält je zwei Dev- und Daily-Veröffentlichungen.

![Studio im Theme Feenwald mit Farnen, Teich und Rehkitz.](../../../../../../screenshots/fairydust/feenwald.webp)

*Aufnahme aus 0.3.0 mit Beispieldaten.*

[#83](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/83) · [#122](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/122) · [#146](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/146) · [#147](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/147) · [#149](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/149) · [#150](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/150) · [#152](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/152) · [#157](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/157) · [#242](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/242) · [#248](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/248)

## Builds, Tests und Dokumentation

- Die Paketierung für macOS und Windows wurde korrigiert. Linux-CUDA-Builds verwenden geprüfte native Komponenten wieder. PRs bauen die für den Merge erforderlichen Ziele. Externe Actions sind auf Commit-SHAs festgelegt, die macOS-Signierung läuft getrennt, und die Wiederverwendung nativer Laufzeiten ist auf vertrauenswürdige Builds beschränkt.
- Neu dokumentiert sind die Release-Abnahmematrix, ACE-Step-Hörtests, Lyrics-Prüfungen und Seed-Wiederholungen. Tests für HTTPS, Bibliothek und Mixer wurden auf langsameren Runnern stabilisiert. Dazu kommen aktualisierte Hardware- und Plattformangaben sowie die nach 0.2.0 ergänzten Downloadlinks und Installationsvideos.

[#82](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/82) · [#86](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/86) · [#90](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/90) · [#110](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/110) · [#120](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/120) · [#123](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/123) · [#154](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/154) · [#157](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/157) · [#159](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/159) · [#163](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/163) · [#191](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/191) · [#222](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/222) · [#231](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/231) · [#235](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/235) · [#236](https://github.com/rabbitfiremediacreation/music-generator-desktop/pull/236)

[Hardware- und Engineübersicht](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.3.0/README.md#engines-und-voraussetzungen-in-030) · [MCP-Einrichtung](https://github.com/rabbitfiremediacreation/music-generator-desktop/blob/v0.3.0/docs/mcp.md)

## Downloads und Vorschau-Builds

[Stable 0.3.0 herunterladen](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/tag/v0.3.0) · [Installationsanleitung](../installation/)

[Dev](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases?q=develop&expanded=false) folgt neuen Änderungen auf main. [Nightly](https://github.com/rabbitfiremediacreation/music-generator-desktop/releases?q=daily&expanded=false) ist der tägliche Vorschau-Build und heißt auf GitHub **Daily**.
