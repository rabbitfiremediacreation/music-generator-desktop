# VST-3-Host

Lädt VST-3-Effekte für den Music Generator, rechnet Audiodateien durch sie hindurch und zeigt ihre Fenster ([#376](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/376)). Fremder Code läuft nie im Prozess der App. Für macOS auf Apple Silicon und Windows x64, nicht für Linux. Die App nutzt ihn im [Mastering](../../docs/mastering.md#vst3-effekt).

## Aufbau

Auf dem Mac:

```
App (Sandbox)                 XPC-Dienst                    vst3-host
client/ (Rust)   ── XPC ──▶   src/service/ (C)   ─ startet ▶ src/ (C++)
      ▲                       ohne Sandbox,                 ohne Sandbox,
      │                       lädt nie Plug-ins             lädt die Plug-ins
      └────────── JSON-Zeilen über stdin und stdout ────────────┘
```

Unter Windows hat die App keine Sandbox. Deshalb startet `client/` das Programm `vst3-host.exe` aus dem Ordner `vst3-host` neben der App direkt, mit denselben Nachrichten.

| Ordner | Aufgabe |
| --- | --- |
| `src/hosting/` | Suchen, Laden, Rechnen, Zustand, Vorhören. Kennt weder XPC noch die App |
| `src/mac/`, `src/windows/` | Fenster, Tonausgabe, Ereignisschleife, Kindprozess und übliche Ordner je System |
| `src/service/` | XPC-Dienst für macOS. Startet je Verbindung einen Prozess `vst3-host` und beendet ihn, wenn die Verbindung endet |
| `client/` | Rust-Schnittstelle mit `scan`, `check`, `render`, `edit` und `Stream` |
| `tests/` | Tests und Test-Plug-ins, auch abstürzende, hängende und langsam ladende |

**Warum auf dem Mac zwei Prozesse?** Ein Kindprozess der App würde ihre Sandbox erben, ein XPC-Dienst nicht. Weil der Dienst selbst nichts Fremdes lädt, reißt ein Absturz nur den einen Auftrag mit.

**Ende unter Windows:** Jeder Prozess `vst3-host` gehört zu einem Job-Objekt, das ihn beendet, sobald die App endet oder abstürzt. Dasselbe gilt für die Prozesse, in denen die Suche jedes Bundle einzeln lädt. Programme, die ein Plug-in selbst startet, etwa ein Browser zur Anmeldung, laufen weiter.

**Dateien:** Auf dem Mac öffnet die App sie selbst und übergibt die Deskriptoren. `vst3-host` liest `/dev/fd/3` und schreibt `/dev/fd/4`. So greift nie ein fremder Prozess auf den Container der App zu, und macOS fragt nicht nach. Unter Windows bekommt `vst3-host` die Pfade und öffnet sie selbst.

**Rechte:** Auf dem Mac trägt nur `vst3-host` `com.apple.security.cs.disable-library-validation`. `scripts/desktop/build.mjs` baut den Dienst in die App ein, `verify-macos-sandbox.mjs` prüft seine Rechte. Unter Windows hat `vst3-host` dieselben Rechte wie die App, keine zusätzlichen. `verify-bundle.mjs` prüft dort, dass Programm und Lizenztexte im Paket liegen und es startet.

## Nachrichten

Alle Texte sind UTF-8. Die erste Zeile auf stdin ist der Auftrag, `"close"` schließt später das Fenster. Endet stdin, beendet sich der Prozess sofort, auch wenn ein Plug-in hängt.

| Auftrag | Felder |
| --- | --- |
| `scan` | `folders`, `seconds_per_bundle` |
| `check` | `bundle`, `hidden` |
| `render` | `plugin` (`bundle`, `class_id`), `state`, `input`, `output`, `tempo`, `start` |
| `edit` | `plugin`, `state`, `input`, `title`, `hidden`, `tempo`, `start` |
| `live` | `plugin`, `state`, `rate`, `title`, `hidden`, `tempo`, `start` |

`start` ist die Stelle im Song, an der die Datei beginnt, in Samples. `hidden` lässt für Tests Fenster und Ton weg.

| Antwort | Bedeutung |
| --- | --- |
| `effect` | Ein nutzbarer Effekt mit Name, Hersteller, Version und Klassen-ID |
| `failed` | Ein Bundle, das sich bei der Suche nicht nutzen lässt, mit Grund (`problem`) und Details |
| `loading` | Das Plug-in lädt noch oder wartet auf eine Eingabe |
| `open` | Das Fenster ist offen |
| `ready` | Der Live-Effekt ist aktiv und meldet seine Latenz in Samples, auch nach einem Neustart |
| `samples` | Ein verarbeiteter Stereo-Block in der Länge der Anfrage |
| `closed`, `no_window` | Das Fenster wurde geschlossen oder ist nicht verfügbar. Der Live-Effekt läuft weiter |
| `snapshot` | Die aktuell angeforderten Einstellungen als Base64-kodiertes `.vstpreset` |
| `progress` | Fortschritt von 0 bis 1 |
| `state` | Einstellungen als `.vstpreset` in Base64, kurz nach jeder Änderung und am Ende |
| `silent` | Das Fenster ist offen, aber der Ausschnitt lässt sich nicht abspielen |
| `alive` | Lebenszeichen |
| `finished` | Der Auftrag ist erledigt |
| `error` | Der Auftrag ist gescheitert, mit `problem` und `detail` |

Die Namen aller Gründe stehen in `src/hosting/problem.h`. Die App übersetzt sie, `detail` ist englisch und gehört ins Protokoll.

### Live-Betrieb

Nach `ready` sendet der Player über den Rust-Client jeweils einen Block mit `position` (Frame im Song), `reset` (neuer Wiedergabestart oder Sprung) und `samples`. Zwischen App und Host enthält `samples` bis zu 2048 Stereo-Frames als Base64, zuerst alle linken, dann alle rechten Werte in Float32 Little-Endian. Der Host teilt sie in höchstens 512 Frames pro VST3-Aufruf auf. Er arbeitet im Modus `kRealtime` und öffnet kein Audiogerät. Die App übernimmt die Wiedergabe und den Latenzausgleich.

Die Befehle `"show"` und `"hide"` steuern das Fenster unabhängig vom Audiostrom. `"snapshot"` fragt vor dem Mastern den aktuellen Zustand ab. `"close"` beendet die Sitzung. Der Client begrenzt die Wartezeit für eine Audioantwort auf fünf Sekunden, auch wenn das Fenster noch Lebenszeichen sendet.

## Übliche Ordner

| System | Ordner |
| --- | --- |
| macOS | `~/Library/Audio/Plug-Ins/VST3`, `/Library/Audio/Plug-Ins/VST3` |
| Windows | `%LOCALAPPDATA%\Programs\Common\VST3`, `C:\Program Files\Common Files\VST3` |

Unterordner gehören dazu. Unter Windows sind Plug-ins Bundle-Ordner oder einzelne `.vst3`-Dateien, 32-Bit-Plug-ins lassen sich nicht laden. Umlaute im Pfad brauchen dort Windows 10 ab Version 1903.

## Dialoge beim Laden

Plug-ins mit Kopierschutz fragen beim Laden oft nach Anmeldung oder Lizenz und halten so lange den Hauptthread an. Deshalb meldet ein eigener Thread `loading`, bis das Fenster offen ist:

- **`live`**, **`edit`** und **`check`** warten beim Laden beliebig lange. Der Nutzer kann jederzeit abbrechen, dann endet der Prozess sofort.
- **`scan`** gibt jedem Bundle nur eine feste Zeit und meldet es danach als `hung`. Mit `check` lässt es sich danach einzeln prüfen, auch mit Dialog.
- **`render`** hat kein Fenster. Ein Dialog gilt dort nach der Wartezeit als Hänger.

## Grenzen

- Audiodateien: Float32-WAV, mono oder stereo. Das Ergebnis ist immer stereo.
- Der Nachklang über das Ende der Datei hinaus wird abgeschnitten.
- Der Effekt sieht ein festes Tempo im 4/4-Takt.
- Ändert ein Effekt beim Rendern einer Datei seine Latenz, bricht der Auftrag mit einer Meldung ab. Im Live-Betrieb richtet der Player den Puffer für die neue Latenz ein.

## Testen

```sh
npm run test:vst3-host                      # alles, ohne Fenster und Ton
npm run test:vst3-mastering                 # Mastern der App mit dem echten Host
npm run test:vst3-mixer                     # Effekt je Spur im Stem-Mixer mit dem echten Host
npm run demo:vst3-host                      # Fenster und Ton mit einem Beispiel des SDK
npm run demo:vst3-host -- /Pfad/Effekt.vst3 # mit einem eigenen Effekt
npm run test:vst3-host:windows              # Windows: alles, ohne Fenster und Ton
```

Auf dem Mac braucht alles Xcode, CMake, Ninja und Rust, unter Windows Visual Studio 2022 mit CMake und Rust. `test:vst3-mastering` läuft auf beiden. Der Windows-Build im CI führt beide Windows-Tests aus. Das VST 3 SDK lädt der Build in der Version aus `models/vst3-sdk.json`. Alles Gebaute liegt in `.cache/desktop/vst3-host`. Jeder Testlauf auf dem Mac hinterlässt durch die absichtlichen Abstürze zwei Berichte `vst3-host-*.ips` in `~/Library/Logs/DiagnosticReports`.
