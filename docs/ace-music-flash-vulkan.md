# Labs: ACE Music v1 Flash mit Vulkan

**HIGHLY EXPERIMENTAL.** Die Engine ist auf echten Windows-Grafikkarten ungeprüft. Sie kann abstürzen, mittendrin abbrechen oder statt Musik nur Rauschen erzeugen.

Die App startet dafür [`ace-music-flash`](https://github.com/OpenNativeEngines/ace-music-flash) von OpenNativeEngines, eine eigenständige Umsetzung in C++ mit Vulkan. ACE Music hat sie weder entwickelt noch geprüft. Sie braucht weder den Dienst `acemusic.exe` noch Python oder uv. Die [Sperre von Flash unter Windows](ace-music-flash.md#windows-vorerst-nicht-verfügbar) bleibt davon unberührt.

## Wo es die Funktion gibt

| Build | Windows x64 | macOS (Apple Silicon) | Linux |
| --- | --- | --- | --- |
| Develop | ja, Engine im Paket | nein | nein |
| Daily, Stable | nein | nein | nein |
| Lokaler Entwicklungsbuild | ja, Engine selbst bauen | ja, Engine selbst bauen | nein |

Rust prüft Build und Schalter beim Einreihen und noch einmal beim Start jedes Songs. Ein gespeicherter Schalter allein reicht deshalb nicht. MCP und Handy sehen das Modell nicht und können den Schalter nicht setzen.

## Benutzen

1. **Einstellungen → Labs → ACE Music v1 Flash mit Vulkan** einschalten und speichern.
2. Dort das Labs-Fenster öffnen.
3. Die Lizenz lesen und selbst zustimmen. Eine frühere Zustimmung zu ACE Music v1 Flash gilt weiter.
4. Die Modelldateien laden. Vorher prüft die Engine die Grafikkarte. Ist sie ungeeignet, lädt die App nichts. Sie kommen direkt aus dem [offiziellen Repository](https://huggingface.co/ACE-Music/ACE-Music-V1-Flash/tree/24af681c6be59f85cca8213a898de2e0b854ea04). Vorhandene Dateien verwendet die App weiter. Welches [Sprachmodell](#sprachmodell-wählen) du lädst, entscheidest du im eingeklappten Bereich **Gewichte**.
5. Beschreibung eingeben und **Song erzeugen** wählen. Der Song läuft durch die normale Warteschlange und liegt danach in der Mediathek.

| Angabe | Umfang |
| --- | --- |
| Beschreibung und Songtext | zusammen höchstens 4.000 Byte, der Songtext ist optional und braucht eine Sprache |
| Länge | 1 bis 30 ganze Sekunden. Die Engine kann höchstens 30,72 Sekunden. |
| Tempo, Tonart, Takt | immer fest, vorbelegt mit 120 BPM, C-Dur und 4/4 |
| Seed | frei oder zufällig |
| Sprachmodell | `lm`, `lm-int8` oder `lm-int4`, voreingestellt ist `lm` |

Die Sprachauswahl enthält zehn Sprachen. Schriften mit Kombinationszeichen wie Hindi fehlen, weil die Engine sie nicht verlässlich in Token zerlegt.

Vorschau, Pause, Partitur, LoRA, Varianten, Qualitätsstufen und Verlängern gibt es nicht. Aufträge mit solchen Optionen lehnt die App ab.

Die Engine meldet keinen Fortschritt. Die App zeigt deshalb nur die verstrichene Zeit. Nach dem Zeitlimit aus den Einstellungen, mindestens aber nach zwei Stunden, beendet sie die Engine. **Abbrechen** beendet den Prozess der Engine und löscht seine Dateien. Weitere Prozesse startet die Engine nicht.

## Sprachmodell wählen

Der Hersteller veröffentlicht das Sprachmodell in mehreren Fassungen. Drei davon liest die Engine. Die App nennt sie wie ihre Ordner im offiziellen Repository und empfiehlt keine davon.

| Name | Gespeichert als | Sprachmodell | Vollständiger Download |
| --- | --- | --- | --- |
| `lm` | BF16 | 3,90 GB | 10,55 GB |
| `lm-int8` | 8-Bit-Ganzzahlen | 2,61 GB | 9,27 GB |
| `lm-int4` | 4-Bit-Ganzzahlen | 1,95 GB | 8,60 GB |

- Die Auswahl betrifft **nur das Sprachmodell**. DiT und Decoder gibt es für diese Engine nur in voller Größe.
- Download und Plattenplatz werden kleiner. Der Spitzenbedarf an Grafikspeicher sinkt **nicht**, weil der DiT allein mehr belegt als das Sprachmodell.
- DiT, Decoder und Lizenzen lädt die App nur einmal. Für jedes weitere Sprachmodell kommt nur dessen Ordner dazu.
- Fehlt das gewählte Sprachmodell oder scheitert es, meldet die App das. Sie wechselt nie zu einem anderen. Nennt die Engine in ihrer Antwort ein anderes als das gewählte, speichert die App den Song nicht.
- In den Aufnahmedetails und im Testbericht steht, welches verwendet wurde. Bei Songs aus der Zeit vor der Auswahl fehlt die Angabe, sie entstanden mit `lm`.
- `lm-fp8` und `lm-mxfp8` fehlen, weil die Engine sie nicht liest.

Es sind dieselben Dateien wie bei den offiziellen Varianten `BF16`, `INT8` und `INT4`. Deshalb lassen sie sich im Modellmanager einzeln entfernen. Gemeinsame Dateien bleiben, solange eine andere Variante sie braucht.

Wie sich die drei anhören und wie schnell sie auf Windows-Grafikkarten sind, ist **ungeprüft**.

## Voraussetzungen

- 16 GB Arbeitsspeicher als vorläufige Untergrenze
- eine Grafikkarte mit aktuellem Vulkan-Treiber. Wie viel Grafikspeicher nötig ist, ist **unbekannt**.
- 8,60 bis 10,55 GB freier Speicherplatz, je nach Sprachmodell

Bisher gibt es nur Messwerte von einem M5 Pro mit 64 GB: rund 126 s für 30 Sekunden Musik und höchstens 8,6 GB Arbeitsspeicher, gemessen am 2026-12-22 direkt mit der Engine und `lm`. Über den Bedarf unter Windows sagen sie nichts.

Unter Windows darf der Pfad des Modellordners rechnerisch höchstens 195 Zeichen lang sein. Die Engine öffnet nur Dateien mit Pfaden unter 260 Zeichen, auch wenn der Download an einen längeren Pfad gelingt.

## Testbericht

Nach jedem Song und nach jeder Prüfung der Grafikkarte zeigt das Labs-Fenster einen Bericht zum Kopieren, auch nach einem Fehler: Ergebnis oder Fehlercode, Grafikkarten, Treiber, Speicher, Zeiten je Stufe, gewähltes Sprachmodell, Betriebssystem, Engine-Commit und App-Build. Lehnt die Engine die Karte ab, steht auch ihre Begründung darin. Enthält sie einen Pfad, endet sie davor. Beschreibungen, Songtexte, Pfade und Tokens gehören nicht dazu. Die App sendet ihn nicht.

Der Bericht unterscheidet die Karte, auf der die Engine wirklich gerechnet hat (`engine_graphics_card`), die von der App gewählte (`selected_graphics_card`) und die Karten des Systems (`system_graphics_cards`). Stürzt die Engine ab oder lehnt sie die Karte ab, ist nur die gewählte bekannt. Bei mehreren Karten können Treiber und Grafikspeicher zu einer anderen gehören.

Die Treiberversion ermittelt die App bisher nur bei NVIDIA. Bei AMD und Intel steht dort `null`, bitte ergänze sie von Hand. Nach einem Absturz fehlen die Zeiten je Stufe. Weitere Meldungen der Engine stehen in `logs/flash-vulkan.log`.

## Auf dem Mac ausprobieren

Gebraucht werden die üblichen [Werkzeuge für die Entwicklung](desktop.md#build) und einmalig:

```sh
brew install cmake ninja molten-vk vulkan-loader vulkan-headers spirv-headers shaderc
```

Dann im Projektordner:

```sh
npm ci
node scripts/desktop/prepare-flash-vulkan.mjs
MUSIC_GENERATOR_DEV_DATA_DIR="$HOME/music-generator-labs" npm run dev
```

Der zweite Befehl baut die Engine in etwa einer Minute und legt sie nach `src-tauri/resources/labs/`. Der dritte startet die App mit einer eigenen, leeren Bibliothek. Die installierte App und ihre Songs bleiben unberührt.

1. Im Einrichtungsassistenten die Ordner so lassen und **Ohne Engines fortfahren** wählen. ACE-Step wird für diesen Versuch nicht gebraucht.
2. Wer schon eine MLX-Variante von Flash hat, übernimmt vor dem Download die gemeinsamen Dateien. Dann fehlt nur noch das Sprachmodell mit 2,0 bis 3,9 GB:

   ```sh
   FLASH="<Modellordner>/ace-music-flash/24af681c6be5"
   LABS="$HOME/music-generator-labs/models/ace-music-flash/24af681c6be5"
   mkdir -p "$LABS"
   cp -Rc "$FLASH"/{LICENSE*,dit,decoder} "$LABS/"
   ```

   Liegen beide Ordner auf demselben APFS-Volume, belegt die Kopie keinen zusätzlichen Platz. Der vorhandene Modellordner bleibt unverändert.
3. Weiter wie unter [Benutzen](#benutzen). Die Zustimmung zur Lizenz gilt je Bibliothek und ist hier einmal nötig.

Ohne `MUSIC_GENERATOR_DEV_DATA_DIR` öffnet der Entwicklungsbuild `~/Library/Application Support/de.alphatester.music-generator`. Das ist nicht die Bibliothek der installierten App, die in ihrer Sandbox liegt.

Das Programm verwendet MoltenVK und den Vulkan-Loader aus Homebrew. Es läuft deshalb nur auf dem eigenen Mac und kommt nicht ins Mac-Paket.

## Paket und Herkunft

`models/flash-vulkan-runtime.json` nennt den Commit der Engine. Nur diese Datei ändert sich bei einem Update. `prepare-flash-vulkan.mjs` lädt genau diesen Commit und baut ihn. Die beiden Archive, die sein CMake nachlädt, haben feste Prüfsummen. Danach prüft das Skript Inventar, Prüfsummen, Lizenztexte, die Vulkan-Unterstützung, die Modellrevision und die drei Sprachmodelle. `verify-bundle.mjs` wiederholt das am fertigen Paket und stellt sicher, dass die Engine in allen anderen Paketen fehlt.

| Teil | Aufgabe |
| --- | --- |
| `src-tauri/src/labs.rs` | Freigabe nach Build, System und Schalter, gemeinsam mit [acemusic.cpp](ace-music-flash-acemusic-cpp.md) |
| `src-tauri/src/labs/flash_vulkan/` | Anfrage, Prozess, Antwort und Testbericht |
| `frontend/labs/` | Schalter, Labs-Fenster und Texte |
| `src-tauri/tests/labs_flash_vulkan.rs` | Tests mit einer Attrappe, die den Vertrag der Engine spricht |
