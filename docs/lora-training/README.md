# LoRA-Training

Aus eigenen Aufnahmen und Beschreibungen entsteht lokal eine LoRA, die die Engines der App laden. Je Modell gibt es einen Runner. Den für ACE-Step bringt die App auf Macs mit Apple Silicon fertig mit, ganz ohne Python. Alle Runner folgen demselben Protokoll, damit die App sie gleich steuern kann. [Datensätze](datensaetze.md) sowie Warteschlange und Oberfläche der [Trainings](auftraege.md) sind eigene Teile, ebenso [Übernahme und Hörvergleich](uebernehmen.md).

| Modell | Ordner | Trainer | Gerät | Gewichte | Besonderheit |
| --- | --- | --- | --- | --- | --- |
| [ACE-Step 1.5 SFT, eingebaut](ace-step-mlx.md) | `engines/ace-step-mlx` | eigenes Programm, Rust und MLX | `metal` | 5,9 GB aus dem Modellkatalog | Fortsetzen ist bitgenau |
| [ACE-Step 1.5 XL-SFT, eingebaut](ace-step-xl.md) | `engines/ace-step-mlx` | dasselbe Programm | `metal` | 11,1 GB aus dem Modellkatalog | Fortsetzen ist bitgenau |
| [ACE-Step 1.5 SFT, Referenz](ace-step.md) | `ace-step` | Side-Step, PyTorch, Python 3.11 | `mps`, `cuda` ungeprüft | 5,9 GiB | Fortsetzen ist bitgenau |
| [Stable Audio 3 Small Music](stable-audio-3.md) | `stable-audio-3` | offizieller MLX-Trainer, Python 3.12 | `metal` | 1,7 GB | instrumental, ohne Zustand des Optimierers |

Andere Modelle bewertet [weitere-modelle.md](weitere-modelle.md). Das Training für ACE Music v1 Flash ist zurückgestellt, bis es einen Audio-Tokenizer mit klarer Lizenz gibt.

## Aufbau

Der eingebaute Trainer ist ein eigenes Rust-Programm in `engines/ace-step-mlx/`. Ereignisse, Anfrage, Stopp, Checkpoints, Speichermessung und WAV-Leser liegen getrennt davon in `engines/training-kit/`. Der Rest dieses Abschnitts gilt für die Python-Runner.

Der Code liegt in `scripts/desktop/training-runtime/`. `common/` enthält alles Gemeinsame: Ereignisse, Anfrage, Stopp, Checkpoints, Prüfung der Basis und den Ablauf der Vorbereitung. Ein Trainerordner enthält nur das Modellspezifische.

**Installation:** Die App kopiert `common/` und den Ordner eines Trainers mit unveränderten Namen nebeneinander in denselben Ordner, genau wie im Repository.

Jeder Trainerordner beschreibt seine Downloads im selben Format. `trainer.json` nennt das Quellarchiv und darin den benötigten Ordner `package`, `base.json` alle Gewichte mit ihrem Pfad unterhalb von `base`. Beide enthalten Adresse, Größe und SHA-256. Wohin `package` gehört, unterscheidet sich:

- ACE-Step: `acestep` nach `site-packages`
- Stable Audio: `optimized/mlx` nach `stable-audio-3/upstream/optimized/mlx`

## Aufruf

```
python -I <Trainerordner>/runner.py probe
python -I <Trainerordner>/runner.py train anfrage.json
```

Ein Runner ohne Python nimmt dieselben beiden Befehle: `trainer probe` und `trainer train anfrage.json`.

`probe` prüft, ob die Laufzeit vollständig ist und eine Grafikeinheit findet. Gewichte braucht es dafür nicht. Kennt ein Trainer mehrere Modelle, meldet er die Revision des ersten.

```json
{
  "base": "<Ordner mit den Dateien aus base.json>",
  "model": "acestep-v15-xl-sft",
  "items": [
    {"audio": "<Datei>", "caption": "a calm piano piece", "lyrics": "[Verse]\n…", "language": "en", "bpm": 92, "key": "A minor"}
  ],
  "held_out": [
    {"audio": "<Datei>", "caption": "a slow piano waltz"}
  ],
  "trigger": "zqblip",
  "work": "<Arbeitsordner>",
  "output": "<Zielordner>",
  "options": {"rank": 32, "alpha": 64, "steps": 1500, "learning_rate": 0.0003, "batch_size": 1, "seed": 42, "checkpoint_every": 250}
}
```

