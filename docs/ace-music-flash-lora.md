# Eigene LoRAs für ACE Music v1 Flash

Du kannst **eine eigene LoRA** vom Computer laden und ihre Stärke je Song einstellen. Das geht mit der offiziellen Runtime und mit der experimentellen Engine ohne Python. Die App liefert für Flash keine LoRAs mit, schlägt keine vor und sucht oder lädt keine herunter.

[Überblick über die Engine](ace-music-flash.md)

## Verwenden

1. Öffne im Flash-Songformular **Erweitert** und klicke neben **LoRA** auf **Verwalten**. Das geht auch vor dem ersten Import.
2. Klicke auf **Datei wählen** für eine einzelne `.safetensors`-Datei oder auf **Ordner wählen** für einen PEFT-Ordner mit `adapter_model.safetensors` und `adapter_config.json`.
3. Schließe die Verwaltung und wähle die LoRA im Formular aus. Darunter erscheint der Regler für die Stärke. Der Import allein ändert deine Auswahl nicht.

Die Stärke lässt sich von 0,05 bis 2 in Schritten von 0,05 einstellen. Die Vorgabe ist 1. Für einen Song ohne LoRA wählst du **Ohne LoRA**.

Im Modellmanager findest du dieselbe Liste, wenn du eine Flash-Variante wählst und **LoRA** aufklappst. An beiden Stellen kannst du eigene LoRAs hinzufügen und nach Rückfrage löschen. Die Originaldatei bleibt erhalten.

Die App kopiert die LoRA in den Modellordner unter `loras/<Prüfsumme>/`. Das Original kannst du danach verschieben oder löschen. Verknüpfungen wie im Hugging-Face-Cache sind erlaubt, sie müssen auf normale Dateien zeigen. Unpassende Dateien lehnt die App schon vor dem Kopieren ab.

Schreibt ein anderes Programm während des Kopierens noch an der LoRA, etwa ein laufendes Training, lehnt die App sie ab. Sonst könnte eine Mischung aus zwei Ständen entstehen.

## Was passt

Unterstützt sind normale LoRAs für das **Sprachmodell** von Flash, also für Songplan, Partitur und Musik. Alles andere lehnt die App beim Hinzufügen ab, bevor eine Engine startet:

| Abgelehnt | Woran die App es erkennt |
| --- | --- |
| DoRA, `alpha_pattern`, `fan_in_fan_out`, `modules_to_save`, andere PEFT-Verfahren | Angaben in `adapter_config.json`, bei DoRA auch die Namen der Matrizen |
| LoRAs für den Klangteil (DiT), für ACE-Step oder YuE2 | genannte Basis, genanntes Ziel, Namen und Maße der Matrizen |
| Unvollständige oder beschädigte Dateien | Aufbau der Datei, fehlende Gegenstücke, unpassender Rang, unbrauchbares Alpha |

Werte wie NaN in den Gewichten findet erst die Engine beim Laden. Sie startet dann nicht, und der Song endet mit einer Meldung.

Aus Name und Maßen lässt sich nicht erkennen, ob eine passende LoRA auch wirklich mit Flash trainiert wurde oder gut klingt.

### Konfiguration

Wie in der offiziellen Runtime gehört `adapter_config.json` nur zu einer Datei mit dem Namen `adapter_model.safetensors`. Bei anderen Dateinamen zählen nur die Angaben in der Datei selbst (`alpha`, `lora_alpha` oder `lora_scale`), sonst gilt der Faktor 1. Steht in der Konfiguration ausdrücklich `"lora_alpha": null`, zählt aus der Datei nur noch `lora_scale`.

Strenger als die offizielle Runtime ist die App an einer Stelle: Fehlt zu `adapter_model.safetensors` die Konfiguration, lehnt sie ab. Ohne das Alpha würde die LoRA sonst unbemerkt zu stark oder zu schwach wirken. In der macOS-Sandbox darf die App die Nachbardatei einer einzelnen Auswahl nicht lesen, dort hilft **Ordner wählen**.

## Was im Song steht

In den Songdetails stehen Name und Stärke der verwendeten LoRA. Unter **ⓘ Aufnahmedetails** findest du die vollständige Prüfsumme, auch wenn du die LoRA inzwischen entfernt hast. Die Prüfsumme ist SHA-256 über die Gewichte und ihre Konfiguration. Sie bleibt gleich, wenn du dieselbe LoRA später unter anderem Namen erneut hinzufügst.

