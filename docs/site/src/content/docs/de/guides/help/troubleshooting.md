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

## CUDA startet nicht

Ist der NVIDIA-Treiber installiert und CUDA startet unter Windows trotzdem nicht, starte zuerst den Rechner neu. Hilft das nicht, aktualisiere den Treiber.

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
- **Mac:** Flash braucht einen Apple-Chip und mindestens 16 GiB Arbeitsspeicher, mit der Engine von ACE Music 24 GiB.
- **Linux:** Flash braucht eine NVIDIA-Karte mit mindestens 7,5 GiB Grafikspeicher.
- Hast du der Lizenz zugestimmt und die Runtime installiert? Wie das geht, steht unter [Flash einrichten](../../settings/flash/).

## Die Verlängerung bleibt stumm

Unter Windows und Linux kommt das auf älteren Grafikkarten vor, zum Beispiel auf einer GTX 1060. Schalte unter **Einstellungen → Labs** die **Unterstützung für ältere oder kleinere Grafikkarten** ein und verlängere den Song noch einmal. Lass den Schalter sonst aus: Auf anderen Karten können Songs damit stottern oder unverständlich klingen.

Bleibt der neue Teil trotzdem stumm oder nutzt du einen Mac, [melde das Problem](../report-problem/) mit Grafikkarte und App-Version.

## Ein Download schlägt fehl

Prüfe Internetverbindung und freien Speicher und starte den Download erneut. Er setzt dort fort, wo er aufgehört hat. Lehnt Hugging Face ab, brauchst du ein [Token](../../settings/models/#geschützte-modelle-laden).

## Das Mikrofon funktioniert nicht

Erlaube den Zugriff in den Systemeinstellungen:

- **macOS:** **Datenschutz & Sicherheit → Mikrofon**
- **Windows:** **Datenschutz und Sicherheit → Mikrofon**

Starte die App danach neu. Halte den Knopf mindestens fünf Sekunden gedrückt.

## Spuren lassen sich nicht trennen

- Unter **Einstellungen → Modelle → Engines** muss ab Version 0.6.0 **audio.cpp** installiert und aktuell sein. Das genügt für **HTDemucs** und **HTDemucs 6s**.
- Für eigene Einstellungen und MVSep Mega 53 brauchst du dort die [Laufzeit für Quelltrennung mit PyTorch](../../stems/separate/#wann-du-pytorch-brauchst).
- Diese Laufzeit braucht unter Windows und Linux **Python 3.12**. Starte die App nach der Installation von Python neu.
- Dauert das Trennen unter Windows oder Linux sehr lange? audio.cpp rechnet dort auf der CPU. Mit PyTorch geht es schneller.

## Das Handy findet den Rechner nicht

- Sind beide Geräte im selben WLAN? Gastnetze trennen Geräte oft voneinander.
- Erlaube Music Generator in der Firewall des Rechners.
- Hat der Rechner eine neue Adresse? Schalte den Handy-Zugriff aus und wieder ein.
- Meldet die App einen belegten Port, beende das andere Programm auf Port 8767 oder 8768.

## Ein Ordner ist nicht erreichbar

Schließe das Laufwerk an und starte die App neu. Auf dem Mac wählst du den Ordner bei Bedarf unter **Einstellungen → Bibliothek & Export** noch einmal aus.

## Protokolle finden und Hilfe bekommen

Am einfachsten geht es mit **Protokolle speichern** unter **Einstellungen → Problem melden**, siehe [Problem melden](../report-problem/#protokolle-speichern). Du bekommst alle Protokolle als ZIP-Datei.

Im [Datenordner](../../installation/update/#daten-sichern) liegt der Ordner `logs`:

| Datei | Inhalt |
| --- | --- |
| `desktop.log` | App allgemein |
| `ace-server.log` | Klangerzeugung mit ACE-Step, mit Gerät und Startschaltern |
| `stem-separation.log` | Trennen von Spuren |
| `export.log` | Export |

Findest du keine Lösung, erstellt dir **Einstellungen → Problem melden** eine fertige Vorlage für GitHub. Wie das geht, steht unter [Problem melden](../report-problem/). Protokolle können Ordnernamen und Songtexte enthalten. Sieh sie durch, bevor du sie anhängst.
