# Hinweise für Coding-Agents

## Branches und Abläufe

Neue Arbeit startet auf `develop`, ihr Pull Request geht gegen `develop`. `main` enthält die aktuelle Stable und bekommt nur Releases, Hotfixes und Korrekturen der Website. Gemergt wird immer mit Merge-Commit. Das Modell erklärt [docs/branches-and-releases.md](docs/branches-and-releases.md).

Lies vor der Arbeit den passenden Skill:

- Funktion, Fehlerbehebung oder Doku für die nächste Version: [implement](.agents/skills/implement/SKILL.md)
- Neue Version veröffentlichen: [release](.agents/skills/release/SKILL.md)
- Aktuelle Stable korrigieren oder etwas aus `develop` dorthin übernehmen: [hotfix](.agents/skills/hotfix/SKILL.md)
- Pull Request anlegen oder aktualisieren: [pull-request](.agents/skills/pull-request/SKILL.md)

## Nach dem Merge aufräumen

Entwicklungsstände dieses Projekts belegen schnell 20 bis 40 GB, vor allem durch Rust-Builds. Zu jeder Aufgabe gehört deshalb das Aufräumen, sobald ihr Pull Request gemergt oder geschlossen ist.

1. **Prüfen:** Der Worktree enthält keine uncommitteten Änderungen, keine ungepushten Commits und keine anderen Dateien, die noch gebraucht werden. Im Zweifel nachfragen.
2. **Eigene Programme beenden:** Test-App, Vite und Engines, die für die Aufgabe gestartet wurden.
3. **Eigenen Worktree entfernen:** `git worktree remove <Pfad>`, ohne `--force`. Damit verschwinden auch seine Builds. Soll der Worktree bleiben, mindestens diese Ordner löschen:
   - `src-tauri/target` (über 20 GB)
   - `engines/*/target`
   - `src-tauri/resources/engine`, sofern dort nur neu baubare Enginedateien liegen
   - `node_modules` und `dist`
4. **Temporäre Daten löschen:** eigene Testprofile, Modellkopien, Messreihen und Audiodateien im Scratch-Ordner. Was noch gebraucht wird, vorher an einen dauerhaften Ort legen.
5. **Berichten:** kurz nennen, was entfernt wurde, wie viel Platz frei wurde und was bewusst geblieben ist.

Nicht anfassen:

- Worktrees, Builds und Prozesse anderer Aufgaben
- App-Daten, Songs, installierte Modelle und Lizenzzustimmungen der Nutzer
- gemeinsame Caches wie `~/.cargo` oder den Hugging-Face-Cache, außer auf ausdrücklichen Wunsch

Auch während einer Aufgabe nicht mehr benötigte Builds und Messdaten löschen, besonders zusätzliche `--target-dir`-Ordner.
