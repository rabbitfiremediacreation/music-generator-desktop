# LoRA-Training für Stable Audio 3 Small Music

Der Runner unter `scripts/desktop/training-runtime/stable-audio-3/` trainiert auf Apple Silicon mit MLX einen Adapter aus eigenen Clips und Beschreibungen. Der vorhandene Loader in `src-tauri/src/lora` wendet ihn unverändert auf das installierte GGUF an. Die App startet den Runner noch nicht selbst: Datensätze, Aufträge, Oberfläche und Installation fehlen.

## Festgelegte Versionen

| Bestandteil | Version |
| --- | --- |
| Trainer | [Stability-AI/stable-audio-3, `4007b6f`](https://github.com/Stability-AI/stable-audio-3/tree/4007b6f2987bcb760626c2b4ae3e3541753984e9/optimized/mlx), Ordner `optimized/mlx`, MIT |
| Trainingsbasis | `dit_sm-music-base_f16.npz` aus [stable-audio-3-optimized, `30cb264`](https://huggingface.co/stabilityai/stable-audio-3-optimized/tree/30cb2644da54bfa63275d1bc7f1fa67fc718680f/MLX), die MLX-Fassung von [stable-audio-3-small-music-base](https://huggingface.co/stabilityai/stable-audio-3-small-music-base/tree/4249e9179cd64a03fc016919c88d0e6f2c5617f3) |
| Encoder | `same_s_encoder_f32.npz` und `t5gemma_f16.npz` aus demselben Repository |
| Inferenz | ARC-Variante [stable-audio-3-small-music, `8bdfb53`](https://huggingface.co/stabilityai/stable-audio-3-small-music/tree/8bdfb53c6b0fbc62113cd571fd37373efe15fa14) als F16-GGUF aus dem Modellkatalog |
| Laufzeit | CPython 3.12, MLX 0.32.5, weitere Pakete mit Prüfsummen in `requirements-macos-arm64.txt` |

`source.json` enthält Revisionen und Prüfsummen. MLX 0.33 liefert keine Pakete mehr für macOS 14, die älteste unterstützte Version der App. Deshalb bleibt es bei 0.32.5.

Der Runner ruft den offiziellen Trainer unverändert auf und ersetzt zur Laufzeit zwei Funktionen: Die Gewichtssuche liest nur noch aus dem Ordner `base`, statt fehlende Dateien herunterzuladen. Das Speichern schreibt Checkpoints zuerst in eine temporäre Datei und benennt sie dann um. Den Fortschritt liest er aus der Fortschrittsanzeige des Trainers, deren Format Upstream für das Dashboard Underfit stabil hält.

## Aufruf

```text
python -I runner.py train request.json
```

```json
{
  "base": "…/MLX",
  "items": [{ "audio": "clip.wav", "caption": "a calm melody", "bpm": 92, "key": "A minor" }],
  "trigger": "zorblax",
  "work": "…/work",
  "output": "…/adapter",
  "options": {
    "rank": 16, "alpha": 16, "steps": 500, "learning_rate": 0.0001,
    "batch_size": 1, "seed": 42, "checkpoint_every": 100
  }
}
```

- **Text:** Aus Trigger, Beschreibung, Tempo und Tonart entsteht derselbe Aufbau wie bei der Generierung in der App: `TrackType: Music, VocalType: Instrumental, zorblax, a calm melody, 92 BPM, A minor`. `lyrics` und `language` bleiben ungenutzt, weil das Modell instrumental ist.
- **Ereignisse:** Eine JSON-Zeile je Ereignis auf stdout (`progress`, `checkpoint`, `result`, `error`), Protokoll auf stderr.
- **Fehlercodes:** `invalid_request`, `base_missing`, `audio_missing`, `audio_unreadable`, `checkpoint_mismatch`, `training_diverged`, `training_failed`, `cancelled`, `unknown_command`.
- **Abbruch:** SIGTERM speichert während des Trainings einen letzten Checkpoint und endet mit `cancelled` und Status 1. Mit `MUSIC_TRAINING_LIFELINE=1` stoppt der Runner ebenso, sobald die App die Pipe an stdin schließt.
- **Fortsetzen:** Derselbe Auftrag setzt am höchsten Checkpoint fort. Weichen Basis, Clips, Texte oder Optionen ab, meldet er `checkpoint_mismatch`. Nach dem Löschen von `work/checkpoints` beginnt das Training neu und nutzt den Cache weiter.
- **Cache:** Schlüssel ist der SHA-256 aus Audioinhalt und Text. Eine korrigierte Beschreibung berechnet nur ihren Eintrag neu. Ein geänderter Trigger ändert alle Texte und damit alle Einträge.

Der offizielle Trainer speichert den Zustand des Optimierers nicht, und Checkpoints liegen in F16 vor. Ein fortgesetzter Lauf entspricht daher nicht bitgenau einem ununterbrochenen. Der Runner addiert den erreichten Schritt zum Seed, damit sich das Rauschen nicht wiederholt.

## Adapter

- Typ `dora-rows`, die Vorgabe von Upstream. Rang 16 und Alpha 16 ergeben 18,5 MB.
- 141 angepasste Matrizen: in jedem der 20 Transformerblöcke `self_attn.to_qkv`, `self_attn.to_out`, `cross_attn.to_q`, `cross_attn.to_kv`, `cross_attn.to_out`, `ff.ff.0.proj` und `ff.ff.2`, dazu `conditioners.seconds_total.embedder.embedding.1`.
- Schlüssel: `model.transformer.layers.<n>.<modul>.parametrizations.weight.0.{lora_A,lora_B,magnitude}`, als F16.
- Die Safetensors-Metadaten enthalten `lora_config` mit Rang, Alpha, Typ, Schritt und `base_model: sa3-sm-music`. `adapter_config.json` ist eine lesbare Kopie davon.

## Messwerte

MacBook mit Apple M5 Pro und 64 GB, macOS 26.6.2, am 24. und 25. Dezember 2026. Datensatz: 20 synthetische Clips mit je 12 Sekunden, vier weitere zurückgehalten.

| Messung | Wert |
| --- | --- |
| Prüfsummen von Clips und Basis | 0,7 bis 1,1 s |
| Caching von 20 Clips einschließlich Laden des Encoders | 0,7 s |
| Training, 12-Sekunden-Clips, Batch 1 | 500 Schritte in rund 92 s, 0,17 bis 0,22 s je Schritt |
| Spitzenbedarf MLX, 12-Sekunden-Clips | 4,5 GB, Prozess insgesamt 5,6 GB |
| Spitzenbedarf MLX, 120-Sekunden-Ausschnitt | 11,4 GB, Prozess insgesamt 13,7 GB, etwa 0,75 s je Schritt |
| Trainingsgewichte | 1,70 GB |
| Python-Laufzeit | 289 MB installiert |

Teile des Trainings liefen gleichzeitig mit einem Rust-Build. Die Zeiten sind Einzelmessungen und keine Vergleichswerte.

Der mittlere Trainingsloss fiel von 1,72 (Schritte 51 bis 100) auf 0,55 (451 bis 500), der niedrigste Abschnitt lag bei 0,42 (401 bis 450). Auf den vier zurückgehaltenen Clips fiel der Loss bei gleichem Rauschen und gleichen Zeitpunkten von 6,29 ohne Adapter auf 0,39 mit Adapter, auf vier Trainingsclips von 6,56 auf 0,37.

## Nachweise

- **Unterbrechung:** Ein Lauf über 500 Schritte erhielt SIGTERM und speicherte Schritt 157. Der zweite Aufruf begann bei Schritt 158 und endete bei 500. Eine geänderte Lernrate führte zu `checkpoint_mismatch`.
- **Offline:** Alle Trainingsläufe liefen mit `sandbox-exec` und gesperrtem Netzwerk.
- **Rust-Loader:** `reads_adapters_of_the_training_runner` prüft das Exportformat ohne Modell. `a_trained_adapter_changes_native_audio_without_touching_the_base` wendet einen echten Adapter mit dem Code der App auf das GGUF an und rendert ohne, mit und wieder ohne Adapter.
- **Engine:** Das Audio stammt aus dem audio.cpp-Paket der Version 0.5.0 über Metal, aufgerufen mit den Argumenten aus `engine/stable_audio.rs`, 8 Schritten und Guidance 1. Start und Sandbox der App sowie ihre Warteschlange waren nicht beteiligt.

| Prompt, 12 s | Ohne Adapter und erneut ohne, SHA-256 | Mit Adapter, SHA-256 | Abstand zum Trainingsklang ohne → mit |
| --- | --- | --- | --- |
| `zorblax, a playful melody, 120 BPM, C minor`, Seed 7 | `29cf7571…`, beide gleich | `de02b6ca…` | 14,0 → 5,4 dB |
| `zorblax, a slow hymn, 72 BPM, G major`, Seed 11 | `3811539d…`, nur einmal gerendert | `ce0080e2…` | 14,1 → 7,5 dB |
| `a hand-played modal jazz instrumental with warm tape and piano`, Seed 42 | `50523bc4…`, beide gleich | `4e102131…` | 8,2 → 6,1 dB |

Der Abstand vergleicht das mittlere Spektrum in 40 Bändern mit den zurückgehaltenen Clips. Ein zurückgehaltener Clip selbst liegt bei 5,8 dB. Das ersetzt keinen Hörvergleich.

**Der Trigger trennt nicht:** Auch der neutrale Jazz-Prompt bekommt bei Stärke 1 das Arpeggio des Datensatzes. Der Adapter hat den Klang gelernt, setzt ihn aber bei jedem Prompt durch. Ursache kann der sehr einheitliche Datensatz sein. Andere Stärken, frühere Checkpoints und vielfältigere Clips sind nicht verglichen.

## Nicht geprüft

- CUDA, Windows und Linux
- Medium und Small SFX
- Q8_0-GGUF mit diesem Adapter
- Macs mit 8 oder 16 GB und macOS 14 oder 15
- echte Musikaufnahmen, Datensätze mit unterschiedlich langen Clips, größere Batches
- der vollständige Weg durch Import, Warteschlange und Sandbox der App

Der Import eigener Dateien in `lora/local.rs` ordnet derzeit jeden Adapter ACE Music v1 Flash zu. Für trainierte Stable-Audio-Adapter braucht er eine eigene Zuordnung.

## Grenzen der Eingabe

- libsndfile liest WAV, FLAC, OGG und MP3. M4A meldet der Runner als `audio_unreadable`.
- Upstream rechnet andere Abtastraten linear und ohne Filter auf 44,1 kHz um. Die App sollte Clips vorher selbst umrechnen.
- Bei längeren Clips trainiert jeder Schritt einen zufälligen Ausschnitt von höchstens 120 Sekunden. Vom Clip werden höchstens zehn Minuten gelesen. Die Beschreibung gilt für jeden Ausschnitt.
- Die Länge des längsten Clips bestimmt den Speicherbedarf aller Schritte, kürzere Clips werden aufgefüllt.

## Lizenzen

- **Trainer:** MIT.
- **Basis und Adapter:** [Stability AI Community License](https://huggingface.co/stabilityai/stable-audio-3-small-music-base/blob/4249e9179cd64a03fc016919c88d0e6f2c5617f3/LICENSE.md). Sie gilt laut Text bereits durch die Nutzung, auch wenn die Repositories ohne Zustimmung herunterladbar sind. LoRA-Adapter nennt sie ausdrücklich als abgeleitete Werke. Wer sie weitergibt, muss die Lizenz und den Hinweistext beilegen, Änderungen angeben und „Powered by Stability AI“ anzeigen. Kommerzielle Nutzung erfordert eine Registrierung, ab 1 Mio. US-Dollar Jahresumsatz eine eigene Lizenz.
- **Textencoder:** Für T5Gemma gelten zusätzlich die [Gemma-Nutzungsbedingungen](https://ai.google.dev/gemma/terms).
- **Daten:** Die Beispielclips erzeugt `example_dataset.py` vollständig selbst. Für eigene Clips brauchen Nutzer die Rechte an den Aufnahmen.

Das ist eine technische Zusammenfassung und keine Rechtsberatung.

## Reproduzieren

Die Trainingsgewichte belegen 1,7 GB. `$WORK` ist ein eigener leerer Ordner.

```sh
RUNTIME=scripts/desktop/training-runtime/stable-audio-3
python3.12 -m venv "$WORK/venv"
"$WORK/venv/bin/pip" install --require-hashes --only-binary :all: -r $RUNTIME/requirements-macos-arm64.txt

mkdir -p "$WORK/runtime" "$WORK/base"
cp $RUNTIME/*.py "$WORK/runtime"
git clone --filter=blob:none --no-checkout https://github.com/Stability-AI/stable-audio-3 "$WORK/runtime/upstream"
git -C "$WORK/runtime/upstream" sparse-checkout set optimized/mlx
git -C "$WORK/runtime/upstream" checkout 4007b6f2987bcb760626c2b4ae3e3541753984e9

for file in dit_sm-music-base_f16 same_s_encoder_f32 t5gemma_f16; do
  curl -fL -o "$WORK/base/$file.npz" "https://huggingface.co/stabilityai/stable-audio-3-optimized/resolve/30cb2644da54bfa63275d1bc7f1fa67fc718680f/MLX/$file.npz"
done
shasum -a 256 "$WORK"/base/*.npz   # mit source.json vergleichen

"$WORK/venv/bin/python" $RUNTIME/example_dataset.py "$WORK/example" "$WORK/base"
"$WORK/venv/bin/python" -I "$WORK/runtime/runner.py" train "$WORK/example/request.json"
```

Tests ohne Modell und ohne zusätzliche Pakete, im Ordner des Runners: `python3.12 -m unittest`.

Der Vergleich mit der Engine braucht das F16-GGUF aus dem Katalog, das entpackte audio.cpp-Paket eines Releases und das kompilierte `scripts/desktop/macos-plugin-probe.cpp`:

```sh
MUSIC_LORA_STABLE_ADAPTER="$WORK/example/adapter" \
MUSIC_LORA_STABLE_WEIGHTS=… MUSIC_LORA_STABLE_PROBE=… MUSIC_LORA_STABLE_PLUGIN=…/providers/audio.cpp/audiocpp_cli \
cargo test --manifest-path src-tauri/Cargo.toml --lib a_trained_adapter -- --ignored
```