- Pflicht sind je Aufnahme `audio` und `caption`. `trigger` ist optional, alle `options` sind Pflicht. Unbekannte Felder in `items` und `options` lehnt der Runner ab.
- `model` ist optional und nennt die Modellfamilie wie im Katalog der App. Nur der eingebaute Trainer für ACE-Step wertet es aus: Ohne Angabe trainiert er SFT, eine unbekannte Familie ergibt `invalid_request`. Die Python-Runner übergehen es. Die App schreibt es immer.
- `held_out` ist optional: Aufnahmen, die der Runner nicht trainiert, sondern nur misst. Sie haben dieselben Felder wie `items`. Wer nicht messen kann, übergeht die Liste, siehe [Zurückgehaltene Aufnahmen](#zurückgehaltene-aufnahmen).
- `bpm` (1 bis 999), `rank` (1 bis 256) und `alpha` (1 bis 1024) sind ganze Zahlen. Die Obergrenzen nehmen alle Runner und LoRA-Lader an. Die Python-Runner erlauben auch 512 und 4096.
- `audio` ist WAV. Nur dieses Format muss jeder Runner lesen, und nur dieses schreibt die App.
- Ohne `lyrics` gilt eine Aufnahme als instrumental. **Stable Audio ignoriert `lyrics` und `language`.**
- Aufnahmen dürfen 1 bis 600 Sekunden lang sein und bleiben unverändert.

## Ereignisse

Auf stdout steht eine JSON-Zeile je Ereignis, alles andere geht nach stderr.

| `type` | Felder |
| --- | --- |
| `probe` | `base` (Revision der Gewichte), `device`, `versions` (Paketname → Version) |
| `progress` | `phase`, `completed`, `total`, während des Trainings auch `loss` |
| `checkpoint` | `step`, `folder` |
| `held_out` | `step`, `loss`: mittlerer Verlust der zurückgehaltenen Aufnahmen |
| `result` | `weights`, `config`, `peak_memory_bytes`, `seconds` je Phase |
| `error` | `code`, bei einer einzelnen Aufnahme auch `item`, ihr Index ab 0. Die zurückgehaltenen zählen nach den trainierten weiter |

Die Phasen heißen `prepare`, `cache` und `train`. `prepare` und `cache` zählen Aufnahmen, `train` zählt Schritte. Jede Phase beginnt mit einem Ereignis für den erreichten Stand: `completed` ist 0, bei `cache` die Zahl der schon vorbereiteten Aufnahmen und bei `train` der Schritt, an dem ein Lauf fortsetzt. Dieses erste Ereignis hat kein `loss`.

`peak_memory_bytes` ist auf dem Mac die Spitze des ganzen Prozesses, wie sie auch die Aktivitätsanzeige zählt. `seconds` gilt für den aktuellen Aufruf.

## Zurückgehaltene Aufnahmen

Der Verlust der trainierten Aufnahmen fällt immer weiter, auch wenn das Modell sie nur noch auswendig lernt. Ob es den Stil lernt, zeigen Aufnahmen, die es nicht trainiert.

| Trainer | misst `held_out` |
| --- | --- |
| ACE-Step, eingebaut | ja, siehe [Messung](ace-step-mlx.md#zurückgehaltene-aufnahmen-messen) |
| Python-Runner für ACE-Step und Stable Audio 3 | nein, sie übergehen die Liste |

Ein Runner, der misst, hält sich an diese Regeln:

- **Zeitpunkt:** Er misst am Anfang jedes Laufs und nach jedem gespeicherten Schritt. Schritt 0 ist das Modell ohne LoRA. Nach einem Stopp misst er nicht mehr, das holt der fortgesetzte Lauf an seinem Anfang nach.
- **Vergleichbar:** Alles Zufällige ist fest. Ein fortgesetztes Training meldet dieselben Werte wie eines am Stück.
- **Ohne Einfluss:** Dieselbe Anfrage ergibt mit und ohne `held_out` dieselbe LoRA, Bit für Bit. Die Liste gehört deshalb nicht zum Fingerabdruck des Laufs.
- **Sparsam:** Bei einem üblichen Datensatz kostet das Messen höchstens etwa 5 % der Zeit.

`prepare` und `cache` zählen die zurückgehaltenen Aufnahmen mit.

## Ende und Fehler

| Exit-Code | Bedeutung | Letztes Ereignis |
| --- | --- | --- |
| 0 | fertig | `result` oder `probe` |
| 1 | Fehler | `error` |
| 143 | gestoppt | weder `result` noch `error` |

| Fehlercode | Ursache |
| --- | --- |
| `invalid_request` | Aufruf oder Anfrage ist unvollständig oder ungültig |
| `base_missing` | Gewichte fehlen |
| `base_mismatch` | Gewichte sind nicht die erwarteten |
| `audio_unreadable` | Aufnahme fehlt, ist nicht lesbar oder kürzer als eine Sekunde |
| `audio_too_long` | Aufnahme ist länger als 600 Sekunden |
| `checkpoint_mismatch` | Der gespeicherte Stand gehört zu anderen Eingaben |
| `accelerator_missing` | keine unterstützte Grafikeinheit |
| `out_of_memory` | Speicher reicht nicht |
| `training_diverged` | Verlust ist keine endliche Zahl mehr |
| `training_failed` | alles andere, Ursache steht im Protokoll |

**Gewichte prüfen:** Ein Runner mit eigenen Downloads vergleicht die Prüfsummen. Liegen die Gewichte im Modellordner der App, hat sie das schon beim Laden getan. Dann genügen Name und genaue Größe.

**Stoppen:** Die App sendet SIGTERM. Mit `MUSIC_TRAINING_LIFELINE=1` wirkt das Schließen von stdin genauso, das ist der Weg für Windows. Während `prepare` und `cache` endet der Runner sofort und behält fertig vorbereitete Aufnahmen. Während `train` beendet er den laufenden Schritt, speichert ihn als Checkpoint und meldet ihn. Vor dem ersten Schritt gibt es nichts zu speichern. Trifft der Stopp erst nach dem letzten Schritt ein, kann der Lauf noch mit `result` enden.

## Arbeitsordner

| Pfad in `work` | Inhalt |
| --- | --- |
| `cache/` | vorbereitete Aufnahmen |
| `checkpoints/step-<n>/` | `adapter_model.safetensors` und `adapter_config.json`, fertig zum Anhören |
| `checkpoints/fingerprint.json` | Basis, Aufnahmen und Optionen des Laufs |
| `checkpoints/checkpoint.pt` | nur ACE-Step mit Python: Optimierer und Lernratenplan des letzten Checkpoints |
| `state/step-<n>.safetensors` | nur ACE-Step eingebaut: Optimierer des letzten Checkpoints. Nach einem fertigen Training löscht ihn die App |

- **Zwischenstände:** Jeder Checkpoint ist eine vollständige LoRA im selben Format wie das Ergebnis. Sie sind zum Vergleichen nach Gehör gedacht, denn der letzte Schritt ist oft nicht der beste.
- **Ergebnis:** `output` verweist per Hardlink auf die Dateien des letzten Checkpoints und belegt keinen zusätzlichen Platz. Auf einem anderen Datenträger entsteht eine Kopie. `work` darf danach gelöscht werden.
- **Fortsetzen:** Derselbe Aufruf setzt am letzten Checkpoint fort. Haben sich Basis, Aufnahmen, ihre Reihenfolge, Texte oder Optionen geändert, meldet der Runner `checkpoint_mismatch` und lässt den alten Stand liegen.
- **Neu beginnen:** `work/checkpoints` löschen. Der Cache bleibt.
- **Aufräumen:** Ältere `step-<n>` darf die App einzeln löschen. Den höchsten braucht das Fortsetzen.
- **Cache:** Der Schlüssel entsteht aus Basis, Audioinhalt und allen verwendeten Texten. Eine korrigierte Beschreibung bereitet nur diese eine Aufnahme neu vor, ein anderes Triggerwort alle.

## Tests

`engines/training-kit` prüft die CI: `cargo test --manifest-path engines/training-kit/Cargo.toml`. Die Tests von `ace-step-mlx` brauchen eine Grafikeinheit und laufen wie bei der Flash-Engine von Hand, siehe [Bauen und prüfen](ace-step-mlx.md#bauen-und-prüfen).

Die Tests der Python-Runner brauchen weder Gewichte noch zusätzliche Pakete und laufen im Workflow `desktop.yml`:

```
cd scripts/desktop/training-runtime
python3.11 -m unittest discover -s common -t .
python3.11 -m unittest discover -s ace-step
python3.11 -m unittest discover -s stable-audio-3
```

Fälle, die PyTorch oder NumPy brauchen, werden ohne diese Pakete übersprungen. In der Laufzeit von ACE-Step laufen auch sie.