| Aktion | Regel |
| --- | --- |
| Neues Ende, Verlängern | nur mit derselben LoRA und Stärke wie beim Original |
| Fortsetzen nach einem Neustart | ebenso, der Auftrag behält seine LoRA |
| Neu rechnen in anderer Qualität | ebenso |
| Neue Fassung aus dem Formular | frei wählbar, es entsteht ein neuer Song |

**Warum das Neu-Rechnen die LoRA braucht:** Die LoRA wirkt nur auf das Sprachmodell, der Klangteil selbst bräuchte sie nicht. Die App wiederholt beim Neu-Rechnen aber die ganze Anfrage mit mehr Schritten und vergleicht danach Plan und Partitur. Ohne die LoRA schriebe das Sprachmodell andere Musik.

Fehlt die LoRA oder ist sie beschädigt, endet der Auftrag mit einer Meldung. Die App rechnet **nie still ohne sie**: Nach dem Start muss der Dienst die erwartete Prüfsumme und Stärke melden, sonst schickt die App keinen Song. Solange ein wartender oder laufender Auftrag eine LoRA braucht, lässt sie sich nicht entfernen.

## Wie die Engines sie anwenden

Beide Dienste bekommen die LoRA beim Start (`--lora`, `--lora-scale`). Bleiben LoRA und Stärke gleich, bleibt das Modell für den nächsten Song geladen. Eine Änderung startet den Dienst neu.

- Die Engine ohne Python rechnet die LoRA neben den quantisierten Gewichten, wie die offizielle Runtime unter MLX. Die Modelldateien bleiben unverändert.
- Gewichte in voller Genauigkeit würde sie wie die offizielle Runtime mit der LoRA verrechnen. In den angebotenen 4-bit- und 8-bit-Modellen kommt das nicht vor, dort sind alle passenden Teile quantisiert.
- Der Drafter bleibt in beiden Engines ohne LoRA. Er schlägt nur Token vor, und das angepasste Sprachmodell entscheidet. Eine starke LoRA kann das Schreiben deshalb etwas verlangsamen.
- Handyzugriff und MCP bieten für neue Songs keine LoRA-Auswahl an. Eine Variante über MCP übernimmt die LoRA des Ausgangssongs.

### Vergleich mit dem echten Modell

Geprüft am 2026-12-19 auf einem M5 Pro mit macOS 26.6.2. Die LoRAs waren künstlich: Rang 8, Zufallswerte für alle Projektionen, kein Training. Sie belegen die Rechnung, nicht den Klang echter LoRAs.

| Nachweis | Ergebnis |
| --- | --- |
| Abweichung der Logits zwischen beiden Engines ohne LoRA | 0,05 % mit 4-bit und 8-bit |
| dieselbe Abweichung mit LoRA, Stärke 0,7 | 0,05 % mit 4-bit und 8-bit |
| Wirkung dieser LoRA auf die Logits | rund 26 % |
| Song ohne LoRA, native Engine vor und nach dieser Änderung, 20 s, 4-bit | bitgleiche WAV-Datei |
| Song mit LoRA, Stärke 0,7, 20 s, 4-bit | in beiden Engines fertig und anders als ohne LoRA |
| Neues Ende | in beiden Engines mit derselben LoRA fertig, ohne LoRA und mit Stärke 0,8 abgelehnt |
| Beschädigte LoRA (NaN) und fehlende Datei | beide Dienste werden nicht bereit |
| Von der App hinzugefügte LoRA | beide Dienste melden dieselbe Prüfsumme, ein zweiter Auftrag nutzt den laufenden Dienst weiter |

**Nicht geprüft:** NVIDIA-Varianten, echte trainierte LoRAs, ein ganzer Song mit LoRA über Oberfläche und Warteschlange mit echtem Modell und die Dateiauswahl in der macOS-Sandbox.

## Was die Lizenz dazu sagt

Sachliche Zusammenfassung der [ACE Music v1 Flash Community License](../licenses/ACE-Music-V1-Flash-LICENSE.txt), **keine Rechtsberatung**. Maßgeblich ist der Originaltext.

