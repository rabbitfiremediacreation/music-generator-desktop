# VST-3-Host

Lädt VST-3-Effekte für den Music Generator, rechnet Audiodateien durch sie hindurch und zeigt ihre Fenster ([#376](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/376)). Fremder Code läuft nie im Prozess der App. Bisher nur macOS auf Apple Silicon und noch nicht in der App eingebaut.

## Aufbau

```
App (Sandbox)                 XPC-Dienst                    vst3-host
client/ (Rust)   ── XPC ──▶   src/service/ (C)   ─ startet ▶ src/ (C++)
      ▲                       ohne Sandbox,                 ohne Sandbox,
      │                       lädt nie Plug-ins             lädt die Plug-ins
      └────────── JSON-Zeilen über stdin und stdout ────────────┘
```

| Ordner | Aufgabe |
| --- | --- |
| `src/hosting/` | Suchen, Laden, Rechnen, Zustand, Vorhören. Kennt weder XPC noch die App |
| `src/mac/` | Fenster, Tonausgabe, Ereignisschleife und Kindprozess für macOS |
| `src/service/` | XPC-Dienst. Startet je Verbindung einen Prozess `vst3-host` und beendet ihn, wenn die Verbindung endet |
| `client/` | Rust-Schnittstelle für die App: `scan`, `render`, `edit` |
| `tests/` | Tests und Test-Plug-ins, auch abstürzende und hängende |

**Warum zwei Prozesse?** Ein Kindprozess der App würde ihre Sandbox erben, ein XPC-Dienst nicht. Weil der Dienst selbst nichts Fremdes lädt, reißt ein Absturz nur den einen Auftrag mit. Windows und Linux brauchen den Dienst nicht: Dort startet die App `vst3-host` direkt, mit denselben Nachrichten.

**Dateien:** Die App öffnet sie selbst und übergibt die Deskriptoren. `vst3-host` liest `/dev/fd/3` und schreibt `/dev/fd/4`. So greift nie ein fremder Prozess auf den Container der App zu, und macOS fragt nicht nach.

**Rechte:** Nur `vst3-host` trägt `com.apple.security.cs.disable-library-validation`.

## Nachrichten

Die erste Zeile auf stdin ist der Auftrag, `"close"` schließt später das Fenster. Endet stdin, beendet sich der Prozess sofort, auch wenn ein Plug-in hängt.

| Auftrag | Felder |
| --- | --- |
| `scan` | `folders`, `seconds_per_bundle` |
| `render` | `plugin` (`bundle`, `class_id`), `state`, `input`, `output` |
| `edit` | `plugin`, `state`, `input`, `title`, `hidden` |

| Antwort | Bedeutung |
| --- | --- |
| `effect` | Ein nutzbarer Effekt mit Name, Hersteller, Version und Klassen-ID |
| `failed` | Ein Bundle, das abstürzt (`crashed`), hängt (`hung`) oder nicht nutzbar ist (`unusable`) |
| `progress` | Fortschritt von 0 bis 1 |
| `state` | Einstellungen als `.vstpreset` in Base64, kurz nach jeder Änderung und am Ende |
| `silent` | Das Fenster ist offen, aber der Ausschnitt lässt sich nicht abspielen |
| `alive` | Lebenszeichen |
| `finished`, `error` | Ende des Auftrags |

## Grenzen

- Audiodateien: Float32-WAV, mono oder stereo. Das Ergebnis ist immer stereo.
- Der Nachklang über das Ende der Datei hinaus wird abgeschnitten.
- Der Effekt sieht ein festes Tempo von 120 BPM im 4/4-Takt.
- Ändert ein Effekt beim Rechnen seine Latenz, bricht der Auftrag mit einer Meldung ab.

## Testen

```sh
npm run test:vst3-host                      # alles, ohne Fenster und Ton
npm run demo:vst3-host                      # Fenster und Ton mit einem Beispiel des SDK
npm run demo:vst3-host -- /Pfad/Effekt.vst3 # mit einem eigenen Effekt
```

Beides braucht Xcode, CMake, Ninja und Rust. Das VST 3 SDK lädt der Build in der Version aus `models/vst3-sdk.json`. Alles Gebaute liegt in `.cache/desktop/vst3-host`. Jeder Testlauf hinterlässt durch die absichtlichen Abstürze zwei Berichte `vst3-host-*.ips` in `~/Library/Logs/DiagnosticReports`.
