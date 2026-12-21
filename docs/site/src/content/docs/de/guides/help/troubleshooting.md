---
title: Probleme lösen
description: Lösungen für häufige Probleme mit Music Generator Desktop.
sidebar:
  order: 1
---

## Die Generierung dauert sehr lange

- Schau oben rechts auf **Rechenbackend**. Steht dort **CPU**, wird deine Grafikkarte nicht genutzt. Aktualisiere den Grafiktreiber und starte die App neu.
- Nimm kürzere Songs, weniger Versionen und höchstens 30 Iterationen.
- Nutze **Standard** statt **XL**.

## Der Song bricht mit „Timeout“ ab

Erhöhe unter **Einstellungen → Generierung** den Wert **Timeout (Min.)** und klicke am Song auf **Erneut versuchen**.

## Der Speicher reicht nicht

Schließe andere Programme, verkürze den Song oder wähle ein kleineres Modell. Im Expert Mode gibt es kleinere Quantisierungen.

## Der Song klingt verzerrt

Stelle unter **Einstellungen → Modelle → LLM - Text** die Option **Sprachmodell rechnet auf** auf **Nur CPU**. Die Klangerzeugung nutzt weiterhin die Grafikkarte.

## Ein Modell lässt sich nicht auswählen

- Ist die passende [Engine](../../settings/models/) installiert?
- Reicht der Arbeitsspeicher? **XL** blendet die App sonst aus.
- Steht dort, dass der Expert Mode nötig ist? Schalte ihn ein oder wähle **Empfohlene Auswahl übernehmen**.

## ACE Music v1 Flash fehlt in der Auswahl

- **Windows:** Flash gibt es vorerst nicht. Warum, steht in [#502](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues/502).
- **Mac:** Flash braucht einen Apple-Chip und mindestens 24 GiB Arbeitsspeicher.
- **Linux:** Flash braucht eine NVIDIA-Karte mit mindestens 7,5 GiB Grafikspeicher.
- Hast du der Lizenz zugestimmt und die Runtime installiert? Wie das geht, steht unter [Flash einrichten](../../settings/flash/).

## Die Verlängerung bleibt stumm

Meldet die App „ACE-Step hat für den neuen Teil nur Stille geliefert“, [öffne ein Issue](#protokolle-finden-und-hilfe-bekommen) und nenne Grafikkarte und App-Version.

## Ein Download schlägt fehl

Prüfe Internetverbindung und freien Speicher und starte den Download erneut. Er setzt dort fort, wo er aufgehört hat. Lehnt Hugging Face ab, brauchst du ein [Token](../../settings/models/#geschützte-modelle-laden).

## Das Mikrofon funktioniert nicht

Erlaube den Zugriff in den Systemeinstellungen:

- **macOS:** **Datenschutz & Sicherheit → Mikrofon**
- **Windows:** **Datenschutz und Sicherheit → Mikrofon**

Starte die App danach neu. Halte den Knopf mindestens fünf Sekunden gedrückt.

## Spuren lassen sich nicht trennen

- Unter Windows und Linux muss **Python 3.12** installiert sein. Starte die App nach der Installation neu.
- Unter **Einstellungen → Modelle → Engines** muss die **Demucs-Laufzeit** installiert sein.

## Das Handy findet den Rechner nicht

- Sind beide Geräte im selben WLAN? Gastnetze trennen Geräte oft voneinander.
- Erlaube Music Generator in der Firewall des Rechners.
- Hat der Rechner eine neue Adresse? Schalte den Handy-Zugriff aus und wieder ein.
- Meldet die App einen belegten Port, beende das andere Programm auf Port 8767 oder 8768.

## Ein Ordner ist nicht erreichbar

Schließe das Laufwerk an und starte die App neu. Auf dem Mac wählst du den Ordner bei Bedarf unter **Einstellungen → Bibliothek & Export** noch einmal aus.

## Protokolle finden und Hilfe bekommen

Im [Datenordner](../../installation/update/#daten-sichern) liegt der Ordner `logs`:

| Datei | Inhalt |
| --- | --- |
| `desktop.log` | App allgemein |
| `ace-server.log` | Klangerzeugung mit ACE-Step |
| `stem-separation.log` | Trennen von Spuren |
| `export.log` | Export |

Findest du keine Lösung, [öffne ein Issue auf GitHub](https://github.com/rabbitfiremediacreation/music-generator-desktop/issues). Nenne App-Version, Betriebssystem und Grafikkarte und beschreibe, was du gemacht hast. Protokolle können Ordnernamen und Songtexte enthalten. Sieh sie durch, bevor du sie anhängst.
