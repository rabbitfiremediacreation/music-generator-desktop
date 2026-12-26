# Trainings

**Labs-Funktion:** Der Bereich **Training** ist standardmäßig aus. Schalte ihn auf dem Mac unter **Einstellungen → Labs → LoRA-Training mit eigenen Aufnahmen** ein und speichere. Beim Ausschalten verschwindet nur der Bereich. Laufende Trainings, Datensätze und fertige LoRAs bleiben.

Im Bereich **Training** startest du aus einem fertigen [Datensatz](datensaetze.md) das Training einer LoRA. Gerechnet wird nur auf deinem Gerät. Auf Macs mit Apple Silicon bringt die App den [Trainer für ACE-Step](ace-step-mlx.md) mit. Auf anderen Systemen gibt es noch keinen, und die App sagt das an dieser Stelle.

## So geht es

1. **Modell und Länge wählen.** Kurz, normal und lang trainieren jeden Ausschnitt etwa 25-, 50- oder 100-mal. Rang, Alpha, Schritte, Lernrate, Batch, Seed und Checkpoint-Abstand zeigt nur der Expertenmodus.
2. **Gewichte laden.** Fehlen sie, zeigt die App Größe und Knopf. Sie nutzt denselben Download wie für Modelle und lädt nur, was im Modellordner fehlt. Wer ACE-Step schon nutzt, braucht meist nur `acestep-v15-sft-BF16.gguf` (4,8 GB), für XL-SFT `acestep-v15-xl-sft-BF16.gguf` (10 GB). Das gewählte Modell bleibt dasselbe.
3. **Starten.** Die App prüft Trainer, Datensatz, Herkunft, Arbeitsspeicher und freien Platz. Kurz vor dem echten Beginn prüft sie alles noch einmal.
4. **Warten.** Trainings stehen in derselben Warteschlange wie Songs, Spurtrennungen und Exporte. Es läuft immer nur eines davon.
5. **Anhalten und fortsetzen.** Beim Anhalten beendet der Trainer seinen Schritt und speichert. „Von vorn beginnen“ löscht die Zwischenstände, die umgerechneten Aufnahmen bleiben.
6. **Verlauf ansehen.** Mit mindestens einer Testaufnahme zeigt die App, ob das Training noch den Stil lernt, siehe [Testaufnahmen](#testaufnahmen).
7. **Anhören und übernehmen.** Ergebnis und Zwischenstände lassen sich [vergleichen und zu den LoRAs hinzufügen](uebernehmen.md).

Nach dem Beenden der App oder einem Absturz steht ein Training auf „angehalten“. Es läuft nie von allein weiter. Beim Beenden wartet die App bis zu 20 Sekunden auf den letzten Zwischenstand.

| Modell | Arbeitsspeicher | Rang / Alpha / Lernrate |
| --- | --- | --- |
| ACE-Step 1.5 SFT | mindestens 16 GB, Warnung unter 24 GB | 32 / 64 / 0,0001 |
| [ACE-Step 1.5 XL-SFT](ace-step-xl.md) | mindestens 32 GB, Warnung unter 48 GB (Schätzung) | 32 / 64 / 0,0001 |
| Stable Audio 3 Small Music | Warnung unter 24 GB bei Ausschnitten über 30 Sekunden | 16 / 16 / 0,0001 |

## Testaufnahmen

Aufnahmen mit der Verwendung „Hörtest“ trainiert das Modell nicht. Die App gibt sie dem Trainer als `held_out` mit, und er misst an jedem Zwischenstand den Verlust darauf. „Verlauf und Zwischenstände“ zeigt ihn als Abweichung vom Modell ohne Adapter:

- **Die Kurve fällt:** Das Modell lernt den Stil.
- **Die Kurve bleibt flach:** Mehr Training bringt kaum etwas.
- **Die Kurve steigt:** Es lernt nur noch deine Aufnahmen auswendig.
- **Punkt und „Empfohlen“:** Der Zwischenstand mit dem kleinsten Verlust, oder der letzte, wenn der Unterschied unter 0,3 Prozentpunkten liegt. Im Hörvergleich ist er zusammen mit dem Ergebnis vorausgewählt. War ein früherer Schritt besser als der letzte, steht am fertigen Training ein eigener Knopf zum Übernehmen.

Das Ergebnis bleibt der letzte Schritt. Der Messwert ist ein Hinweis und kein Urteil: Beim [Test mit Hardtekk](hardtekk.md) traf ein nach dieser Messung überangepasster Stand den Kick besser.

Ohne Testaufnahme ändert sich nichts. Das Startformular nennt dann den Grund, eine zurückzuhalten. Trainer, die nicht messen, zeigen keine Kurve.

## Einen Trainer anschließen

Woher Programm und Gewichte kommen, weiß nur `src-tauri/src/training/trainer.rs`. Je Trainer nennt die Tabelle dort drei Dinge:

- `program`: das Programm in den Ressourcen der App, für ACE-Step `engine/training/ace-step/trainer`. Dort kann jedes Programm liegen, das den [Vertrag](README.md) einhält.
- `family`: die Modellfamilie. Sie steht als `model` in der Anfrage, so trainiert ein Programm beide Modelle von ACE-Step.
- `weights`: Dateien des Modellkatalogs. Als `base` bekommt der Trainer den Modellordner der Einstellungen. Ob eine Datei echt ist, weiß die App vom Download oder von „Prüfen“. Beim Start rechnet sie keine Prüfsummen.

**Entwicklungs-Builds** nehmen stattdessen ein anderes Programm, etwa die Python-Runner, wenn beide Variablen gesetzt sind. Veröffentlichte Builds ignorieren sie:

| Variable | Inhalt |
| --- | --- |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP` | Programm für ACE-Step 1.5 SFT |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_BASE` | Ordner mit dessen Gewichten |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_XL` | Programm für ACE-Step 1.5 XL-SFT |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_XL_BASE` | Ordner mit dessen Gewichten |
| `MUSIC_GENERATOR_DEV_TRAINER_STABLE_AUDIO_3` | Programm für Stable Audio 3 Small Music |
| `MUSIC_GENERATOR_DEV_TRAINER_STABLE_AUDIO_3_BASE` | Ordner mit dessen Gewichten |

Beide Pfade müssen existieren. Das Programm muss sich direkt ausführen lassen. Auf dem Mac darf es nicht `trainer` heißen, denn diesen Namen lädt die App als Plug-in. Für die Runner aus `scripts/desktop/training-runtime` genügt ein kleines Startskript:

```sh
#!/bin/sh
exec /pfad/zur/venv/bin/python -I /pfad/zu/stable-audio-3/runner.py "$@"
```

## Umgang mit dem Trainer

Aufruf, Ereignisse, Fehlercodes und Arbeitsordner beschreibt die [Übersicht](README.md). Auf der Seite der App gilt:

- **Anhalten:** Sie schließt stdin (`MUSIC_TRAINING_LIFELINE=1`) und bricht den Trainer erst nach 120 Sekunden ab.
- **Fortsetzen:** Die `request.json` entsteht beim ersten Lauf und ändert sich danach nicht mehr, auch wenn du den Datensatz bearbeitest. Nur den Ort der Gewichte gleicht die App an, falls der Modellordner umgezogen ist.
- **Platz:** Verlangt werden alle noch fehlenden Zwischenstände, die Dateien zum Fortsetzen, die Ausschnitte und 1 GB Reserve.
- **Fehler:** Jeder Code hat einen eigenen Text. Unbekannte Codes und ein Ende ohne Ereignis gelten als `training_failed`. Bei `item` nennt die App Aufnahme und Stelle.
- **Pfade:** Ergebnis und Zwischenstände außerhalb des Auftragsordners lehnt sie ab.

## Speicherung

| Ort | Inhalt |
| --- | --- |
| `training_jobs` | Datensatz, Modell, Optionen, Stand, Fehler, Dauer, Arbeitsspeicher |
| `training_checkpoints` | Schritt und Ordner jedes Zwischenstands |
| `training_losses` | gemittelter Verlauf des Verlusts, höchstens 200 Punkte |
| `training_held_out` | Verlust der Testaufnahmen je Zwischenstand, Schritt 0 ist das Modell ohne Adapter |
| `training/jobs/<ID>/request.json` | der Auftrag an den Trainer |
| `training/jobs/<ID>/audio/` und `work/` | Ausschnitte, Cache und Zwischenstände |
| `training/jobs/<ID>/output/` | die fertige LoRA |
| `training/jobs/<ID>/samples/` | die Stücke des Hörvergleichs |
| `logs/training.log` | Ausgabe der Trainer auf stderr |

- Nach einem fertigen Training löscht die App die Ausschnitte und in `work/` alles außer den Zwischenständen. LoRA und Zwischenstände bleiben im Auftragsordner.
- Mit einem Training oder seinem Datensatz verschwindet der ganze Ordner. Solange es läuft, lässt sich beides nicht löschen.
- `training::jobs::adapter(db, job, step)` liefert den Ordner eines Zwischenstands und ohne `step` den der fertigen LoRA. Darauf bauen [Übernahme und Hörvergleich](uebernehmen.md) auf.
- Trainings erscheinen weder im Handyzugriff noch über MCP.

## Tests mit echtem Trainer

### ACE-Step, die ganze Kette

Der Test benutzt den Worker der App. Er trainiert 200 Schritte am Stück, dann noch einmal mit Anhalten und Fortsetzen, vergleicht die Gewichte Bit für Bit und die Werte der Testaufnahme, übernimmt die LoRA und erzeugt den Hörvergleich. Zuletzt entsteht das Stück ohne LoRA noch einmal und muss gleich klingen. Er fragt nur nach dem Vertrag und läuft deshalb mit jedem Trainer für ACE-Step.

```
node scripts/desktop/prepare-training.mjs
cargo build --manifest-path src-tauri/Cargo.toml --bin music-engine-supervisor
MUSIC_TRAINING_QA_RESOURCES=<Ordner mit engine/> MUSIC_TRAINING_QA_MODELS=<Modellordner> \
  MUSIC_ENGINE_QA_SUPERVISOR=$PWD/src-tauri/target/debug/music-engine-supervisor \
  cargo test --manifest-path src-tauri/Cargo.toml --lib ace_step_trains -- --ignored --nocapture
```

In `engine/` müssen `training/` und die ACE-Step-Engine liegen. Im Modellordner braucht es die drei Gewichte des Trainers, `acestep-v15-sft-Q8_0.gguf` und `acestep-5Hz-lm-0.6B-Q8_0.gguf`. Fehlende Dateien lädt der Test aus dem Katalog. App-Daten fasst er nicht an.

Für XL-SFT heißt der Test `ace_step_xl_trains`. Er braucht `acestep-v15-xl-sft-BF16.gguf` und `acestep-v15-xl-sft-Q8_0.gguf`, zusammen 15,3 GB.

### Stable Audio

Er erzeugt kurze Töne, trainiert 30 Schritte, hält dazwischen an und setzt fort. Beide Variablen für Stable Audio müssen gesetzt sein:

```
cargo test --manifest-path src-tauri/Cargo.toml --lib stable_audio_trains -- --ignored --nocapture
```
