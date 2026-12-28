# React-Frontend

Die Hauptoberfläche und das separate Splash-Webview werden mit React 19 und TypeScript gerendert. Vite baut weiterhin zwei HTML-Einstiege. `launch.ts` prüft zunächst `startup_allowed`; Import- und Initialisierungsfehler werden über `startup_error` an das Splash gemeldet. Dessen statische Startdarstellung überbrückt das Laden des React-Moduls.

## Navigation und Zustand

TanStack Router verwendet typisierte, programmatisch definierte Routen mit Hash-History: `/setup` und `/studio`. Die Root-Route lädt Bootstrap genau einmal pro Fenster. Ein erforderliches Setup sperrt direkte Studio-Navigation. Die fertige Setup-Prüfung bleibt sichtbar, bis „Studio öffnen“ gewählt wird.

Das Desktop-Layout hält den Studiozustand bei einem Besuch des Assistenten gemountet. Formularentwurf, historische Modellwahl, Bibliotheksfilter und Player bleiben erhalten. Erst ein erfolgreich abgeschlossener Assistent übernimmt die bestätigte Modellkonfiguration. `startup_complete` folgt auf das initialisierte Setup beziehungsweise die initiale Bibliothek, Formpräferenzen und Modellauswahl.

Unter macOS öffnen `⌘,` und **Music Generator → Einstellungen…** denselben Settings-Dialog wie das Zahnrad. Der native Menüeintrag folgt der Sprache der Oberfläche und ist während des Setups oder anderer blockierender Aktionen deaktiviert. Wiederholtes Öffnen behält den aktuellen Einstellungsentwurf.

**Einstellungen → Modelle und Hardware** zeigt zuerst die installierten lokalen Modelle mit Typ, Quantisierung, Größe und Prüfstatus. Vollständig geprüfte, erlaubte Profile lassen sich direkt aus der Liste aktivieren. „Modell hinzufügen“ öffnet den Downloader als zusätzlichen modalen Dialog; Escape oder Schließen kehrt zur installierten Liste zurück und erhält den Settings-Entwurf. Vollständige Modelle mit „Prüfung nötig“ haben den Knopf „Prüfen“. Er ruft `verify_installed_model` auf und ändert die Auswahl nicht. Bringt die Prüfung mindestens eine zusätzliche Option, zeigt das Studio unter der Modellauswahl einen Hinweis mit einem Weg zu dieser Liste. Während der Prüfung ist „Modell hinzufügen“ gesperrt. „Modelle wählen“ im Studio öffnet dieselbe Settings-Seite. Modellaktionen werden sofort angewendet. „Expert Mode übernehmen“ speichert nur diese Einstellung, ohne den Dialog zu schließen. Laufende Downloads bleiben nach Schließen des Zusatzdialogs auf der Settings-Seite sichtbar und abbrechbar; währenddessen bleiben Generierungszugänge gesperrt.

Der zusätzliche Downloader-Dialog zeigt links durchsuchbare Klangmodellfamilien mit Filtern für alle, geprüfte installierte und hardwareempfohlene Modelle. Rechts stehen Varianten/Quantisierung, Sprachmodell, Dateigröße, Ressourcenbedarf und die benötigten Dateien. Ein Klick in die Liste ändert nur den Entwurf; erst die Download-/Übernehmen-Aktion aktiviert ihn. Auf schmalen Flächen stehen Liste und Details untereinander. Recheneinheit und Expert Mode bleiben unterhalb der installierten Liste in den Settings erreichbar.

Backend-Daten liegen in TanStack Query. Lokale Formulare, Dialogentwürfe und Darstellungsoptionen liegen in React. Die SQLite-Datenbank bleibt die dauerhafte Quelle; es gibt keine zusätzliche persistierte Query-Datenbank. Sämtliche lokalen IPC-Queries und Mutations verwenden `networkMode: "always"`. Schreibende Aktionen werden nicht automatisch wiederholt.

## Easy und Advanced

