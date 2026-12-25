# Trainings

Im Bereich **Training** startest du aus einem fertigen [Datensatz](datensaetze.md) das Training einer LoRA. Gerechnet wird nur auf deinem Gerät. Die App bringt noch keinen Trainer mit und lädt auch keinen herunter. Ohne Trainer sagt sie das an dieser Stelle.

## So geht es

1. **Modell und Länge wählen.** Kurz, normal und lang trainieren jeden Ausschnitt etwa 25-, 50- oder 100-mal. Rang, Alpha, Schritte, Lernrate, Batch, Seed und Checkpoint-Abstand zeigt nur der Expertenmodus.
2. **Starten.** Die App prüft Trainer, Datensatz, Herkunft, Arbeitsspeicher und freien Platz. Kurz vor dem echten Beginn prüft sie alles noch einmal.
3. **Warten.** Trainings stehen in derselben Warteschlange wie Songs, Spurtrennungen und Exporte. Es läuft immer nur eines davon.
4. **Anhalten und fortsetzen.** Beim Anhalten beendet der Trainer seinen Schritt und speichert. „Von vorn beginnen“ löscht die Zwischenstände, die umgerechneten Aufnahmen bleiben.
5. **Anhören und übernehmen.** Ergebnis und Zwischenstände lassen sich [vergleichen und zu den LoRAs hinzufügen](uebernehmen.md).

Nach dem Beenden der App oder einem Absturz steht ein Training auf „angehalten“. Es läuft nie von allein weiter. Beim Beenden wartet die App bis zu 20 Sekunden auf den letzten Zwischenstand.

| Modell | Arbeitsspeicher | Rang / Alpha / Lernrate |
| --- | --- | --- |
| ACE-Step 1.5 SFT | mindestens 24 GB | 32 / 64 / 0,0001 |
| Stable Audio 3 Small Music | Warnung unter 24 GB bei Ausschnitten über 30 Sekunden | 16 / 16 / 0,0001 |

## Einen Trainer anschließen

Woher Programm und Gewichte kommen, weiß nur `locate` in `src-tauri/src/training/trainer.rs`. Ein Installer ersetzt später genau diese Funktion. Bis dahin lesen **Entwicklungs-Builds** diese Umgebungsvariablen, veröffentlichte Builds ignorieren sie:

| Variable | Inhalt |
| --- | --- |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP` | Programm für ACE-Step 1.5 SFT |
| `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_BASE` | Ordner mit dessen Gewichten |
| `MUSIC_GENERATOR_DEV_TRAINER_STABLE_AUDIO_3` | Programm für Stable Audio 3 Small Music |
| `MUSIC_GENERATOR_DEV_TRAINER_STABLE_AUDIO_3_BASE` | Ordner mit dessen Gewichten |

Beide Pfade müssen existieren. Das Programm muss sich direkt ausführen lassen. Für die Runner aus `scripts/desktop/training-runtime` genügt ein kleines Startskript:

```sh
#!/bin/sh
exec /pfad/zur/venv/bin/python -I /pfad/zu/stable-audio-3/runner.py "$@"
```

## Umgang mit dem Trainer

Aufruf, Ereignisse, Fehlercodes und Arbeitsordner beschreibt die [Übersicht](README.md). Auf der Seite der App gilt:

- **Anhalten:** Sie schließt stdin (`MUSIC_TRAINING_LIFELINE=1`) und bricht den Trainer erst nach 120 Sekunden ab.
- **Fortsetzen:** Die `request.json` entsteht beim ersten Lauf und ändert sich danach nicht mehr, auch wenn du den Datensatz bearbeitest. Liegen die Gewichte inzwischen woanders, meldet der Trainer `base_missing`.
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

## Test mit echtem Trainer

Er erzeugt kurze Töne, trainiert 30 Schritte, hält dazwischen an und setzt fort. Beide Variablen für Stable Audio müssen gesetzt sein:

```
cargo test --manifest-path src-tauri/Cargo.toml --lib stable_audio_trains -- --ignored --nocapture
```
