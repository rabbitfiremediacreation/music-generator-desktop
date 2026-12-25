# Trainingsdatensätze

Das Training ist eine [Labs-Funktion](auftraege.md) und muss erst eingeschaltet werden.

Im Arbeitsbereich **Training** sammelst du Aufnahmen und beschreibst sie. Ein fertiger Datensatz enthält alles, was ein Trainer für einen Adapter (LoRA) braucht. Wie du ihn trainierst, steht unter [Trainings](auftraege.md). Alles bleibt auf deinem Gerät.

## So geht es

1. **Datensatz anlegen.** Ein Triggerwort ist optional. Es wird beim Training vor jede Beschreibung gesetzt. Der gelernte Klang kommt auch ohne das Wort.
2. **Aufnahmen hinzufügen.** Dateien und Ordner per Dialog oder Drag-and-drop, Songs aus der Bibliothek. Möglich sind WAV, MP3, FLAC, M4A und OGG in Mono oder Stereo, bis 250 MB und 30 Minuten je Datei. Bei Songs übernimmt die App Titel, Beschreibung, Songtext, Sprache, Tempo und Tonart, soweit bekannt.
3. **Nutzungsrecht wählen.** Eigenes Werk, Erlaubnis oder gemeinfrei. Die App gibt nichts vor.
4. **Beschreiben und schneiden.** Eine Aufnahme hat zuerst einen Ausschnitt über die ganze Länge. Du kannst Anfang und Ende setzen, weitere Ausschnitte anlegen oder in gleich lange Abschnitte teilen. Ein Rest unter 5 Sekunden kommt zum letzten Abschnitt. Abschnitte übernehmen die Beschreibung, aber nicht den Songtext.

## Training und Hörtest

Aufnahmen für den Hörtest werden nicht trainiert. Die App braucht sie für den Hörvergleich und um zu zeigen, [ab wann ein Training nur noch auswendig lernt](auftraege.md#testaufnahmen). Ab 5 Aufnahmen schlägt die App etwa jede fünfte dafür vor, und du kannst jede umstellen. Die Wahl gilt für die Aufnahme und damit für alle ihre Ausschnitte.

## Wann ein Datensatz fertig ist

- Mindestens eine Aufnahme ist für das Training vorgesehen.
- Jede Aufnahme hat ein Nutzungsrecht.
- Jeder Ausschnitt hat eine Beschreibung und ist 1 bis 600 Sekunden lang.

Das gilt auch für Aufnahmen im Hörtest. Geprüft wird nur in `src-tauri/src/training/readiness.rs`.

## Herkunft und Lizenz

Bei Songs aus der Bibliothek speichert die App das Modell und bei Remixen und Verlängerungen auch das Modell der Vorlage. Aufnahmen, die von ACE Music v1 Flash stammen oder darauf beruhen, dürfen nach [Abschnitt 5.3 der Lizenz](../ace-music-flash-lora.md#was-die-lizenz-dazu-sagt) nur Flash trainieren. Die App zeigt das an der Aufnahme an und gibt den Datensatz für kein anderes Modell heraus. Die Regel steht in `origin.rs`.

Bei Dateien kennt die App die Herkunft nicht. Das gilt auch für Flash-Songs, die du exportiert und als Datei wieder hinzugefügt hast. Hier zählt deine Angabe zum Nutzungsrecht.

## Speicherung

| Ort | Inhalt |
| --- | --- |
| `training_datasets` | Name und Triggerwort |
| `training_recordings` | Name, Länge, Hash, Nutzungsrecht, Verwendung, Sprache, Tempo, Tonart, Herkunft |
| `training_clips` | Anfang, Ende, Beschreibung, Songtext |
| `training/<ID>/` im Datenordner | Kopie der Datei als `source.*`, bei komprimierten Dateien zusätzlich `decoded.wav` |

- Deine Dateien und die Bibliothek bleiben unverändert. Einen Song zu löschen ändert keinen Datensatz.
- Gleicher Klang kommt je Datensatz nur einmal vor. Verglichen werden die Samples, nicht Name oder Tags.
- Mit einem Datensatz verschwinden seine Kopien. Reste abgebrochener Importe räumt der nächste Start weg.

## Übergabe an einen Trainer

`training::export::write_items` schreibt die Ausschnitte einer Seite als Stereo-WAV (32 Bit Float) in der gewünschten Abtastrate und liefert die Einträge für den JSON-Auftrag: `audio`, `caption`, `lyrics`, `language`, `bpm`, `key`. Unbekannte Angaben fehlen. Das Triggerwort steht im Datensatz und gehört in den Auftrag selbst.

Unveränderte Ausschnitte ergeben immer dieselben Bytes. Eine korrigierte Beschreibung macht im Cache eines Trainers deshalb nur diesen Eintrag ungültig.