Der Schalter **Easy | Advanced** sitzt in der Titelzeile neben der Backend-Anzeige. Die Wahl liegt lokal unter `desktop_ui_mode`; bestehende Installationen ohne Wahl starten in Advanced. Bei einer neuen Installation entscheidet der Assistent: „Los geht’s“ auf der ersten Seite speichert nur die Ordner (`setup_library`) und öffnet Easy. „Erweiterte Einrichtung“ führt durch Modellwahl, Download und Hardwaretest und endet in Advanced. In der Browser-Vorschau öffnet `/?setup` den Assistenten einer neuen Installation. Der später erneut geöffnete Assistent zeigt alle drei Schritte und ändert die Ansicht nicht. Der Code für Easy liegt in `frontend/easy/`.

Easy zeigt Modell, Prompt, Stil, Länge, Gesang mit optionalem Songtext und die Songliste. Die Tab-Leiste ist ausgeblendet. Alle übrigen Werte folgen der Empfehlung für Modell und Computer, pro Klick entsteht ein Song. Beide Ansichten bleiben beim Umschalten gemountet, Entwürfe gehen also nicht verloren.

- **Modellwahl:** `easyModels` filtert die Hardware-Empfehlungen aus `bootstrap`. Diese enthalten auch Modelle, deren Engine noch fehlt. Gibt es für ein Modell eine Open Native Engine (ONE), erscheint die Engine des Herstellers nur, wenn sie schon eingerichtet ist. Vorausgewählt ist das größte empfohlene ACE-Step-Modell. Die eigene Wahl liegt unter `easy_model` und reist als `model_selection` mit jedem Auftrag; die Auswahl in Advanced bleibt davon unberührt.
- **Einrichtung:** Ein Knopf installiert erst die fehlende Engine, dann bei Bedarf die CUDA-Laufzeit, und lädt, prüft und aktiviert danach das Modell. `use_models` macht es damit auch in Advanced zum aktiven Modell. Flash verlangt vorher die Lizenzzustimmung.
- **CUDA (Windows, NVIDIA):** `useMissingCuda` meldet die fehlende Laufzeit, wenn `cuda_status` für ein ACE-Step-Modell `runtime_missing` liefert. Nur die ACE-Step-Engine enthält unter Windows ein CUDA-Backend. Ob CUDA für einen Computer überhaupt infrage kommt, entscheidet allein `supportsCuda` (`frontend/react/setup/cuda-status.ts`). Der Download steht mit Größe am Knopf und kommt zwischen Engine und Modell. Er hält das Modell nie auf: Nach einem Fehler oder „Überspringen“ geht es mit dem Modell weiter. Reicht der Platz nicht zusätzlich für CUDA oder liegt noch kein Prüfergebnis vor, bleibt CUDA weg. Ist das Modell schon bereit, bietet `EasyCudaOffer` die Laufzeit in Easy nachträglich an. Das dauerhafte Ausblenden liegt lokal unter `easy_cuda_offer`.
- **Lizenzen:** Vor dem Download stehen die vollständigen Bedingungen da, danach bleiben die Lizenznamen sichtbar und die Bedingungen aufklappbar. Jeder Song zeigt Modelllizenz und Hinweise zur Ausgabe; vor jedem Export öffnet sich der Lizenzdialog.
- **Songtext:** Ohne eigenen Text schreibt das Modell ihn in der Sprache der Oberfläche.

## Queries und Ereignisse

`react/data.ts` definiert gemeinsame Query Keys und Optionen. Songs werden einschließlich Suche, Favoriten und Ordner gefiltert abgelegt; Details, Ordner, Queue, Settings, Katalog, Richtlinie, Formpräferenzen und Health haben getrennte Schlüssel. Mutations invalidieren die betroffenen Domänen. Partielle Schreibantworten ersetzen keine vollständig angereicherten Lesedaten.

Die Event-Bridge registriert Tauri-Listener vor dem ersten Bibliotheksabruf:

| Ereignis | Wirkung |
| --- | --- |
| `library-changed` | Nach 100 ms gebündelt Songs, Details, Ordner und Queue aktualisieren; Ereignisse während Abrufen nachholen |
| `master-curves-changed` | Eigene Zielkurven neu laden, nachdem ein Agent sie über MCP geändert hat |
| `generation-progress` | Fortschritt je Job mit monotoner Sequenz; Queue-Snapshot ergänzt Wiederherstellung |
| `settings-changed`, `models-changed` | Settings, Katalog, Richtlinie und Health gezielt invalidieren |
| `setup-progress`, `setup-stage` | Assistentenfortschritt im Query Cache |
| `model-download-progress`, `import-progress` | Download- und Importfortschritt im Query Cache |

