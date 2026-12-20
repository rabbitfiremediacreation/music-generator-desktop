# ACE Music v1 Flash: Release-Checkliste

Modell von [ACE Music](https://acemusic.ai). [Technik, Grenzen und manuelle Tests](ace-music-flash.md)

## Auflagen und Nachweise

| Auflage | Umsetzung | Test |
| --- | --- | --- |
| Berechnung nur auf dem Gerät, kein Cloud-Fallback | `flash/service.rs`, `flash/environment.rs` | `the_service_is_started_with_explicit_app_owned_paths`, `service_environment_is_offline_and_app_owned` |
| Flash-Dienst nur auf `127.0.0.1` | `flash/service.rs` | `the_service_is_started_with_explicit_app_owned_paths` |
| MCP und Handy nur mit Zustimmung aus der Desktop-App | `admission.rs`, `catalog/provider.rs`, `mcp/server.rs`, `phone_access.rs` | `without_consent_every_tool_points_to_the_desktop_dialog`, `with_consent_songs_are_queued_with_their_options`, `songs_wait_for_the_license_decision_on_the_computer` |
| Hinweis, den Zugang nicht weiterzugeben (Abschnitt 4.3) | `FlashAccessNote.tsx` | `PhoneAccessField.test.tsx`, `McpSettings.test.tsx` |
| Zustimmung vor jedem Download und jeder Nutzung | `flash/consent.rs`, `FlashTermsDialog.tsx` | `weights_are_not_requested_without_consent`, `nothing_is_downloaded_without_consent`, `flash-setup.test.tsx` |
| Auch bei vorhandenen Dateien und alter Warteschlange | `verification.rs`, `admission.rs` | `existing_files_do_not_replace_the_license_decision`, `new_retried_and_restored_jobs_stop_at_the_license` |
| Gewichte nur direkt vom offiziellen Repository | `models/catalog.json`, `flash/release.rs` | `catalog_takes_every_weight_from_the_pinned_official_repository`, `every_download_is_pinned_to_an_official_release` |
| Keine Gewichte in Git und Paketen | `scripts/desktop/flash-boundary.mjs`, `verify-bundle.mjs` | `flash-boundary.test.mjs` und die Paketprüfung der CI |
| Lizenztexte und LGPL-Quellen im Enginepaket der offiziellen Runtime | `scripts/desktop/prepare-flash-runtime.mjs`, `scripts/desktop/flash-runtime/` | Ordner `engine/flash-runtime/licenses/` im Paket ansehen |
| Link „ACE Music“ beim Erzeugen und Abspielen | `AceMusicLink.tsx` unter „Modelle wählen“, solange Flash gewählt ist, und in der Songzeile, `mobile/App.tsx` in der Navigation | `library.test.tsx`, `mobile/App.test.tsx`, `flash-setup.test.tsx` |
| Link in About, README und Hinweisen, URL ohne GUI | `AboutSettings.tsx`, `README.md`, `THIRD_PARTY_NOTICES.md`, `music-generator-mcp.rs` | `flash-boundary.test.mjs`, `flash-setup.test.tsx` |
| Unveränderter Lizenztext mit AUP, offline lesbar | `licenses/ACE-Music-V1-Flash-LICENSE.txt` | `embedded_license_is_the_published_text_with_its_policy` |
| Keine fremden Dienste übernehmen oder beenden | `flash/service.rs` | `foreign_services_receive_no_user_data_and_keep_running` |
| Keine Kosten, kein Hosting, keine eigene Verteilung | nicht vorhanden | vor jeder Änderung Rücksprache des Projektinhabers mit ACE Music |

## Vor der Veröffentlichung

- [ ] Projektinhaber: archivierte Freigabe mit dem Umfang in [Lizenz und Umfang der Freigabe](ace-music-flash.md#lizenz-und-umfang-der-freigabe) vergleichen.
- [ ] Projektinhaber: vor dem Release bestätigen, dass die Freigabe die Steuerung per MCP und Handy umfasst.
- [ ] [Manuellen Test](ace-music-flash.md#manueller-test-je-plattform) auf Linux mit NVIDIA-Karte ([#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412)) und auf einem Mac mit einer selbst gebauten Version durchführen. Windows erst, wenn [#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502) geklärt ist.
- [ ] Experimentelle Engine: über die Oberfläche und als signiertes Paket in der App-Sandbox prüfen (Vorhören, Pause, Neustart, Entwurf, Retake, Transponieren). Im Hörvergleich mit der offiziellen Runtime prüfen. Auf einem Mac ohne M5 oder mit macOS vor 26.2 prüfen.
- [ ] macOS: [Song aus einem signierten Paket](ace-music-flash.md#song-aus-einem-signierten-paket) mit beiden Engines erzeugen und die Notarisierung der Enginepakete im CI-Lauf ansehen.
- [ ] Attribution in kleinen Fenstern, bei Zoom und in allen Themes ansehen, auch mit Tastatur und Screenreader.
- [ ] Paketprüfung der CI auf allen drei Plattformen ansehen.
- [ ] Lizenz, AUP und Modellrevision beim Hersteller auf neue Fassungen prüfen.
- [ ] Die Textbausteine unten auf Website, Download- und Release-Seite übernehmen.
- [ ] Umsatzhinweis nach Abschnitt 4.2 in die Versionshinweise aufnehmen.

## Textbausteine

### Website und Downloadseite, Deutsch

> **ACE Music v1 Flash, optional und lokal**
> Das Modell stammt von [ACE Music](https://acemusic.ai). Nach deiner Zustimmung zur Community License lädt die App es direkt vom Hersteller. Danach erzeugst du Songs ohne Internet auf deinem eigenen Rechner. Unter Linux brauchst du eine passende NVIDIA-Grafikkarte. Dort ist Flash noch nicht auf echter Hardware getestet, Rückmeldungen gern in [#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412). Für Windows gibt es Flash vorerst nicht, weil die Windows-Sicherheit den Dienst des Herstellers meldet. Das klären wir gerade ([#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502)). Das Mac-Paket braucht einen Apple-Chip und mindestens 24 GB Arbeitsspeicher.

### Website und Downloadseite, Englisch

> **ACE Music v1 Flash, optional and local**
> The model is made by [ACE Music](https://acemusic.ai). Once you accept its Community License, the app downloads it directly from the publisher. After that you create songs offline on your own computer. Linux needs a suitable NVIDIA graphics card. Flash has not been tested on real hardware there yet, feedback is welcome in [#412](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/412). Flash is not available for Windows for now, because Windows Security flags the publisher's service. We are clarifying this ([#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502)). The Mac package needs Apple silicon and at least 24 GB of memory.

### Seiten ohne Links

> Musikmodell: ACE Music (https://acemusic.ai)

> Music model: ACE Music (https://acemusic.ai)

### Versionshinweise, Deutsch

> ACE Music v1 Flash steht unter der ACE Music v1 Flash Community License. Lokale kommerzielle Nutzung ist unter ihren Bedingungen erlaubt. Bei mehr als 500.000 USD Gesamtumsatz in zwölf Monaten gelten Meldepflichten und danach eine separate Lizenz (Abschnitt 4.2). Dabei zählen verbundene Unternehmen mit, unter Umständen auch Geschäftskunden, für die du das Modell betreibst.

### Versionshinweise, Englisch

> ACE Music v1 Flash is licensed under the ACE Music v1 Flash Community License. Local commercial use is permitted under its terms. Above USD 500,000 total revenue within twelve months, you must notify ACE Music and then obtain a separate license (Section 4.2). Affiliates count towards this amount, and so may business customers for whom you run the model.