| Thema | Abschnitt | Inhalt |
| --- | --- | --- |
| LoRAs anlegen und nutzen | 1.5, 2 | „Fine-tuned“ oder „merged“ Gewichte und auf dem Modell beruhende Werke sind „Model Derivatives“. Eine für Flash trainierte LoRA fällt vermutlich darunter. Anlegen, ändern und nutzen ist erlaubt. |
| Eigentum an der LoRA | 6.1 | Deine Änderungen und Derivate gehören dir, vorbehaltlich der Rechte von ACE Music und solange du die Lizenz einhältst. |
| Songs mit LoRA | 1.5, 6.2 | Ergebnisse („Outputs“) sind keine Model Derivatives. ACE Music beansprucht daran keine Rechte. Für sie und ihre Verwendung bist du verantwortlich, auch für Rechte an Werken, Aufnahmen, Stimmen und Abbildern. |
| LoRA weitergeben | 3, 5.2 | Lizenztext mitgeben, geänderte Dateien kennzeichnen, den vorgegebenen NOTICE-Text beilegen, keine widersprechenden Bedingungen stellen und Empfänger an Abschnitt 5 und Exhibit A binden. Modellkarte oder README müssen sagen, dass die LoRA auf ACE Music v1 Flash beruht, und auf https://acemusic.ai verlinken. |
| Songs weitergeben | 3 | Einzelne Ergebnisse brauchen diesen Link nicht. |
| Umsatzgrenze | 4.2 | Gilt mit LoRA genauso. Der Umsatz eines anderen Unternehmens zählt mit, wenn du ihm eine Kopie der lizenzierten Werke gibst oder sie für es betreibst. Nur fertige Songs zu liefern zählt nicht. |
| Training | 5.3 | Modell und Ergebnisse dürfen keine anderen KI-Modelle trainieren. Ausgenommen sind Flash selbst und seine Derivate. Eine Flash-LoRA darf danach auch mit Flash-Songs trainiert werden, eine LoRA für ACE-Step nicht. |
| Fremde Rechte | Exhibit A, 1 | Keine Verletzung von Urheber- und anderen Rechten. Das betrifft auch die Trainingsdaten einer LoRA und die Songs damit. |
| Stimmen echter Personen | Exhibit A, 2 | Stimme, Name oder Abbild erkennbarer Künstler dürfen nur mit deren vorheriger Zustimmung nachgeahmt werden. |
| Ende der Lizenz | 8 | Danach sind Kopien der lizenzierten Werke zu löschen, also auch abgeleitete LoRAs. |

Für fremde LoRAs gelten zusätzlich die Bedingungen ihrer Urheber. Die App kann weder Herkunft noch Rechte einer LoRA prüfen. Sie verteilt selbst keine Gewichte und keine LoRAs.

## Selbst prüfen

```sh
npx vitest run frontend/flash/flash-lora.test.tsx
cargo test --manifest-path src-tauri/Cargo.toml --lib lora
cd engines/flash-mlx && MACOSX_DEPLOYMENT_TARGET=26.2 cargo test --locked lora
```

Den Vergleich der Logits mit dem echten Modell zeichnet `engines/flash-mlx/tests/reference.py` auf, mit LoRA-Datei und Stärke als letzten Argumenten. Danach prüft ihn `language_model_matches`:

```sh
FLASH_MODELS=/pfad/zum/modell FLASH_REFERENCE=/pfad/zur/aufzeichnung \
  cargo test --locked language_model_matches -- --ignored --nocapture
```

Ob ein echter Dienst die von der App hinzugefügte LoRA bestätigt, prüft dieser Test. Für die offizielle Runtime ist das Programm ein Startskript wie beim [Vertragstest](ace-music-flash.md#tests):

```sh
FLASH_LORA_PROGRAM=/pfad/zu/flash-mlx FLASH_LORA_VARIANT=ace-music-flash-native-4bit \
FLASH_LORA_MODEL=/pfad/zum/modell FLASH_LORA_FILE=/pfad/zur/lora \
MUSIC_ENGINE_QA_SUPERVISOR="$PWD/src-tauri/target/debug/music-generator" \
cargo test --manifest-path src-tauri/Cargo.toml --lib a_real_service_confirms -- --ignored
```

Von Hand je Engine:

1. Eine eigene LoRA als Datei und eine als Ordner hinzufügen. Beide erscheinen unter **Eigene LoRAs**.
2. Eine LoRA für ACE-Step wählen. Die App lehnt sie mit einer verständlichen Meldung ab.
3. Denselben Seed ohne LoRA und mit LoRA rechnen. Die Songs unterscheiden sich, und die Songdetails nennen Name, Stärke und Prüfsumme.
4. Vom Song mit LoRA ein neues Ende und eine andere Qualität rechnen.
5. Die LoRA entfernen und das neue Ende noch einmal starten. Es erscheint eine Meldung und kein Song. Nach erneutem Hinzufügen geht es wieder.
