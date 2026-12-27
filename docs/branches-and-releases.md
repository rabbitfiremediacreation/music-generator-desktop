# Branches und Releases

Auf `develop` entsteht die nächste Version. `main` enthält immer den Stand der letzten Stable. So bleiben Hotfixes für die aktuelle Version möglich, während neue Funktionen auf `develop` weitergehen.

```mermaid
gitGraph
  commit id: "0.5.1" tag: "v0.5.1"
  branch develop
  commit id: "Feature A"
  checkout main
  branch hotfix/0.5.2
  commit id: "Fix"
  checkout main
  merge hotfix/0.5.2 tag: "v0.5.2"
  checkout develop
  merge main
  commit id: "Feature B"
  branch release/0.6.0
  commit id: "Doku, README"
  checkout main
  merge release/0.6.0 tag: "v0.6.0"
  checkout develop
  merge main
```

## Branches

| Branch | Zweck | Entsteht aus | PR gegen |
| --- | --- | --- | --- |
| `develop` | nächste Version, Standard-Branch auf GitHub | | |
| `main` | letzte Stable und ihre Website | | |
| Arbeits-Branch, etwa `t3/382-notenblatt` | Funktion, Fehlerbehebung, Doku | `develop` | `develop` |
| `release/X.Y.0` | Release vorbereiten | `develop` | `main` |
| `hotfix/X.Y.Z` | Fehler in der aktuellen Stable beheben | `main` | `main` |
| `back-merge/X.Y.Z` | `main` nach einem Release oder Hotfix zurückführen | `develop` | `develop` |

## Regeln

- **Alles läuft über Pull Requests und Merge-Commits.** Squash und Rebase trennen die Historien von `main` und `develop`. Außerdem fehlen die einzelnen PRs dann in den erzeugten Versionshinweisen.
- **`develop` bleibt jederzeit veröffentlichbar.** Unfertige Funktionen stehen hinter einem Labs-Schalter, Anleitungen dazu tragen `draft: true`.
- **`develop` trägt immer die nächste Versionsnummer.** Sie steigt mit der Rückführung nach einem Release. Dadurch erkennt die App den Wechsel von Dev zu Stable als Rückkehr zu einer älteren Version.
- **Nach jedem Release und Hotfix geht `main` zurück nach `develop`.** Zurückgeführt wird `main` und nicht der Release-Branch, damit auch der getaggte Commit in `develop` liegt.
- **Migrationen kommen nie in einen Hotfix.** Ihre Position in `src-tauri/src/db/migrations.rs` ist die Schemaversion der Bibliothek. Eine einzeln portierte Migration bekäme auf `main` eine andere Nummer als auf `develop` und würde Bibliotheken beschädigen.

## Was die CI prüft

Die Schnelltests laufen immer zuerst auf Linux. Danach laufen Rust-Tests samt Clippy und der Paketbau gleichzeitig auf eigenen Rechnern.

| Auslöser | Rust-Tests und Clippy | Pakete |
| --- | --- | --- |
| PR gegen `develop` oder einen anderen Branch | Linux | keine |
| PR gegen `main` | Linux, Windows, macOS | alle Plattformen, zum Testen |
| Push auf `develop` | Linux, Windows | alle Plattformen, als Dev-Build |
| täglich um 03:23 UTC, Stand von `develop` | Linux, Windows, macOS | alle Plattformen, als Daily-Build |
| veröffentlichtes GitHub-Release | Linux, Windows, macOS | alle Plattformen und Linux CUDA, als Stable |
| **Desktop bundles** von Hand | Linux, Windows | Linux und Windows, zum Testen |
| **Desktop bundles** von Hand mit `macos` | Linux, Windows, macOS | alle Plattformen, zum Testen |

Ein Release erscheint nur vollständig, wenn alle Tests und Pakete grün sind. Den täglichen Lauf startet GitHub nur auf dem Default-Branch.

macOS-Rechner sind knapp. Deshalb baut und prüft ein Push auf `develop` dort nur das Paket, und Dev- und Daily-Builds erscheinen in zwei Schritten:

1. Windows und Linux erscheinen, sobald die Tests des Laufs und ihre Pakete grün sind.
2. Das signierte Mac-Paket kommt in dasselbe Release, sobald es fertig ist. Erst danach bietet Sparkle den Build auf Macs an.

Fehlt das Mac-Paket, bleiben Macs beim letzten vollständigen Build. Der nächste Push holt es nach, auch wenn er nur Doku ändert. Die Versionshinweise auf dem Mac enthalten dann auch die Änderungen der Builds dazwischen. Der Lauf ohne Mac-Paket bleibt rot, obwohl Windows und Linux erschienen sind.

`merge-gate` ist für beide Branches die einzige Pflichtprüfung. Es wartet nur auf das, was der Auslöser braucht. Reine Doku-Änderungen bauen nichts.

Auf `develop` läuft höchstens ein Dev-Build. Ein neuer Merge bricht ihn ab und baut den neuesten Stand. Nur das Veröffentlichen läuft immer zu Ende. Die Versionshinweise enthalten alles seit dem letzten veröffentlichten Dev-Build, auch die Merges abgebrochener Läufe.

- Bei Merges in kurzen Abständen erscheint kein Dev-Build, bis `develop` lange genug ruht. Der Daily-Build ist davon nicht betroffen.
- Nur den neuesten Lauf neu starten. Ein älterer würde den neueren abbrechen.

Fehler, die nur auf Windows auftreten, zeigt damit erst der Dev-Build, fehlgeschlagene Tests auf macOS erst der Daily-Build. Wer plattformabhängigen Code ändert, startet Tests und Pakete vor dem Merge von Hand:

```sh
gh workflow run desktop.yml --ref BRANCH
```

`-f macos=true` nimmt macOS dazu. Das ist nur für Änderungen gedacht, die wirklich einen Mac brauchen, etwa an Code hinter `cfg(target_os = "macos")`, an den MLX-Engines oder am Mac-Paket. Alle anderen Merges nach `develop` warten nie auf einen Mac-Job.

## Abläufe

Die Schritte stehen in den Skills. Sie gelten für Menschen genauso wie für Agents.

- [implement](../.agents/skills/implement/SKILL.md): Funktion oder Fehlerbehebung für die nächste Version
- [release](../.agents/skills/release/SKILL.md): neue Version aus `develop`
- [hotfix](../.agents/skills/hotfix/SKILL.md): Korrektur der aktuellen Stable, auch mit einzelnen Änderungen aus `develop`

## Website

Die Website beschreibt die aktuelle Stable und erscheint aus `main`. Die Veröffentlichung startet von Hand, weil die Downloads erst Stunden nach dem Release-Merge bereitstehen:

```sh
gh workflow run docs.yml --ref main
```

Korrekturen an der veröffentlichten Website gehen wie ein Hotfix gegen `main`, aber ohne neue Version und ohne Tag. Danach folgt die Rückführung nach `develop`.

## GitHub-Einstellungen

Nur Admins können sie ändern:

- Standard-Branch ist `develop`. Zeitpläne laufen nur dort, und `Closes #123` schließt Issues nur beim Merge dorthin.
- Das Ruleset schützt `main` und `develop`: Änderungen nur per PR, `merge-gate` als Pflichtprüfung, nur Merge-Commits, kein Force-Push, kein Löschen.
- Die Umgebung `github-pages` erlaubt nur `main`.
