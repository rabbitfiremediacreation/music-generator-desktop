# Adapter übernehmen und vergleichen

Ein [Training](auftraege.md) hinterlässt ein Ergebnis und mehrere Zwischenstände. Jeder davon ist ein vollständiger Adapter. Im Bereich **Training** kannst du ihn anhören und danach zu deinen LoRAs hinzufügen.

## Übernehmen

1. **Auswählen.** „Ergebnis übernehmen“ steht an jedem fertigen Training. Unter „Verlauf und Zwischenstände“ hat jeder Schritt seinen eigenen Knopf. Schnitt ein früherer Schritt bei den [Testaufnahmen](auftraege.md#testaufnahmen) besser ab, steht er als „Empfohlen“ gleich neben dem Ergebnis.
2. **Benennen.** Die App schlägt Datensatz, Modell und Schritt vor. Der Dialog zeigt auch den Lizenzhinweis des Trainers.
3. **Verwenden.** Der Adapter steht danach im Songformular seines Modells unter „LoRA“.

- Die App kopiert den Adapter in den Modellordner. Training und Adapter lassen sich unabhängig voneinander löschen.
- Sie prüft die Kopie mit denselben Regeln wie beim Laden. Ist das Modell installiert, vergleicht sie auch die Größen der Schichten.
- Derselbe Zwischenstand ergibt immer denselben Eintrag. Beim zweiten Mal bleibt der erste Name.
- Bei Stärke 1 wirkt der volle gelernte Stil. Kleinere Werte schwächen ihn ab.
- Das Triggerwort zeigt die App nur als Hinweis. Der Stil wirkt auch ohne dieses Wort, und die App fügt es nie selbst ein.

## Eigene Dateien

In der LoRA-Verwaltung von ACE Music v1 Flash, ACE-Step und Stable Audio 3 gibt es „Datei wählen“ und „Ordner wählen“. Zu welchem Modell eine LoRA gehört, entscheiden ihre Dateien:

| Angabe in den Dateien | Ergebnis |
| --- | --- |
| bekanntes Modell von ACE-Step oder Stable Audio 3 | wird diesem Modell zugeordnet, auch wenn gerade ein anderes gewählt ist |
| zwei verschiedene Modelle | wird abgelehnt |
| kein bekanntes Modell | gilt als LoRA für Flash und muss dessen Regeln erfüllen |

Die Angabe steht in `base_model_name_or_path` der `adapter_config.json` oder in `lora_config` der Gewichte. Für ACE-Step ist deshalb der ganze Ordner nötig.

## Hörvergleich

Er steht an jedem beendeten Training, das mindestens einen Zwischenstand hat, auch an einem angehaltenen oder fehlgeschlagenen. Die App erzeugt dieselbe Musik ohne Adapter und mit ein bis drei Adaptern:

- **Testaufnahme:** Beschreibung des ersten passenden Ausschnitts, der für den Hörtest zurückgehalten wurde. Bei ACE-Step kommen dessen Liedtext und Sprache dazu. Die Länge folgt dem Ausschnitt, mindestens 10 und höchstens 60 Sekunden.
- **Eigene Beschreibung:** ein instrumentales Stück von 30 Sekunden.

Vorausgewählt sind das Ergebnis und der empfohlene Schritt. Ist das derselbe oder wurde nicht gemessen, kommt der mittlere Schritt dazu.

Alle Stücke haben denselben Seed. Innerhalb einer Beschreibung unterscheidet sie nur der Adapter. Beim Wechsel zwischen den Fassungen läuft die Wiedergabe an derselben Stelle weiter.

Die App nimmt das gewählte Modell, wenn es zum Training passt, sonst das erste passende installierte.

### Warum nicht in der Bibliothek?

Ein Vergleich besteht aus bis zu acht kurzen Stücken, die nur zusammen einen Sinn haben. Sie liegen deshalb beim Training:

- Jedes Training hat höchstens einen Vergleich. Ein neuer ersetzt ihn.
- Er verschwindet mit „Vergleich löschen“, „Von vorn beginnen“ und mit dem Training oder Datensatz.
- Die Stücke warten in derselben Warteschlange wie Songs. Am Computer steht dort „Hörvergleich“ mit dem Namen des Datensatzes.
- Handyzugriff und MCP zeigen weder Vergleiche noch deren Fortschritt.
- Nach einem Neustart der App geht ein unterbrochener Vergleich weiter, wie bei Songs.

## Technik

| Ort | Inhalt |
| --- | --- |
| `training_samples` | Beschreibung, Schritt, Stärke, Parameter und Zustand jedes Stücks |
| `training/jobs/<ID>/samples/` | das Audio des Vergleichs |
| `<Modellordner>/loras/<ID>/adapter.json` | Name, Modell und unter `trained` Trainer, Schritt, Rang, Alpha und Triggerwort |

- `lora::local` ist der einzige Weg für lokale Adapter: Zwischenablage, Prüfsumme, Prüfung, Umbenennen.
- Für einen Vergleich legt die App Zwischenstände, die du noch nicht übernommen hast, als verborgene Einträge ab (`trained.candidate`). Sie erscheinen in keiner Auswahl, und Songs können sie nicht verwenden.
- Verborgene Einträge verschwinden, sobald kein wartendes Stück sie mehr braucht, spätestens beim nächsten Start. Wer den Zwischenstand übernimmt, macht den Eintrag sichtbar.
- Teilen sich zwei gleichzeitig laufende Installationen der App einen Modellordner, kann der Start der einen die verborgenen Einträge der anderen entfernen. Deren wartende Stücke schlagen dann fehl. Übernommene Adapter betrifft das nicht.

### Test mit echten Adaptern

Er schickt je einen Adapter beider Trainer durch den Import der App. Beide Variablen zeigen auf einen Ordner mit `adapter_model.safetensors` und `adapter_config.json`:

```
MUSIC_LORA_STABLE_ADAPTER=/pfad/stable-audio MUSIC_LORA_QA_TRAINED=/pfad/ace-step \
  cargo test --manifest-path src-tauri/Cargo.toml --lib real_trained_adapters_are_recognised -- --ignored
```