Download-Events tragen je Kanal einen gemeinsamen Stand aller laufenden Dateien. `ProgressEvents` im Backend addiert sie, `files` nennt ihre Anzahl.

Wie viel Platz ein Modell für Beschreibung, Stil und Songtext lässt, zählt allein das Backend: `song_text_budget` (`src-tauri/src/text_budget.rs`) nutzt dieselbe Rechnung wie die Annahme eines Songs. Token-Grenzen einzelner Modelle stehen dort als Tabelle. Bei Mimetic A0 und DiffRhythm 2 zählt `text_budget/tokens.rs` die Token mit der `tokenizer.json` des installierten Modells, genau den Text, den der Python-Runner prüft. Zu lange Texte lehnt die App damit schon beim Einreihen ab. Fehlt die Datei oder ist sie nicht lesbar, nennt die Anzeige nur die Grenze und die App lehnt nichts ab. Die Vergleichszahlen in `src-tauri/tests/fixtures/token-counts.json` erzeugt `scripts/desktop/token-counts.py` mit der Prüfung der Runner. Der Test dazu braucht die Tokenizerdateien: `MUSIC_TOKENIZER_QA=<Modellordner> cargo test --manifest-path src-tauri/Cargo.toml counts_match_the_python_runners -- --ignored`.

Bei Listenerfehlern oder fehlgeschlagenen Bibliotheksabrufen werden temporär alle 1,5 Sekunden Snapshots nachgeladen; die Verbindung wird nach 3 Sekunden erneut aufgebaut. Wiederverbindung löst einen frischen Snapshot aus. Im fehlerfreien Leerlauf gibt es kein Bibliothekspolling. Health wird im Studio alle 15 Sekunden geprüft. Eine autoritative neue Policy verwirft ältere Healthantworten; neuere bestätigte Ausführung oder ein gestoppter Prozess behalten Vorrang.

Alle Listener, verspätet abgeschlossenen Registrierungen und Timer werden beim Unmount bereinigt. WaveSurfer, ResizeObserver, Recorder und Mikrofonstreams haben ebenfalls explizite Lebenszyklen. Die Generierungszugänge teilen ein einziges Admission-Gate für frische Richtlinien, CPU-Bestätigung, Settings-Sperren und Duplikatschutz.

## Übersetzungen und Styles

Die zwölf vorhandenen Kataloge werden zentral registriert. `useI18n()` stellt Sprache, Setter und Übersetzung bereit; native Dialogadapter verwenden dieselbe Sprachauswahl. Gespeicherte Sprache hat Vorrang vor Systemsprache und Englisch. Der Textfallback bleibt gewählte Sprache → Englisch → Deutsch → Schlüssel. Neue Meldungen müssen in allen zwölf Sprachen vorliegen.

Tailwind 4 verarbeitet `react/styles.css` über das Vite-Plugin; Dateien in `static/` werden unverändert kopiert. Gemeinsame Komponentenklassen liegen in Tailwind-Layern. Spezialstyles für Slider, Waveform, reduzierte Animationen und native Fensterleisten bleiben CSS. Die Layoutoptionen `auto`, `stack`, `side` sowie der Zweispalten-Breakpoint bei 1000 px bleiben erhalten.

## The Observer

Bei einer neuen Installation wählt `desktop-theme.ts` das jüngste verfügbare Release-Theme. Mit der Gestaltung von The Observer startet die App bei Regen, mittlerer Durchsicht und lebendiger Figur. Bestehende Installationen behalten ihre Auswahl. „Still“, reduzierte Bewegung und fehlendes WebGL 2 führen zum Standbild.

