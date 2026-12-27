---
title: Lyrics und Gesang
description: Songs mit eigenen Lyrics, automatischem Text oder als Instrumental erzeugen.
sidebar:
  order: 2
---

Klappe im Formular den Bereich **Lyrics** auf. Neben dem Titel steht, was gerade gilt:

| Anzeige | Ergebnis | So stellst du es ein |
| --- | --- | --- |
| **[Instrumental]** | Musik ohne Gesang (Voreinstellung) | **[instrumental]** unter dem Textfeld anklicken |
| **eigene Lyrics** | Das Modell singt deinen Text | Text eintippen oder einfügen |
| **[Automatisch]** | Das Modell schreibt den Text selbst | Würfel neben **Lyrics** anklicken |

## Eigenen Text gliedern

Mit Abschnittsmarken erkennt das Modell Strophe und Refrain. Klicke sie unter dem Textfeld an oder tippe sie ein:

```text
[verse]
Die Stadt schläft, die Schienen singen
Lichter ziehen am Fenster vorbei

[chorus]
Nachtzug, nimm mich mit
Bis der Morgen uns findet
```

Verfügbar sind `[intro]`, `[verse]`, `[pre-chorus]`, `[chorus]`, `[bridge]`, `[outro]` und `[instrumental]`. Der Knopf **[instrumental]** schaltet den ganzen Song auf Instrumental um.

## Sprache einstellen

Wähle unter **Sprache** die Sprache, in der gesungen wird. Voreingestellt ist Englisch, also stelle sie für deutsche Texte um. Zur Wahl stehen zehn Sprachen.

## Tipps

- Wie viel Text ein Modell annimmt, steht unter [Platz für deine Texte](../text-length/).
- Text und Länge müssen zusammenpassen. Zu viel Text für einen kurzen Song klingt gehetzt, oder Zeilen fallen weg.
- Ähnlich lange Zeilen lassen sich leichter singen.
- Beschreibe die Stimme unter **Stil**, zum Beispiel `warm female vocals`.

Hat das Modell den Text geschrieben, klickst du in der Bibliothek auf den Songtitel und dann auf **Lyrics des Modells zeigen**. Dort kannst du den Text auch als Datei speichern.

Nicht jedes Modell kann singen. Das Formular zeigt nur Felder, die das gewählte [Modell](../../settings/models/) unterstützt.
