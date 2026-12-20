---
title: Handy-Zugriff
description: Bibliothek und Songerzeugung im Heimnetz vom Handy aus steuern.
sidebar:
  order: 4
---

Vom Sofa aus Songs anhören, herunterladen und neue starten: Mit dem Handy-Zugriff steuerst du dein Studio im eigenen WLAN. Der Rechner erzeugt weiterhin die Musik. Er muss eingeschaltet bleiben, und die App muss laufen.

## Einschalten

Öffne **Einstellungen → Handy-Zugriff** und stelle den Schalter auf **An**. Rechner und Handy müssen im selben Netzwerk sein.

![Handy-Zugriff mit QR-Codes für iPhone-App und Web-App. Adresse und Schlüssel sind Beispiele.](../../../../../assets/screenshots/manual/de/settings-phone.webp)

## Web-App einrichten

Damit die Verbindung verschlüsselt ist, vertraust du einmalig dem Zertifikat deines Rechners.

1. Scanne den Code **Web-App / PWA** mit der Kamera deines Handys.
2. Lade das Zertifikat. **Vergleiche den Fingerabdruck** mit dem in den Einstellungen am Rechner, bevor du ihm vertraust.
3. Installiere es:
   - **iPhone:** Installiere das Profil unter **Einstellungen → Allgemein → VPN und Geräteverwaltung**. Schalte danach unter **Allgemein → Info → Zertifikatsvertrauenseinstellungen** das volle Vertrauen ein.
   - **Android:** Suche in den Einstellungen nach **Zertifikat installieren** und wähle ein CA-Zertifikat. Der Menüname hängt vom Hersteller ab.
4. Öffne im Browser wieder die Einrichtungsseite und tippe auf **HTTPS-Web-App öffnen**.
5. Tippe auf **QR-Code scannen** und scanne am Rechner den Code unter **iPhone-App**. Alternativ tippst du den Zugangsschlüssel ein.

Über das Teilen-Menü in Safari oder die Installationsfunktion deines Browsers legst du die Web-App auf den Startbildschirm.

## iPhone-App verbinden

Für die App **Music Generator Remote** richtest du ebenfalls zuerst das Zertifikat ein (Schritte 1 bis 3). Scanne danach den Code unter **iPhone-App** mit der Kamera.

Auch Songs mit [ACE Music v1 Flash](../../music/flash/#vom-handy-oder-per-mcp-starten) startest du vom Handy. Der Lizenz stimmst du vorher in der Desktop-App zu.

## Sicher bleiben

- Nutze den Handy-Zugriff nur in Netzwerken, denen du vertraust. Wer den Schlüssel hat, kann deine Bibliothek steuern.
- **Neuer Schlüssel** sperrt alle bisherigen Geräte. Verbinde deins danach neu.
- Auf **Aus** ist der Zugang geschlossen. Deine Aufträge laufen am Rechner weiter.

Klappt die Verbindung nicht, hilft [Probleme lösen](../../help/troubleshooting/#das-handy-findet-den-rechner-nicht).