Die optionalen Dateien liegen zusammen in `assets/observer/`. Der lokale Build erwartet `observer.glb`, `rain.webp`, `morning.webp`, `banks.webp`, `rain-still.webp` und `morning-still.webp`. Ohne den Ordner baut und startet die App weiterhin. Der Auswahl fehlt dann The Observer. Bei einem Neustart nach einem Build mit den Dateien gilt wieder die gespeicherte Auswahl. Die [Lizenz der Gestaltung](../licenses/Observer.txt) liegt in den App-Paketen unter `licenses/Observer.txt`. Vor einer Veröffentlichung unter anderem Namen den Ordner entfernen und neu bauen.

App und Website verwenden die TypeScript-Module unter `frontend/observer/` gemeinsam. `behavior.ts` berechnet die Pose aus Ereignis, Zeit und Startwert. `stage.ts` verwaltet den Zeichenzyklus. Erst bei sichtbarer, aktiver Szene lädt es den Three.js-Renderer. Der mitgelieferte JavaScript-Decoder aus meshoptimizer 1.0.1 entpackt das Modell ohne zusätzliche WebAssembly-Berechtigung. `daylight.ts` gibt Halle und Seitengrund denselben Helligkeitsverlauf.

Der React-Adapter in `frontend/react/observer/` liest Texteingaben, Player und bereits vorliegende Daten aus dem Query-Cache. Er startet keine eigenen Backend-Abfragen. Erst nach erfolgreichem Verschieben in den Papierkorb oder Zurückholen reagiert der Brief. Bei laufenden Jobs sinkt das Limit auf acht Bilder pro Sekunde. Nur während des Stimmungswechsels liegen beide Hallen als Texturen im Grafikspeicher. Die Figur wird auch während eines Jobs mit vierfacher Kantenglättung und einem Bildpunkt pro CSS-Pixel gezeichnet. Über 2.073.600 Pixeln (Full HD) wird die Zeichenfläche proportional verkleinert. Die Pixeldichte des Displays vervielfacht die Auflösung nicht. Regen, Wasser und Figur bewegen sich langsamer. Verdeckte oder minimierte Fenster pausieren, sobald die WebView den Sichtbarkeitswechsel meldet. Für native Tests immer einen eigenen leeren Ordner über `MUSIC_GENERATOR_DEV_DATA_DIR` angeben.

## Entwickeln und prüfen

Nach `npm ci` prüfen `npm run check`, `npm run lint`, `npm test` und `npm run build` das Frontend. `npm run dev` baut zuerst die eingebettete Handy-Oberfläche und startet dann Vite unter `http://127.0.0.1:1420` sowie die native App. React Fast Refresh übernimmt Komponentenänderungen direkt im App-Fenster; CSS-Änderungen werden ebenfalls ohne Neustart geladen. `npm run dev:frontend` startet nur Vite. Änderungen an der Handy-Oberfläche benötigen erneut `npm run build:mobile`, da das Rust-Backend diese Dateien einbettet. Die vorhandenen Desktop- und Rust-Prüfungen bleiben erforderlich.

Wenn Vite statt Fast Refresh einen vollständigen Seitenreload auslöst, verbindet sich das neue Dokument mit dem bereits gestarteten Backend. Es lädt die aktuellen Bootstrap-Daten ohne erneute Dateninitialisierung oder Warten auf laufende Generierungen. Der abgeschlossene native Start bleibt `ready`; wiederholte Aufrufe von `startup_show_main` und `startup_complete` desselben Versuchs sind dann wirkungslos. Veraltete und fehlgeschlagene Versuche bleiben gesperrt. Das verhindert den stillen UI-Abbruch durch `startup_attempt_expired` nach einem Reload; der Windows-Darstellungsfehler aus Issue #53 ist damit nicht als behoben nachgewiesen.

Neue Verhaltenstests laufen mit React Testing Library und Happy DOM an gerenderter Oberfläche und öffentlicher Tauri-Grenze. Router, Provider und QueryClient bleiben echt; IPC, Fenster- und Medienressourcen werden an der Systemgrenze simuliert. Reine Fachtests bleiben getrennt. Die Tests decken insbesondere Navigation, Cache-Aktualisierung, Ereignisrennen, StrictMode-Bereinigung, Speicherschutz und Sprachwechsel ab. Sie ersetzen keine native Plattform-, Mikrofon- oder Screenreader-Abnahme.
