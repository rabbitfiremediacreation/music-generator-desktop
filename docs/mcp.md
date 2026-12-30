# Music Generator per MCP steuern

Der optionale MCP-Server steuert die **laufende Desktop-App**. Er verwendet dieselbe Datenbank, dieselben Modellprüfungen, dieselbe Engine und denselben Queue-Worker. Aktionen erscheinen auch in der Oberfläche. Ein MCP-Client startet keine zweite Datenbankinstanz und keine zweite Engine.

Auch ACE Music v1 Flash lässt sich [über MCP steuern](#ace-music-v1-flash). Modell von [ACE Music](https://acemusic.ai).

## Aktivieren

Den ersten Startassistenten in der Desktop-App abschließen. Unter **Einstellungen → MCP** den Dienst aktivieren, den Zugriff auf **diesen Rechner** oder das **lokale Netzwerk** wählen und mit dem eigenen MCP-Knopf anwenden. Die Auswahl bleibt nach einem App-Neustart erhalten; standardmäßig ist MCP deaktiviert und nur für diesen Rechner konfiguriert.

Der Dienst bietet **Streamable HTTP** über Loopback-HTTP oder über HTTPS im Netzwerkmodus. Neue Profile verwenden Port `32123`; `0` wählt bei jedem Start einen freien Port. Für eine dauerhaft konfigurierte Verbindung einen festen Port verwenden.

Im Netzwerkmodus die Adresse des Rechners auswählen, auf dem Music Generator läuft, zum Beispiel `https://192.168.1.20:32123/mcp`. Der Bereich zeigt den tatsächlichen Dienststatus und die verfügbaren Adressen. Die HTTP-Client-Konfiguration lässt sich direkt kopieren; ein separater stdio-Prozess ist dafür nicht nötig. Zugangsdaten werden erst nach einer ausdrücklichen Benutzeraktion geladen, der Schlüssel wird zunächst verdeckt angezeigt.

MCP-Änderungen gelten sofort und unabhängig vom allgemeinen **Speichern** oder **Abbrechen** des Einstellungsdialogs. Deaktivieren schließt den TCP-Zugang und entfernt die aktuelle Verbindungsdatei. Bereits angenommene Generierungsaufträge bleiben in der gemeinsamen Warteschlange und werden dadurch nicht abgebrochen. Die Desktop-App muss für den Dienst geöffnet bleiben.

### Zugriff im lokalen Netzwerk

- Auf dem anderen Rechner die angezeigte Netzwerkadresse verwenden. `127.0.0.1` bezeichnet immer den eigenen Rechner.
- Der gewählte TCP-Port muss in der Firewall des Music-Generator-Rechners erreichbar sein. Die App ändert keine Firewall-Regeln.
- Der Netzwerkmodus verlangt TLS. Der Client prüft die Zertifikatskette und die IP-Adresse in der URL. Wer den Zugangsschlüssel besitzt, kann Musik erzeugen und die Bibliothek verwalten.
- Nach einem Netzwerkwechsel den Dienst aus- und wieder einschalten, damit die Adressen neu erkannt werden. Die App filtert ungeeignete IPv4-Adressen des Rechners. Gibt es mehrere nutzbare LAN-Adressen, wähle vor dem Kopieren die Adresse, die dein Client erreichen kann. Genau diese Adresse steht in der kopierten HTTPS-Konfiguration.

### Bestehende LAN-Clients auf HTTPS umstellen

1. Deaktiviere MCP und ersetze den bisherigen, über HTTP verwendeten Schlüssel. Für den automatisch erzeugten Schlüssel die App beenden, `mcp-token` im App-Datenordner entfernen und die App neu starten. Bei Verwendung von `MUSIC_GENERATOR_MCP_TOKEN` den Wert in der Startumgebung ersetzen. Anschließend MCP wieder im Netzwerkmodus aktivieren.
2. Kopiere **nur** `mcp-lan-tls/certificate.crt` aus dem App-Datenordner über einen vertrauenswürdigen Weg zum Client. Das ist das öffentliche CA-Zertifikat im DER-Format. Vergleiche den SHA-256-Wert der Kopie mit dem Fingerabdruck in **Einstellungen → MCP**. Mit OpenSSL: `openssl x509 -inform DER -in certificate.crt -noout -fingerprint -sha256`.
3. Importiere die CA in den Vertrauensspeicher, den der konkrete MCP-Client für TLS verwendet. Manche Clients nutzen einen eigenen Speicher. Für einen Client, dessen Prozess eine PEM-Datei erwartet, konvertiere mit `openssl x509 -inform DER -in certificate.crt -out music-generator-mcp-ca.pem`. Verwende einen Client, der die CA und die IP-Adresse prüft.
4. Kopiere die neue HTTPS-Konfiguration aus den MCP-Einstellungen. Ersetze den alten HTTP-Endpunkt und den alten Schlüssel; verwende genau die angezeigte IP-Adresse. Bei einem Zertifikatsfehler prüfe CA und Adresse und lass die Zertifikatsprüfung aktiv.

Die MCP-CA gehört zum Desktop-Datenprofil und ist von der Handy-CA unabhängig. Beim Wiedereinschalten wird ein Serverzertifikat für die aktuellen Adressen ausgestellt. Nach einem Profilwechsel oder Verlust der CA ist ein neuer Vertrauensaufbau nötig. Bis zur Umstellung kann ein Client auf demselben Rechner den Modus **Dieser Rechner** oder die mitgelieferte lokale stdio-Brücke nutzen.

### Per Umgebungsvariable

Alternativ die App vollständig beenden und mit `MUSIC_GENERATOR_MCP_PORT` starten. Diese Vorgabe aktiviert ausschließlich den lokalen Zugriff und hat Vorrang vor der gespeicherten Auswahl; die Oberfläche kennzeichnet sie und sperrt Änderungen, solange die App damit läuft. Ohne diese Variable gilt die gespeicherte MCP-Einstellung.

macOS, installiertes Bundle:

```sh
MUSIC_GENERATOR_MCP_PORT=0 "/Applications/Music Generator.app/Contents/MacOS/music-generator"
```

Linux:

```sh
MUSIC_GENERATOR_MCP_PORT=0 ./Music-Generator-0.2.0-linux-x64.AppImage
```

Windows, PowerShell im entpackten Paket:

```powershell
$env:MUSIC_GENERATOR_MCP_PORT = "0"
& ".\Music Generator.exe"
```

Entwicklung:

```sh
MUSIC_GENERATOR_MCP_PORT=0 npm run dev
```

Die Variable muss beim Start des eigentlichen App-Prozesses gesetzt sein; das erneute Öffnen einer bereits laufenden Instanz ändert ihre Konfiguration nicht. Sobald die Dateninitialisierung abgeschlossen ist, schreibt die App `mcp.json` in ihren Datenordner. Die Datei enthält `url`, `token` und `pid`. Im Netzwerkmodus enthält sie zusätzlich das öffentliche CA-Zertifikat für die lokale Brücke. Die Standardordner stehen in der [README](../README.md#daten-und-updates). Ein Portkonflikt oder ungültige Konfiguration wird in `logs/desktop.log` protokolliert; die Oberfläche bleibt benutzbar.

Der automatisch erzeugte Zugangsschlüssel bleibt in der privaten Datei `mcp-token` erhalten, sodass ein HTTP-Client bei festem Port auch nach einem Dienst- oder App-Neustart verbunden werden kann. `MUSIC_GENERATOR_MCP_TOKEN` kann einen eigenen Schlüssel mit 32–512 Zeichen vorgeben (Buchstaben, Ziffern und `-._~+/=`). Unter Unix sind die Schlüsseldatei und `mcp.json` nur für den aktuellen Benutzer lesbar und schreibbar (`0600`); unter Windows gelten die Zugriffsrechte des persönlichen App-Datenordners. `mcp-settings.json` speichert nur Aktivierung, Port und Zugriffsbereich.

Die kopierte HTTP-Konfiguration enthält den Zugangsschlüssel. Sie gehört in die private Client-Konfiguration, nicht in Git, öffentliche Screenshots oder Logs. Allgemeine Einstellungsabfragen und MCP-Werkzeuge geben den Schlüssel nicht aus.

## MCP-Client verbinden

### Streamable HTTP

Die Konfiguration aus den React-Einstellungen im Client einfügen oder die angezeigte Adresse als MCP-Endpunkt und `Authorization: Bearer <token>` als HTTP-Header konfigurieren. Beispiel für Clients mit diesem JSON-Konfigurationsformat:

```json
{
  "mcpServers": {
    "music-generator": {
      "url": "https://192.168.1.20:32123/mcp",
      "headers": {"Authorization": "Bearer YOUR_RANDOM_TOKEN"}
    }
  }
}
```

Die genauen Feldnamen hängen vom MCP-Client ab. Der Server verwendet das offizielle [Rust-MCP-SDK](https://github.com/modelcontextprotocol/rust-sdk) und unterstützt dessen Protokollverhandlung, einschließlich älterer Clients mit `initialize`. Der Endpunkt liefert JSON-Antworten. Fortschritt wird über Werkzeuge, Ressourcen oder für Clients mit Tasks-Extension über native MCP-Tasks abgefragt. Neue Clients mit Protokoll `2026-07-28` nutzen die zusätzlichen Funktionen aus [Protokoll 2026-07-28](#protokoll-2026-07-28).

Im lokalen Modus bleibt `http://127.0.0.1:PORT/mcp` verfügbar. Im Netzwerkmodus wird HTTPS an alle IPv4-Schnittstellen einschließlich Loopback gebunden. Als Client-Adresse eine der angezeigten IP-Adressen verwenden, nicht die Bindeadresse `0.0.0.0`. Anfragen ohne gültigen Schlüssel, mit einem nicht freigegebenen `Host` oder mit Browser-`Origin` werden abgelehnt. Der Server ist für native MCP-Clients gedacht.

### Optionale lokale stdio-Brücke

Clients mit stdio starten die mitgelieferte Brücke. Die Desktop-App muss bereits mit aktiviertem MCP laufen. Die Brücke liest beim Start die aktuelle Verbindungsdatei; nach einem App-Neustart die MCP-Verbindung neu herstellen. Für macOS:

```json
{
  "mcpServers": {
    "music-generator": {
      "command": "/Applications/Music Generator.app/Contents/MacOS/music-generator",
      "args": [
        "--mcp-stdio",
        "/Users/YOUR_USER/Library/Containers/de.alphatester.music-generator/Data/Library/Application Support/de.alphatester.music-generator/mcp.json"
      ]
    }
  }
}
```

Unter Linux kann die AppImage mit denselben Argumenten verwendet werden. Unter Windows `music-generator-mcp.exe` neben `Music Generator.exe` als `command` verwenden, mit `--mcp-stdio` und dem absoluten Pfad zu `mcp.json`. Der separate Konsolenprozess hält die stdio-Schnittstelle unabhängig vom Windows-GUI-Subsystem.

Es ist keine Node-/Python-Installation nötig. stdout enthält ausschließlich MCP-Nachrichten, Diagnosemeldungen gehen an stderr. Die Brücke verbindet sich direkt mit dem Loopback-Endpunkt ohne Proxy oder Weiterleitungen. Im Netzwerkmodus prüft sie das Zertifikat gegen die CA aus der lokalen Verbindungsdatei und prüft die Loopback-IP. Das Beenden des Clients beendet weder die App noch bereits angenommene Songs.

## Werkzeuge

`tools/list` ist die verbindliche Beschreibung aller Argumente und Auswirkungen und nennt die meisten Grenzen. Unbekannte Felder, falsche Typen und Werte außerhalb der erlaubten Bereiche werden vor der Ausführung zurückgewiesen. Erfolgreiche Ergebnisse stehen in `structuredContent.result` und zusätzlich als Text für ältere Clients. Fachliche Fehler verwenden MCP `isError: true`.

| Bereich | Werkzeuge | Verhalten |
| --- | --- | --- |
| Kontext | `get_context` | Bereitschaft, Hardware, Einstellungen, Iterationsregeln, Queue und Ordner; über `sections` gezielt auswählbar |
| Musik | `generate_music`, `retry_song` | Neue Songs, Varianten mit `source_song_id` und Wiederholungen in die bestehende Queue stellen |
| Songstatus | `get_song` | Metadaten, Qualitätsstufen, Master und Ergebnis lesen; mit `wait_seconds` optional auf Abschluss warten |
| Qualität und Mastering | `rerender_song`, `master_song`, `select_song_version`, `remove_master` | Fertige Flash-Songs in einer anderen Stufe neu rechnen, fertige Songs mastern, die aktive Fassung wählen; einen Master nur nach Bestätigung entfernen. [Ablauf](#song-hochrechnen-und-mastern) |
| Vorschläge für Spuren und Ende | `propose_master` | Getrennte Spuren messen und Kompressor, EQ und Transienten vorschlagen, wie „Spuren bearbeiten“ im Dialog, dazu ein Fade-out für einen Song, der abbricht |
| Eigene Zielkurven | `list_master_curves`, `create_master_curve`, `rename_master_curve`, `delete_master_curve` | Eigene Kurven für das Mastering auflisten, aus Songs der Bibliothek berechnen, umbenennen und nur nach Bestätigung löschen |
| Abbruch/Löschen | `cancel_job`, `delete_song` | Einen Song, eine Neuberechnung, einen Master oder einen Hintergrundauftrag abbrechen; fertige Songs nur nach Bestätigung durch den Menschen (Elicitation) oder mit `confirm: true` in den Papierkorb legen. Wiederherstellen und endgültig löschen geht nur in der App |
| Bibliothek | `list_songs`, `update_song` | Suche, Favoriten, Status-/Gruppen-/Ordnerfilter, Titel und Ordnerzuordnung |
| Ordner | `save_folder`, `delete_folder` | Anlegen, umbenennen, entfernen; Liste über `get_context`, Songs bleiben beim Entfernen erhalten |
| Modelle | `list_models`, `set_models`, `download_title_model` | Katalog und Auswahl; `set_models` erlaubt Downloads nur mit `download_missing: true` |
| Einstellungen | `update_settings`, `preview_library_move` | Expert Mode, CPU-Verhalten, Sprachmodellgerät, Exportformat, Timeout und vorab prüfbarer Bibliotheksort |
| Bildanalyse | `suggest_music_from_images` | Eine Bildfolge lokal auswerten und zwei Instrumentalvorschläge für dieselbe Szene zurückgeben |
| Audio | `analyze_audio`, `export_file` | Analyse lokaler Dateien; Audio, Lyrics und ZIP exportieren, mit `format` pro Export als WAV, MP3 (128/192/320 kbit/s), AAC, Ogg oder Original |
| Übernahme | `preview_import`, `import_library` | Bestehende Installation prüfen und in eine leere Bibliothek importieren. `skipped_curves` nennt nicht übernommene eigene Zielkurven |
| Stem-Modelle | `list_stem_models`, `set_stem_model` | Trennprofile und Engine prüfen, installierte Revision aktivieren oder die Katalogrevision samt Engine einrichten |
| Trennung | `separate_song`, `list_stem_jobs`, `get_stem_job`, `cancel_stem_job`, `retry_stem_job` | Audioquelle und Zeitbereich trennen, Vorschau erzeugen, Projekt verfolgen und erneut starten |
| Mixer | `list_stem_mixes`, `save_stem_mix`, `add_stem_track`, `generate_stem_track` | Mischfassungen lesen und speichern, externe oder mit ACE-Step erzeugte Spuren als Kanal hinzufügen |
| Stem-Reparatur | `scan_stem_artifacts`, `preview_stem_repair`, `repair_stem_track` | Spur durchsuchen, Vorher-Nachher-WAVs erzeugen und eine ausgerichtete Ersatzspur rendern |
| Stem-Export | `export_stems`, `list_stem_exports`, `get_stem_export`, `cancel_stem_export` | Einzelspuren, Mix oder ZIP rendern und lokale Ergebnisdateien ermitteln |
| Hintergrundaufträge | `get_operations` | Alle aktiven/letzten Aufträge oder einen Auftrag per `operation_id` lesen; Abbruch über `cancel_job` |
| Fehlersuche | `get_debug_report`, `read_debug_log`, `draft_issue` | Fehlerbericht und Logs lesen und ein GitHub-Issue entwerfen. Nur mit dem Labs-Schalter sichtbar. [Ablauf](#fehler-untersuchen-und-melden) |

`list_models` mit `{"view":"installed"}` liefert vollständig verifizierte Modellkombinationen mit `selection`, Ausgabetyp, Verfügbarkeit und gegebenenfalls dem Grund einer Sperre. Ohne Argumente liefert das Tool den vollständigen Katalog. Für einen Modellvergleich pro Profil dessen `selection` an `get_context` mit `sections: ["policy"]` übergeben und anschließend als `model_selection` in einem eigenen `generate_music`-Aufruf verwenden. Jeder Song speichert seine Modellwahl. `set_models` ändert die Studio-Voreinstellung.

Die Fähigkeiten des gewählten Profils bestimmen Dauer, Varianten und Eingaben. Dazu gehören je nach Profil Prompt, Stil, Lyrics, Instrumentalmodus, Seed, Taktzahl für kurze Clips oder YuE2-Samplingparameter. Text2midi liefert MIDI. ACE-Step übernimmt ausgelassene Samplingwerte aus dem Studio oder der Hardwareempfehlung. Bei einem leeren Titel kann ACE-Step das gemeinsame Titelmodell herunterladen.

`generate_music` mit `source_song_id` übernimmt die gespeicherte Anfrage und erzeugt standardmäßig eine Variante. Direkt mitgegebene Generierungsparameter überschreiben gezielt die geerbten Werte; ohne Quellsong gelten die Studio-Vorgaben. Modelle und Expert-Mode-Regeln werden wie in der Oberfläche geprüft. Bei CPU oder unbekanntem Backend gilt das gespeicherte Verhalten für mehr als 30 Iterationen. Bei `ask` muss der Agent `cpu_iteration_decision: "limit_30"` oder `"continue"` übergeben; eine gespeicherte Begrenzung bleibt maßgeblich. Eine begrenzte Wiederholung erzeugt einen neuen Song und erhält die ursprüngliche Anfrage.

`get_context` liefert standardmäßig den gesamten Arbeitskontext. Für Fortschritt reicht `{"sections":["queue"]}`, für Ordner `{"sections":["folders"]}`. Weitere Bereiche sind `status`, `settings` und `policy`. Eine optionale `selection` erlaubt die Iterationsprüfung für eine andere Modellkombination, `refresh` aktualisiert den Hardwarebeleg.

`list_songs` bietet `limit` (1–100, Standard 25), `offset`, `total` und `next_offset`; auch Bibliotheken mit mehr als 500 Einträgen sind vollständig erreichbar. `folder: "none"` wählt unzugeordnete Songs. `get_song` liest standardmäßig sofort und wartet mit `wait_seconds` höchstens 30 Sekunden. Die Ergebnisstruktur bleibt gleich; `completed`, `timed_out` und `progress` ergänzen die Songdaten. Ein Timeout beendet keinen Song. Wird ein fertiger Song neu gerechnet oder gemastert, bleibt `status` auf `done`, und `completed` ist bis zum Ende dieses Auftrags `false`.

Modellinstallation, Titelmodelldownload, Bild- und Audioanalyse, Zielkurven, Vorschläge für das Mastering, Import und Export liefern sofort eine `operation_id`. `get_operations` liefert immer eine `operations`-Liste mit `running`, `cancelling`, `completed`, `cancelled` oder `failed`, Fortschritt und Ergebnis. Mit `operation_id` enthält sie nur diesen Auftrag, ohne Filter alle verfügbaren Aufträge. Die letzten 100 Operationsdatensätze werden bis zum App-Neustart aufbewahrt; Songaufträge sind unabhängig davon dauerhaft in der Bibliothek gespeichert. `cancel_job` erwartet als `target` `"song"`, `"operation"`, `"rendition"` oder `"master"` und die passende `id`. Abbruch betrifft nur diesen Auftrag; fertige Songs werden dabei niemals gelöscht.

### Musik aus Bildern

Die Bildanalyse ist standardmäßig ausgeschaltet. Nur in der App lässt sie sich unter **Einstellungen → Modelle → Text & Bild → Musik aus Bildern** installieren und aktivieren. Wenn MCP ebenfalls aktiv ist, können authentifizierte Clients die Analyse nutzen. Das [DaVinci-Resolve-Plugin](https://github.com/rabbitfiremediacreation/music-generator-davinci-resolve-plugin) überträgt Standbilder ausschließlich über eine lokale MCP-Verbindung.

1. Vor dem Lesen der Bilder über `tools/list` das Werkzeug prüfen. Bei `list_models` mit `{"view":"installed"}` müssen unter `vision_model` die Felder `enabled`, `verified` und `runtime_available` wahr sein.
2. `suggest_music_from_images` mit `frames` und `duration` aufrufen. `frames` enthält ein bis fünf JPEGs als Base64-Zeichenketten in zeitlicher Reihenfolge, ohne Data-URL-Präfix. Pro JPEG sind 16 bis 512 Pixel je Kante und maximal 96 KiB vor der Kodierung erlaubt. Die gewünschte Musikdauer in Sekunden muss größer als 0 und höchstens 900 sein.
3. Mit der zurückgegebenen `operation_id` über `get_operations` warten. Bei `completed` enthält `operations[0].result.suggestions` zwei Vorschläge mit `prompt`, `style`, `bpm` und `timesignature`. Zum Abbrechen `cancel_job` mit `{"target":"operation","id":"<operation_id>"}` aufrufen.
4. Eine Idee auswählen und gegebenenfalls bearbeiten. Erst ein eigener Aufruf von `generate_music` erzeugt Musik. Nur vom aktiven Profil unterstützte Parameter übernehmen.

Die Analyse verarbeitet die Bilddaten im Arbeitsspeicher. Im Auftragsverlauf stehen die Musikvorschläge ohne JPEGs. Wie bei anderen MCP-Werkzeugen kann der Client eigene Protokolle anlegen.

### ACE Music v1 Flash

Das Modell stammt von [ACE Music](https://acemusic.ai) und rechnet nur auf dem Rechner, auf dem die Desktop-App läuft. Der Lizenz stimmst du dort im Dialog der Modellauswahl zu. Vorher lehnt MCP Generierung, Auswahl und Download ab.

Sprache, Tempo, Tonart, Taktart und die übrigen Optionen von Flash gehören in das Feld `flash`. `tools/list` nennt alle Optionen und die meisten Grenzen. Den Rest prüft die App beim Einreihen, etwa den Aufbau der Partitur und ihre Länge in Bytes. Länge und Schritte stehen wie bei anderen Modellen in `duration` und `inference_steps`.

```json
{
  "style": "warm indie pop, female vocals",
  "lyrics": "[verse]\nDie Stadt wird leise",
  "duration": 90,
  "inference_steps": 24,
  "flash": {"language": "de", "bpm": 96, "keyscale": "A minor", "timesignature": "4"}
}
```

**Verlängern:** Songs der nativen Flash-Engine lassen sich als neue, längere Version fortsetzen. `duration` ist die neue Gesamtlänge, `lyrics` der vollständige Songtext. `seconds` ist die Stelle, ab der neu geschrieben wird, am besten 10 Sekunden vor dem Ende.

```json
{
  "source_song_id": "SONG_ID",
  "duration": 120,
  "lyrics": "[verse]\nDie Stadt wird leise\n[outro]\nBis morgen",
  "flash": {"retake": {"song_id": "SONG_ID", "seconds": 80, "extend": true}}
}
```

`flash` ersetzt alle geerbten Flash-Optionen des Ausgangssongs. Ohne `flash` übernimmt eine Variante sie, beginnt aber immer einen neuen Song.

**Andere Qualität:** `rerender_song` rechnet einen fertigen Song in einer anderen Stufe neu, siehe [Song hochrechnen und mastern](#song-hochrechnen-und-mastern).

**Gib den MCP-Zugang nicht an andere weiter.** Flash anderen als Dienst anzubieten, braucht eine eigene Lizenz von ACE Music. [Grund und Umfang](ace-music-flash.md#mcp-und-handyzugriff)

## Typischer Ablauf

1. `list_models` mit `{"view":"installed"}` und die Generierungsregeln über `get_context` lesen.
2. Bei Bedarf eine vorhandene Modellkombination mit `set_models` aktivieren. Downloads nur ausdrücklich mit `download_missing: true` erlauben und den zurückgegebenen Auftrag verfolgen.
3. `generate_music` aufrufen, beispielsweise:

   ```json
   {
     "prompt": "Ruhige nächtliche Autofahrt mit warmem E-Piano",
     "style": "trip hop, mellow, dub bass",
     "title": "Night Drive",
     "instrumental": true,
     "duration": 30,
     "variants": 2,
     "inference_steps": 20
   }
   ```

4. Für die zurückgegebenen IDs `get_song`, optional mit `wait_seconds: 30`, abfragen. Erst `status: "done"` bestätigt ein fertiges Ergebnis. `result_meta` enthält tatsächliche Dauer und mögliche Warnungen.
5. Optional `update_song` für Favorit/Ordner aufrufen und `export_file` mit `kind: "audio"`, Song-`id` und absolutem `destination` starten. Anschließend `get_operations` mit der `operation_id` bis zum Abschluss abfragen. Ein MP3-Export mit 320 kbit/s sieht so aus:

   ```json
   {"kind":"audio","id":"SONG_ID","destination":"/Users/me/Music/Night Drive.mp3","format":"mp3_320"}
   ```

   `format` gilt nur für diesen Export und ändert die Studio-Voreinstellung nicht. Mögliche Werte sind `wav`, `mp3_128`, `mp3` (192 kbit/s), `mp3_320`, `aac`, `ogg` und `original`. `get_context` mit `{"sections":["settings"]}` liefert in `export_formats` die Formate, für die auf diesem Rechner ein Encoder vorhanden ist. Ohne `format` gilt die gespeicherte Voreinstellung. Wie in der Oberfläche bedeutet dabei die Voreinstellung `wav`, dass die erzeugte Datei unverändert exportiert wird; das Ziel braucht dann deren Endung, also beispielsweise `.mp3` für eine importierte MP3-Datei.

## Song hochrechnen und mastern

Der Song muss fertig sein und bleibt währenddessen abspielbar. `export_file` geht erst wieder, wenn nichts mehr gerechnet wird. Alle Fassungen gehören zum selben Bibliothekseintrag. Ein Master gehört zu genau einer Qualitätsstufe, deshalb **erst die Qualität, dann der Master**.

1. Nur bei ACE Music v1 Flash: Stufe neu rechnen. Die Antwort enthält die `id` des Auftrags in `rendition`.

   ```json
   {"id":"SONG_ID","steps":32}
   ```

   | Rechenverfahren des Songs (`params.flash.sampler`) | Standard | Hoch | Extra hoch | Ultra |
   | --- | --- | --- | --- | --- |
   | `midpoint` oder ohne Angabe | 16 | 24 | 32 | 100 |
   | `euler` | 32 | 48 | 64 | 100 |
   | `ab3` | 31 | 47 | 63 | 100 |

2. `get_song` mit `wait_seconds: 30` wiederholen, bis `completed` `true` ist. `status` bleibt die ganze Zeit `done`. Danach in `renditions` prüfen, ob die Stufe `done` ist. Die Fassung mit den meisten Schritten ist dann aktiv.
3. Mit `master_song` die aktive Stufe mastern:

   ```json
   {"id":"SONG_ID","tracks":true,"preset":"balanced","style":"pop","style_amount":50,"low_end":50,"spectral":"gentle","maximizer":"adaptive","loudness":"streaming","mix":{"vocals":0.5}}
   ```

   Einen [VST3-Effekt](mastering.md#vst3-effekt) kann nur der Nutzer in der App wählen. `master.effect` nennt den des letzten Masters. Ein neuer Master über `master_song` hat keinen.

   `tracks` ist Pflicht: `true` arbeitet mit getrennten Spuren, `false` mit der Stereosumme. Die übrigen Werte sind optional, ohne Angabe gelten `balanced`, `gentle`, `off`, `preset`, keine TikTok-Optimierung und ein unveränderter Mix. `mix` und `treatment` wirken nur mit `tracks: true`. `style` wählt die Zielkurve der Klangbalance: `neutral`, `pop`, `electronic`, `rock`, `hip_hop` oder `acoustic`. Ohne `style` (oder mit `null`) erkennt die App den Stil aus Stil, Prompt oder Caption des Songs, in dieser Reihenfolge, wie „Automatisch“ im Dialog. `style_amount` (0 bis 100, Vorgabe 50) ist die Stilstärke: Bei 0 bleibt der Stil in den Grenzen des Presets, bei 100 darf er sie um bis zu 3 dB je Band überschreiten. `neutral` nutzt sie nicht. `low_end` (0 bis 100, Vorgabe 50) ist die Tiefbass-Kontrolle: Sie senkt Töne unter etwa 120 Hz, die über die Zielkurve hinausragen, um höchstens 6 dB, mit `tracks: true` auf der Bassspur, sonst auf der Summe. Bei 0 ist sie aus, siehe [Tiefbass](mastering.md#tiefbass). Alte Master ohne diesen Wert hatten sie nicht und gelten als 0. `dynamic_eq` ist der [dynamische EQ](mastering.md#dynamischer-eq), ohne Angabe aus. Er nimmt je Spur oder für den ganzen Song bis zu drei Bänder, zum Beispiel `{"song":[{"frequency":3000,"q":1,"threshold":-6,"reduction":3}]}`. Bänder für `vocals`, `drums`, `bass` und `other` wirken nur mit `tracks: true`. `exciter` (0 bis 100, ohne Angabe aus) ist der [Exciter](mastering.md#exciter): Er ergänzt neue Obertöne im ganzen Song. Bei 50 werden die Höhen von 9 bis 16 kHz etwa 4 dB lauter, bei 100 etwa 8 dB. `transients` formt die [Schläge des ganzen Songs](mastering.md#transienten), zum Beispiel `{"attack":4,"sustain":-1}`, jeweils −6 bis +4 dB zusätzlich zum Preset, ohne Angabe neutral. `fade_out` (0 bis 15 Sekunden, ohne Angabe aus) lässt das Ende verklingen, siehe [Fade-out](mastering.md#fade-out). Das Preset bleibt der Klangcharakter darüber, siehe [Zielkurven](mastering.md#zielkurven). Statt `style` wählt `"curve":{"id":"KURVEN_ID"}` eine eigene Kurve aus `list_master_curves`. Beides zusammen oder eine unbekannte ID lehnt `master_song` ab. Steht in der Liste `"width":true`, folgt der Master auch der Breite ihrer Songs, in den Grenzen des Presets. Kurven aus älteren Versionen haben `false` und behalten die Breite des Presets. `create_master_curve` berechnet eine Kurve mit `{"name":"Trip-Hop","song_ids":["SONG_ID"]}` aus 1 bis 20 fertigen Songs und liefert eine `operation_id`. `rename_master_curve` mit `{"id":"KURVEN_ID","name":"Nacht"}` ändert nur den Namen. `delete_master_curve` löscht die Kurve nach derselben Bestätigung wie `delete_song`; fertige und wartende Master behalten ihre Werte. Dateien außerhalb der Bibliothek gibt es nur in der App, weil nur der Systemdialog Zugriff auf sie gibt. `loudness` ist `preset`, `streaming`, `apple` oder `loud`. Die −16 LUFS von `apple` sind ein Richtwert der App, keine offizielle Angabe von Apple für Musik. `tiktok` ist die TikTok-Optimierung: `off` (Vorgabe), `full_stereo`, `mono_highs` (empfohlen) oder `mono`. Für einen Song auf TikTok passt `"tiktok":"mono_highs"` zusammen mit `"loudness":"streaming"`, denn anders als der Dialog ändert `tiktok` die Lautheit nicht. Das kann den metallischen Klang nach der Kodierung dort mildern, ist aber ein Richtwert der App und keine Vorgabe von TikTok, siehe [TikTok-Optimierung](mastering.md#tiktok-optimierung). `treatment` stellt Kompressor und EQ einzelner Spuren ein, zum Beispiel `{"vocals":{"compressor":{"threshold":6,"ratio":2,"attack_ms":10,"release_ms":150},"equalizer":{"low":{"frequency":100,"gain":0},"mid":{"frequency":300,"gain":-1},"high":{"frequency":5000,"gain":1.5}}}}`. Die Drums formen zusätzlich ihre Anschläge mit `transients`, zum Beispiel `{"drums":{…,"transients":{"attack":2,"sustain":-1}}}`, jeweils −6 bis +4 dB. Ohne `transients` bleiben sie neutral. Bei anderen Spuren lehnt `master_song` Werte ungleich 0 ab. Fehlende Spuren folgen dem Vorschlag der App, Werte außerhalb der Grenzen lehnt `master_song` ab. [Wirkung der Einstellungen](mastering.md), [Grenzen](mastering.md#kompressor-und-eq-je-spur), [Transienten](mastering.md#transienten)
   **Vorschläge anpassen:** `propose_master` misst die getrennten Spuren und liefert dieselben Vorschläge wie der Dialog unter „Spuren bearbeiten“:

   ```json
   {"id":"SONG_ID","preset":"punchy"}
   ```

   Optional sind `preset`, `style` oder `curve` und `style_amount`, mit denselben Vorgaben wie bei `master_song`. Das Werkzeug liefert eine `operation_id`, denn die erste Messung eines Songs von vier Minuten dauert einige Sekunden. `cancel_job` mit `target: "operation"` bricht sie ab. Im Ergebnis geht `treatment` unverändert oder angepasst an `master_song`, zusammen mit `tracks: true` und denselben übrigen Werten. Stille Spuren fehlen darin. `style` nennt den angegebenen oder erkannten Stil, mit einer eigenen Kurve ist er `null`. `fade_out` nennt eine passende Dauer in Sekunden, wenn der Song abbricht, sonst `null`. Biete sie an oder übergib sie an `master_song`, wenn ein Fade-out gewünscht ist. `propose_master` trennt nichts und lädt nichts herunter. Hat der Song noch keine getrennten Spuren, ist `treatment` `null`. Dann `master_song` mit `tracks: true` und ohne `treatment` aufrufen: Der Master trennt die Spuren und folgt selbst dem Vorschlag.

4. Wieder mit `get_song` warten und `master.status` prüfen. `master.result` enthält in `options.style` die verwendete Stilrichtung, auch eine erkannte, oder in `options.curve` die Werte der eigenen Kurve (die Breite in `side`), und in `options.style_amount` die Stilstärke, außerdem die Lautheit vorher und nachher, `true_peak` in dBTP, die geschätzte Begrenzung in dB (`limiting` für die lautesten Stellen, `deepest` für die höchste Spitze), in `way` die Grundlage und mit getrennten Spuren in `treatment` die Werte, die jede Spur bekam. `fallback` heißt, dass die Trennung fehlschlug und die Stereosumme gemastert wurde, den Grund nennt dann das Feld `fallback`. `audible: true` warnt vor hörbarer Begrenzung. `reach` sagt bei einem Lautheitsziel, wie es ausging: `reached` (auf 0,5 LU), `capped` (leiser, weil mehr als 12 dB Begrenzung nötig gewesen wären) oder `missed` (etwa Stille). [Lautheitsziele](mastering.md#lautheitsziele)
5. `export_file` liefert die aktive Fassung.

`active_version` in `get_song` nennt die Schritte und ob der Master aktiv ist. `master` beschreibt immer den letzten Auftrag der aktiven Stufe, `path` immer deren Original. `masters` enthält den letzten Auftrag jeder Stufe samt `steps`. So siehst du auch, wie ein Master ausging, wenn inzwischen eine andere Stufe aktiv ist. `completed` wird erst `true`, wenn keiner dieser Aufträge mehr läuft.

- **Fassung wählen:** `select_song_version` mit `{"id":"SONG_ID","steps":16}` für eine andere Stufe oder mit `{"id":"SONG_ID","master":false}` für das Original statt des Masters.
- **Abbrechen:** `cancel_job` mit `{"target":"rendition","id":"AUFTRAGS_ID"}` oder `"target":"master"`. Gemeint ist die `id` aus `renditions` oder `masters`, nicht die des Songs. Sie gilt für jeden Versuch dieser Stufe. Nach einem Neustart den alten Abbruch deshalb nicht wiederholen, er träfe den neuen Versuch. `cancelled: false` heißt, dass unter dieser ID nichts wartet oder läuft.
- **Master entfernen:** `remove_master` mit `{"id":"SONG_ID","master_id":"MASTER_ID"}` löscht genau diesen Master, mit derselben Bestätigung wie `delete_song`. Die ID steht in `masters`. Das Original bleibt.
- **Abgelehnt** werden Entwürfe, fortgesetzte Songs, unfertige Songs, MIDI und fehlende Modelle. `tracks: true` braucht die Trenn-Engine und das Modell `htdemucs`, außer der Song hat schon vollständige [getrennte Spuren](mastering.md#getrennte-spuren). Keines der Werkzeuge lädt etwas herunter.
- **Lizenz:** `rerender_song` braucht die Zustimmung aus dem Dialog der Desktop-App.

## Vom Song zum Stem-Mix

1. Mit `list_stem_models` die verfügbaren Rollen und den Status des Trennmodells prüfen. Für eine Installation `set_stem_model` mit `download_missing: true` aufrufen. In `pin` gehören `model` (die Katalog-`id`), `repository` und `revision`. Bei `native_available: true` braucht HTDemucs kein zusätzliches PyTorch-Paket. Für `engine: "audio_cpp"` lass die Inferenzparameter auf den Standardwerten. Eigene Einstellungen und ein Rückfall nach einem Fehler von audio.cpp brauchen `pytorch_available: true`. Bei fehlender passender Engine kann der freigegebene Download auch die Laufzeit umfassen. Den Auftrag mit `get_operations` verfolgen.
2. `separate_song` nimmt genau eine Quelle entgegen. `song_id` bezeichnet einen Bibliothekstitel, `source_id` die verwaltete Quelle eines früheren Projekts und `path` eine zugängliche Audiodatei auf dem Desktop-Rechner. Das folgende Beispiel trennt acht Sekunden Gesang und Begleitung.

   ```json
   {"song_id":"SONG_ID","model_id":"htdemucs","name":"Refrain","start":12,"end":20,"preview":true,"outputs":["vocals","instrumental"]}
   ```

   Ohne `outputs` übernimmt `separate_song` alle nativen Spuren des gewählten Modells und die Rekonstruktionsdifferenz. Eine explizite Auswahlliste übernimmt genau die angegebenen Spuren. Für eine vollständige Rekonstruktion mit HTDemucs 6s verwende `["drums","bass","other","vocals","guitar","piano","residual"]`. Ein Instrumentenpaar wie `["piano","no_piano"]` enthält das Klavier und die Summe der übrigen Schätzungen. Für Gesang heißt die Begleitspur `instrumental`. Die optionalen Parameter `shifts`, `segment` (Sekunden), `overlap`, `transition_power`, `no_split` und `num_workers` werden mit dem Auftrag gespeichert.

3. Mit der zurückgegebenen Projekt-ID `get_stem_job` aufrufen. Bei `status: "done"` liefert `include_mix: true` den `default_mix` mit den tatsächlichen Kanälen und dem vollständigen Framebereich. Für eine vorhandene Fassung `list_stem_mixes` verwenden.
4. Im Mix beispielsweise am Kanal `vocals` den Wert `gain_db` auf `-3` setzen. Kanal-EQ, Kompressor, Limiter, Stereobreite und Filter stehen in `fx`. `first` und das exklusive `end` verwenden Projektframes, Fades verwenden Sekunden. Mit `save_stem_mix` Projekt-`id`, `name` und den bearbeiteten `mix` speichern. Zum Aktualisieren die ID der Fassung im Feld `version` mitsenden.
5. Die ID der gespeicherten Fassung als `version_id` an `export_stems` übergeben. Der Export übernimmt ihren Zustand beim Einreihen. Bei Einzelspuren und Paketen übernimmt er die Export-Häkchen, wenn `selected` fehlt. Auch ein direkt übergebener `mix` wird unterstützt.

   ```json
   {"request":{"project_id":"PROJEKT_ID","version_id":"FASSUNGS_ID","kind":"mix","format":"wav","wav_format":"pcm24"}}
   ```

6. Mit der Export-ID `get_stem_export` abfragen. Bei `export.status: "done"` enthält `local_files` die fertigen Dateien auf dem Desktop-Rechner.

### KI-Spuren und Reparatur

- `generate_stem_track` erzeugt mit einem installierten ACE-Step 1.5 Base- oder XL Base-Profil eine Instrumentenspur zum Mix. Dafür ein verfügbares Profil aus `list_models(view=installed)` als `selection` übergeben. `project_id`, `track` (zum Beispiel `"bass"`) und `name` sind erforderlich. Optional sind `prompt` und entweder ein gespeicherter `version_id` oder ein direkt übergebener `mix`. Ohne beides dient der Standardmix als Grundlage. Die Modellauswahl gilt pro Auftrag und unterliegt den Expert-Mode- und Hardware-Regeln.
- `scan_stem_artifacts` erhält `project_id` und die Spur-`role`, zum Beispiel `"vocals"`. Der Scan markiert mögliche tonale Artefakte über die ganze Spur. Jeder Fund in `result.regions` kann direkt als `selection` für Vorschau oder Reparatur dienen.
- `preview_stem_repair` erhält Projekt, Rolle, `selection` und einen vorhandenen absoluten Ordner als `destination`. Es schreibt zwei zeitgleiche Stereo-WAVs in einen neuen Unterordner und liefert die lokalen Pfade in `result.before` und `result.after` sowie `first_frame`, `frames` und `rate`. Die Auswahl darf bis zu 20 Sekunden umfassen. Die WAVs enthalten an beiden Enden bis zu 250 ms Kontext.
- `repair_stem_track` erzeugt eine Ersatzspur in voller Projektlänge und erhält die ursprüngliche Audiodatei. Eine Spektralauswahl enthält `first`, `end`, `low_hz`, `high_hz` und `reduction_db`. Für De-Click oder De-Crackle die Frequenzangaben durch `"effect":{"kind":"de_click","sensitivity":60}` beziehungsweise `"de_crackle"` ersetzen, für den Spektralfilter durch `"effect":{"kind":"spectral_filter","strength":"gentle"}` oder `"strong"`. `whole_track: true` wendet das gewählte Verfahren auf die gesamte Spur an. In der Vorschau geben `first` und `end` bei dieser Einstellung den Hörbereich an.

Alle vier Aufrufe liefern eine `operation_id`. Status und Ergebnis stehen in `get_operations`, bei der KI-Spur zusätzlich der Generierungsfortschritt. Zum Abbrechen `cancel_job` mit `target: "operation"` und der ID aufrufen. Für eine neue KI-Spur zum Beispiel `{"role":"LAYER_ID","name":"Bass","gain_db":0,"pan":0,"mute":false,"solo":false,"fade_in":0,"fade_out":0}` an `mix.tracks` anhängen. Für eine reparierte Spur die zurückgegebene Rolle als `replacement` am vorhandenen Kanal setzen. Beide Änderungen werden mit `save_stem_mix` gespeichert. Ein vorhandenes `replacement` kann auch das Ergebnis eines [VST3-Effekts](stem-separation.md#vst3-effekt-je-spur) sein, den der Nutzer in der App gewählt hat. Wer die Spur behalten will, lässt es stehen. Eine Reparatur dieser Rolle enthält den Effekt fest. Wählen, ändern oder starten können Agenten keinen. Dynamischer EQ und De-Esser stehen im Mix-Snapshot und werden beim Abspielen und Rendern berechnet.

## Fehler untersuchen und melden

Ein Coding-Agent kann nachsehen, was schiefgegangen ist, und ein passendes Issue für [das Projekt](https://github.com/rabbitfiremediacreation/music-generator-desktop) entwerfen. Fehler gehören auf die [Issues-Seite](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues).

**Einschalten:** Unter **Einstellungen → Labs** die **Debug-Funktionen für MCP** einschalten und speichern. Das geht nur in der App, `update_settings` lehnt den Schalter ab. Ohne ihn fehlen die Werkzeuge in `tools/list`, und Aufrufe werden abgelehnt.

1. `get_debug_report` liefert App-Version, Rechner, Einstellungen, installierte Engines und die letzten fünf Fehler als Markdown, dazu in `logs` die Logdateien.
2. `read_debug_log` liest das Ende einer dieser Dateien, zum Beispiel `{"name":"desktop.log","lines":100,"search":"error"}`. Möglich sind höchstens 400 Zeilen aus dem letzten MiB. Andere Dateien sind nicht erreichbar.
3. `draft_issue` nimmt `title` und `body` und gibt den fertigen Text mit einer Adresse zurück, die das ausgefüllte Formular auf GitHub öffnet. Der Bericht wird angehängt, außer mit `include_report: false`. Ist der Text für eine Adresse zu lang, ist `body_in_url` `false` und du fügst `body` selbst ein.

**Du entscheidest:** Alle drei Werkzeuge lesen nur. Die App veröffentlicht nichts. Der Skill `report-problem` weist den Agenten an, zuerst nach vorhandenen Issues zu suchen, dir den vollständigen Text zu zeigen und ihn nur nach deiner Zustimmung mit eigenen GitHub-Werkzeugen zu veröffentlichen. Die App kann nicht prüfen, ob er sich daran hält. Gib ihm GitHub-Zugriff deshalb am besten nur mit Rückfrage.

**Privates:** Ordnerpfade, Benutzernamen in Pfaden und übliche Zugangsschlüssel werden ausgeblendet. Logs und Fehlermeldungen können trotzdem Songtexte, Titel oder Dateinamen enthalten. Lies den Text vor dem Veröffentlichen.

Ohne Agent gibt es unter **Einstellungen → Problem melden** eine Vorlage zum Kopieren.

## Protokoll 2026-07-28

Der Server verwendet rmcp 3.12 und unterstützt den aktuellen Protokollstand `2026-07-28` ohne `initialize`-Handshake. Ältere Clients mit `initialize` (bis `2025-11-25`) funktionieren unverändert.

- **Rückfragen an den Menschen (MRTR, SEP-2322):** Fehlt bei `delete_song`, `remove_master`, `delete_master_curve` oder `delete_folder` die Bestätigung, existiert das Exportziel bei `export_file` bereits oder verlangt die gespeicherte CPU-Regel eine Entscheidung, antwortet der Server Clients mit Formular-Elicitation mit `resultType: "input_required"`. Der Client fragt seinen Nutzer und wiederholt den Aufruf mit `inputResponses`. Eine Ablehnung ändert nichts. Clients ohne Elicitation erhalten wie bisher eine Fehlermeldung und müssen `confirm`, `overwrite` beziehungsweise `cpu_iteration_decision` ausdrücklich setzen. Agenten sollen diese Felder nur nach Zustimmung des Nutzers setzen.
- **Native Tasks (SEP-2663):** Clients mit der Extension `io.modelcontextprotocol/tasks` erhalten für Hintergrundaufträge wie Export, Modelldownload, Analyse, Import oder Stem-Reparatur einen Task statt nur einer `operation_id`. Die Task-ID entspricht der Operations-ID. `tasks/get`, `tasks/cancel`, `get_operations` und `cancel_job` beobachten und steuern also denselben Auftrag. Fachliche Fehler stehen als `isError` im Task-Ergebnis.
- **Skills (SEP-2640):** `skills/list` liefert die Arbeitsabläufe `create-music` (vom Briefing über Qualität und Mastering bis zum MP3-Export), `stem-mix` (Trennung, Mix, KI-Spur, Reparatur, Export) und `report-problem` (Fehler untersuchen, Issue entwerfen). Die Dateien liegen unter `skill://<name>/SKILL.md` und sind auch über `resources/list` und `resources/read` erreichbar.
- **Cache-Hinweise (SEP-2549):** Werkzeug-, Prompt-, Ressourcen- und Skill-Kataloge sind fünf Minuten gültig und nur für den anfragenden Client cachebar (`cacheScope: "private"`). Live-Zustand wie Queue oder Songs ist nie frisch und wird jedes Mal neu gelesen.
- **Neue Werkzeugliste nach einem App-Update:** Die Liste ändert sich nur mit der App-Version und mit dem Labs-Schalter für die [Debug-Funktionen](#fehler-untersuchen-und-melden). Clients mit Protokoll `2026-07-28` können sie über `subscriptions/listen` mit `toolsListChanged` verfolgen, siehe [Werkzeugliste nach einem App-Update](#werkzeugliste-nach-einem-app-update).
- **Titel:** Jedes Werkzeug hat einen lesbaren `title` für Freigabedialoge und Werkzeuglisten.

## Werkzeugliste nach einem App-Update

Ein Agent kennt die Werkzeugliste, die sein Client zuletzt geladen hat. Kennt er nach einem Update der App ein Werkzeug oder Argument nicht, ist meist diese Liste veraltet. Dasselbe gilt, nachdem du die Debug-Funktionen ein- oder ausgeschaltet hast.

- **HTTP mit Protokoll `2026-07-28`:** Der Client hält einen Stream über `subscriptions/listen` offen. Er endet mit der alten App. Beim erneuten Öffnen meldet der Server sofort `notifications/tools/list_changed`, weil er nicht wissen kann, welche Liste der Client kennt. Claude Code 2.1.355 lud die Liste im Versuch daraufhin ohne Zutun neu.
- **Ältere Clients und die stdio-Brücke:** Sie erfahren nichts vom Neustart. Der Server führt keine Sitzungen und bietet keinen Stream per `GET`, und die Brücke leitet nur einzelne Antworten weiter. Sie kündigt `listChanged` deshalb nicht an. Die MCP-Verbindung im Client neu herstellen oder eine neue Sitzung beginnen.
- **Hinweis für Agenten:** Das Ergebnis von `master_song` und Fehler bei unbekannten Werkzeugen oder Argumenten erinnern daran, die Liste neu zu laden.

## Ressourcen und Prompt

Es gibt JSON-Ressourcen unter `music://status`, `music://settings`, `music://models` und `music://queue`, sowie Templates `music://songs/{id}` und `music://operations/{id}`. Audiopfade gehören zum Computer, auf dem die Desktop-App läuft; Audiodateien werden nicht als große Base64-Blöcke in den Modellkontext kopiert. Der Prompt `create_music` mit Argument `brief` beschreibt den vollständigen Arbeitsablauf für Clients ohne Skills-Extension. Die Skill-Dateien `skill://create-music/SKILL.md`, `skill://stem-mix/SKILL.md` und `skill://report-problem/SKILL.md` erscheinen ebenfalls in der Ressourcenliste.

## Dateizugriff und Grenzen

- Die erste Modelleinrichtung und neue macOS-Ordnerfreigaben erfolgen über die nativen Dialoge. MCP umgeht die App Sandbox nicht. Analyse-, Import- und Exportpfade müssen absolut und für die App zugänglich sein.
- Audioanalyse akzeptiert dieselben Formate wie die Oberfläche und höchstens 60 MiB. Modell-/Konfigurationsarbeiten nutzen dieselbe exklusive Laufzeitsteuerung wie die Oberfläche; Konflikte liefern verständliche Fehler.
- Bibliotheksexporte mit `export_file` benötigen eine freie aktive Laufzeit; bereits eingereihte Songs laufen anschließend weiter. Sie nutzen `format` oder ohne Angabe das eingestellte Exportformat; die Dateiendung muss passen. Vorhandene Dateien bleiben ohne Zustimmung per Elicitation oder `overwrite: true` erhalten. Exporte werden zunächst separat erstellt und erst nach Erfolg veröffentlicht. Datenbank-, Modell- und Original-Song-Verzeichnisse sind als Exportziele gesperrt.
- `update_settings` wartet auf den Abschluss der Änderung, einschließlich eines Bibliotheksumzugs. Einen Umzug vorher mit `preview_library_move` prüfen; er benötigt eine leere Warteschlange.
- MCP steuert Backend-Aufgaben. Native Fensterdialoge, Mikrofonaufnahme, UI-Layout und Playerbedienung bleiben in der Oberfläche.
- Große Downloads und echte Musikberechnung benötigen weiterhin passende Modelle, Speicher und Rechenzeit. Die automatisierten MCP-Integrationstests verwenden eine isolierte Bibliothek und einen simulierten Tauri-Fensterlaufzeitkern; sie behaupten keine neue Hardware-/Audioabnahme.

## Entwicklung und Tests

Rust 1.89+ ist erforderlich. Nach `npm ci` und `npm run build`:

```sh
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
```

Die MCP-Tests prüfen Schema-/Protokollverhalten, echte lokale HTTP-Anfragen, Authentifizierung und Größenlimits, gemeinsame Bibliotheksänderungen, CPU-Regeln, Abbruchrennen, Seitennavigation, asynchrone Ergebnisse sowie Exportveröffentlichung ohne unbeabsichtigtes Überschreiben.
