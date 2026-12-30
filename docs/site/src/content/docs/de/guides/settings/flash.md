---
title: ACE Music v1 Flash einrichten
description: Die optionale Engine ACE Music v1 Flash installieren, ihre Lizenz verstehen und wieder entfernen.
sidebar:
  order: 7
---

**ACE Music v1 Flash** ist ein zusätzliches Musikmodell von [ACE Music](https://acemusic.ai). Es schreibt erst eine Partitur und nimmt danach den Song auf. Es rechnet nur auf deinem Rechner. ACE-Step und die anderen Engines bleiben unverändert, und ohne deine Zustimmung zur Lizenz lädt die App keine Modelldateien.

Was du damit machen kannst, steht unter [Songs mit ACE Music v1 Flash](../../music/flash/).

## Läuft es auf deinem Rechner?

| System | Variante | Mindestens | Modell |
| --- | --- | --- | --- |
| Linux x64 mit NVIDIA | INT4 | 7,5 GiB Grafikspeicher, 15 GiB RAM | 8,6 GB |
| | INT8 | 9,5 GiB Grafikspeicher, 15 GiB RAM | 9,3 GB |
| | BF16 | 22,5 GiB Grafikspeicher, 23 GiB RAM | 10,6 GB |
| Mac mit Apple-Chip | MLX 4-bit | 16 GiB RAM mit Native MLX, 24 GiB mit der Engine von ACE Music | 10,9 GB |
| | MLX 8-bit | 32 GiB RAM | 11,8 GB |

Die App empfiehlt dir die kleinste passende Variante. Dazu kommt einmalig die Laufzeitumgebung: auf dem Mac rund 230 MB, unter Linux rund 3,9 GB.

- **Linux:** Auf echten NVIDIA-Karten ist Flash noch nicht getestet. Deine Rückmeldung hilft uns in [#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412).
- **Windows:** vorerst nicht. Microsoft Defender hat den Dienst des Herstellers, mit dem Flash rechnet, als Bedrohung gemeldet. Woran das liegt, klären wir in [#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502). Bis dahin gibt es Flash unter Windows nicht.
- **Nicht unterstützt:** Intel-Macs und Grafikkarten von AMD und Intel.

## Installieren

1. Öffne **Einstellungen → Modelle → Musikerzeugung** und klicke auf **Modell hinzufügen**.
2. Wähle **ACE Music v1 Flash** und eine Variante.
3. Klicke auf **Lizenz prüfen und installieren**.
4. Lies die Lizenz, setze das Häkchen und klicke auf **Zustimmen und installieren**.

Den Download kannst du abbrechen und später fortsetzen. Danach brauchst du für neue Songs kein Internet mehr.

## Zwei Engines für den Mac

| | ACE Music v1 Flash | ACE Music v1 Flash · Native MLX |
| --- | --- | --- |
| Von wem | ACE Music | unsere eigene Umsetzung ohne Python, Teil der **Open Native Engines (ONE)**, **experimentell** |
| Arbeitsspeicher | ab 24 GiB | ab 16 GiB |
| Download | rund 230 MB | rund 14 MB |
| Songs verlängern | nein | ja |

Die App empfiehlt auf dem Mac **Native MLX** und kennzeichnet sie mit **ONE**. Wähle sie unter **Modell hinzufügen** aus. Die App installiert dann auch die Engine. Hast du die Engine von ACE Music schon eingerichtet, bleibt sie erhalten und nutzbar.

Sie nutzt dieselben Modelldateien, du lädst sie also nur einmal. Ab einer Stelle neu erzeugt jede Engine nur ihre eigenen Songs. Verlängern kann nur die experimentelle Engine, ebenfalls nur ihre eigenen Songs. Songs der offiziellen Engine setzt du [mit ACE-Step fort](../../music/flash/#mit-ace-step-verlängern).

ACE Music hat die experimentelle Engine weder entwickelt noch geprüft. Ihre Songs können anders ausfallen als die der offiziellen Engine, auch bei gleichem Seed. Mit dem Enginepaket von 0.6.0 ergeben manche Seeds einen anderen Song als vorher. Vorhandene Audiodateien bleiben unverändert.

Getestet ist sie bisher auf zwei Macs:

- **M5 Pro mit 64 GB**
- **M1 Pro mit 32 GB:** nur die Engine selbst mit 4-bit und 8-bit, noch nicht die fertige App. Ein Song mit 74 Sekunden dauerte bei geladenem Modell rund 3 Minuten.

Andere Macs und macOS vor 26.2 sind noch nicht getestet.

## Speicher sparen mit Native MLX

Unter **Einstellungen → Modelle → Engines** klappst du unter der Tabelle **ACE Music v1 Flash · Native MLX** auf. Der Bereich erscheint, sobald die experimentelle Engine installiert ist.

- **DiT precision:** `BF16` ist voreingestellt, auf Macs mit weniger als 24 GiB Arbeitsspeicher `8-bit`. `8-bit` und `4-bit` brauchen weniger Speicher für den Teil, der aus der geschriebenen Musik den Klang macht. **Auch bei gleichem Seed kann ein anderer Song entstehen.**
- **Low VRAM:** hält nur die Modellteile im Speicher, die gerade rechnen. Vorschau, Pause und Fortsetzen bleiben. Dafür lädt jeder Song die Modelle neu und dauert länger, auch nach einer Pause. Eine Änderung gilt ab dem nächsten Song. Auf Macs mit weniger als 24 GiB ist Low VRAM immer an.

Eine neue Precision gilt für neue Songs. Neues Ende, Verlängern und andere Qualität behalten die des Originals. Was benutzt wurde, steht unter **ⓘ Aufnahmedetails**. Über MCP und Handy gelten die Einstellungen des Desktops.

Sprachmodell, Drafter und Text-Encoder rechnen mit 4-bit oder 8-bit, je nachdem, welche Variante du als Modell wählst.

Mit dieser Engine bietet die App **MLX 4-bit** ab 16 GiB Arbeitsspeicher an. Auf einem Mac mit 16 GB ist das noch nicht getestet, die Grenze folgt aus Messungen auf größeren Macs. **MLX 8-bit** braucht weiter 32 GiB.

Auf einem M5 Pro brauchten Testsongs von rund 60 s mit der 8-bit-Variante höchstens 11,1 GB. Mit `8-bit` waren es 9,8 GB, mit `4-bit` 9,1 GB und mit Low VRAM 6,4 bis 7,1 GB. Low VRAM änderte am Ergebnis nichts.

Auf einem M1 Pro mit 32 GB brauchte die Engine ohne die App mit der 4-bit-Variante und Low VRAM 9,5 GB für einen Song von 60 s, mit `8-bit` 8,2 GB. Ein Instrumental von knapp 10 Minuten brauchte 9,8 GB. Andere Macs sind nicht gemessen.

## Eigene LoRA verwenden

Flash nimmt eine eigene LoRA von deinem Rechner, als `.safetensors`-Datei oder als PEFT-Ordner. [So fügst du sie hinzu](../loras/#eigene-loras-für-ace-music-v1-flash).

- **Passend** sind normale LoRAs für das Sprachmodell von Flash. DoRA und LoRAs für den Klangteil, ACE-Step oder YuE2 lehnt die App ab.
- **Stärke:** höchstens 2, voreingestellt ist 1.
- **Im Song gespeichert:** Die Songdetails nennen Name und Stärke, **ⓘ Aufnahmedetails** die vollständige Prüfsumme. Fehlt die LoRA später, meldet die App das und rechnet nicht ohne sie weiter.
- **Löschen** entfernt nur die Kopie in der App, deine Originaldatei bleibt. Es geht erst, wenn kein wartender Song die LoRA mehr braucht.

![Fenster „Flash-LoRAs verwalten“ mit Datei- und Ordnerauswahl, Rechtehinweis und zwei Beispiel-LoRAs.](../../../../../assets/screenshots/0.5.0/flash-loras-de.webp)

*Entwicklungsstand von 0.5.0 mit Beispieldaten.*

Mit fertig trainierten LoRAs und auf NVIDIA-Karten ist das noch nicht getestet.

## Das Wichtigste zur Lizenz

Verbindlich ist allein der vollständige Text, den dir die App vor der Zustimmung zeigt.

- **Veröffentlichen und verkaufen** darfst du deine Musik unter den Bedingungen der Lizenz. ACE Music erhebt keinen Anspruch darauf, sichert aber nicht zu, dass sie einzigartig oder frei von Rechten Dritter ist.
- **Deine Eingaben:** Du brauchst die Rechte an Texten, Partituren und anderem Material. Erkennbare Künstler darfst du nicht ohne ihre vorherige Zustimmung nachahmen.
- **Umsatz über 500.000 USD in zwölf Monaten:** Dann gelten Meldepflichten, und danach brauchst du eine separate Lizenz (Abschnitt 4.2). Verbundene Unternehmen zählen mit, unter Umständen auch Geschäftskunden.
- **KI-Training:** Die Ergebnisse dürfen keine anderen KI-Modelle trainieren oder verbessern. Wenige Ausnahmen stehen im Lizenztext.
- **Zugang nicht weitergeben:** Nutze Flash über [Handy-Zugriff](../phone/) und [MCP](../mcp/) nur für dich selbst. Wer Flash anderen als Dienst anbietet, braucht eine eigene Lizenz von ACE Music. Die wenigen Ausnahmen stehen in Abschnitt 4.3.

Zustimmen kannst du nur im Dialog der Desktop-App. Vorher lehnt die App Flash auch über Handy und MCP ab. Deine Zustimmung speichert sie nur auf diesem Rechner.

## Verwalten und entfernen

Öffne **Einstellungen → Modelle → Engines** und klicke bei ACE Music v1 Flash auf **Verwalten**:

- **Prüfen** und **Reparieren** helfen, wenn Dateien fehlen oder beschädigt sind.
- **Runtime entfernen** löscht die Laufzeitumgebung. Das geht erst, wenn keine Flash-Songs mehr in der Warteschlange stehen.
- **Zwischenergebnisse löschen** gibt Platz frei. Vorhandene Flash-Songs lassen sich danach nicht mehr verlängern oder ab einer Stelle neu erzeugen. Songs aus 0.5.2 oder älter lassen sich dann auch nicht mehr [hochrechnen](../../music/flash/#qualität-nachträglich-erhöhen).
- **Zustimmung zurücksetzen** sperrt Flash, bis du der Lizenz wieder zustimmst.

Die experimentelle Engine entfernst du in derselben Tabelle in der Zeile **MLX**.

Die Modelldateien löschst du unter **Musikerzeugung**. Dort steht jede Variante einmal, auch wenn beide Engines sie nutzen. Löschst du sie, fehlt sie beiden. Deine fertigen Songs bleiben immer erhalten.
