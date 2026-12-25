# Trainings

Im Bereich **Training** startest du aus einem fertigen [Datensatz](datensaetze.md) das Training einer LoRA. Gerechnet wird nur auf deinem Gerät. Auf Macs mit Apple Silicon bringt die App den [Trainer für ACE-Step](ace-step-nativ.md) mit. Auf anderen Systemen gibt es noch keinen, und die App sagt das an dieser Stelle.

## So geht es

1. **Modell und Länge wählen.** Kurz, normal und lang trainieren jeden Ausschnitt etwa 25-, 50- oder 100-mal. Rang, Alpha, Schritte, Lernrate, Batch, Seed und Checkpoint-Abstand zeigt nur der Expertenmodus.
2. **Gewichte laden.** Fehlen sie, zeigt die App Größe und Knopf. Sie nutzt denselben Download wie für Modelle und lädt nur, was im Modellordner fehlt. Wer ACE-Step schon nutzt, braucht meist nur `acestep-v15-sft-BF16.gguf` (4,8 GB). Das gewählte Modell bleibt dasselbe.
3. **Starten.** Die App prüft Trainer, Datensatz, Herkunft, Arbeitsspeicher und freien Platz. Kurz vor dem echten Beginn prüft sie alles noch einmal.
4. **Warten.** Trainings stehen in derselben Warteschlange wie Songs, Spurtrennungen und Exporte. Es läuft immer nur eines davon.
5. **Anhalten und fortsetzen.** Beim Anhalten beendet der Trainer seinen Schritt und speichert. „Von vorn beginnen“ löscht die Zwischenstände, die umgerechneten Aufnahmen bleiben.
6. **Anhören und übernehmen.** Ergebnis und Zwischenstände lassen sich [vergleichen und zu den LoRAs hinzufügen](uebernehmen.md).

Nach dem Beenden der App oder einem Absturz steht ein Training auf „angehalten“. Es läuft nie von allein weiter. Beim Beenden wartet die App bis zu 20 Sekunden auf den letzten Zwischenstand.

| Modell | Arbeitsspeicher | Rang / Alpha / Lernrate |
| --- | --- | --- |
| ACE-Step 1.5 SFT | mindestens 16 GB, Warnung unter 24 GB | 32 / 64 / 0,0001 |
| Stable Audio 3 Small Music | Warnung unter 24 GB bei Ausschnitten über 30 Sekunden | 16 / 16 / 0,0001 |

## Einen Trainer anschließen

Woher Programm und Gewichte kommen, weiß nur `src-tauri/src/training/trainer.rs`. Je Trainer nennt die Tabelle dort zwei Dinge:

- `program`: das Programm in den Ressourcen der App, für ACE-Step `engine/training/ace-step/trainer`. Dort kann jedes Programm liegen, das den [Vertrag](README.md) einhält.
- `weights`: Dateien des Modellkatalogs. Als `base` bekommt der Trainer den Modellordner der Einstellungen. Ob eine Datei echt ist, weiß die App vom Download oder von „Prüfen“. Beim Start rechnet sie keine Prüfsummen.

**Entwicklungs-Builds** nehmen stattdessen ein anderes Programm, etwa die Python-Runner, wenn beide Variablen gesetzt sind. Veröffentlichte Builds ignorieren sie:

| Variable | Inhalt |
| --- | --- |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP` | Programm für ACE-Step 1.5 SFT |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_BASE` | Ordner mit dessen Gewichten |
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

Der Test benutzt den Worker der App. Er trainiert 30 Schritte am Stück, dann noch einmal mit Anhalten und Fortsetzen, vergleicht die Gewichte Bit für Bit, übernimmt die LoRA und erzeugt den Hörvergleich. Zuletzt entsteht das Stück ohne LoRA noch einmal und muss gleich klingen. Er fragt nur nach dem Vertrag und läuft deshalb mit jedem Trainer für ACE-Step.

```
node scripts/desktop/prepare-training.mjs
cargo build --manifest-path src-tauri/Cargo.toml --bin music-engine-supervisor
MUSIC_TRAINING_QA_RESOURCES=<Ordner mit engine/> MUSIC_TRAINING_QA_MODELS=<Modellordner> \
  MUSIC_ENGINE_QA_SUPERVISOR=$PWD/src-tauri/target/debug/music-engine-supervisor \
  cargo test --manifest-path src-tauri/Cargo.toml --lib ace_step_trains -- --ignored --nocapture
```

In `engine/` müssen `training/` und die ACE-Step-Engine liegen. Im Modellordner braucht es die drei Gewichte des Trainers, `acestep-v15-sft-Q8_0.gguf` und `acestep-5Hz-lm-0.6B-Q8_0.gguf`. Fehlende Dateien lädt der Test aus dem Katalog. App-Daten fasst er nicht an.

### Stable Audio

Er erzeugt kurze Töne, trainiert 30 Schritte, hält dazwischen an und setzt fort. Beide Variablen für Stable Audio müssen gesetzt sein:

```
cargo test --manifest-path src-tauri/Cargo.toml --lib stable_audio_trains -- --ignored --nocapture
```
