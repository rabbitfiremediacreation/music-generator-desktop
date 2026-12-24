# Arbeitsordner und Aufräumen beim Start

Bezug: [Issue #543](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/543). Temporäre Exportdateien beschreibt [export-cleanup.md](export-cleanup.md).

## Was in den Ordnern liegt

Für einen Song legt die App direkt im Datenordner einen Ordner `music-job-<sechs Zeichen>` an. Je nach Engine stehen darin Beschreibung, Songtext, halbfertiges Audio oder ein Modell mit eingerechneter LoRA. Dieselbe Art Ordner verwenden:

- die Anfrage an YuE2
- hochgeladenes Audio für die Spurtrennung
- die Umwandlung eines Songs für einen Remix
- die Prüfung eines Modells für die Spurtrennung

Der Ordner verschwindet nach Erfolg, Fehler und Abbruch. Nur wenn die App hart endet, bleibt er liegen. Dann löscht ihn der nächste Start, bevor die Warteschlange Songs annimmt.

Angelegt und erkannt werden die Ordner nur in `src-tauri/src/work_folder.rs`. Neue Arbeitsordner mit Inhalten des Nutzers gehören ebenfalls dorthin.

## Was der Start löscht

Gelöscht werden nur echte Ordner direkt im Datenordner, deren Name genau dem Muster entspricht. Dateien, andere Namen und Verknüpfungen bleiben. Eine Verknüpfung innerhalb eines Arbeitsordners verschwindet mit ihm, ihr Ziel bleibt.

Fehler verhindern den Start nicht. Das Protokoll nennt den Pfad und den Fehler, aber keine Inhalte. Der nächste Start versucht es erneut.

## Schutz laufender Ordner

Die Datei `work-folders.lock` im Datenordner ist leer und dient nur als Sperre. Das Betriebssystem gibt eine Sperre frei, sobald der Prozess endet, auch nach einem Absturz.

1. Jede App hält eine geteilte Sperre, solange sie läuft.
2. Jeder Supervisor einer Engine hält ebenfalls eine geteilte Sperre, bis die Engine beendet ist. Nach einem Absturz der App beendet er sie, sobald er das Ende der App bemerkt.
3. Beim Start versucht die App, die Sperre kurz für sich allein zu bekommen. Nur dann räumt sie auf. Danach hält sie die geteilte Sperre.

Hält eine andere App oder eine Engine die Sperre, bleibt alles liegen. Dasselbe gilt, wenn sich die Datei nicht sperren lässt.

Der Einzelinstanz-Schutz der App reicht dafür nicht. Er richtet sich nach dem Namen der App statt nach dem Datenordner, startet bei manchen Fehlern normal weiter und weiß nichts von Engines.

Grenzen:

- Versionen ohne diese Sperre erkennt der Start nicht. Läuft gleichzeitig eine ältere Version mit demselben Datenordner, sind deren Arbeitsordner nicht geschützt.
- Werden App und Supervisor zugleich hart beendet, kann die Engine allein weiterlaufen. Unter macOS und Linux bleibt die Sperre dann bestehen, unter Windows nicht. Das Ergebnis dieser Engine kann ohnehin keine App mehr abholen.
