# Hörtest der ersten trainierten LoRAs

Frank hat am 25. Dezember 2026 die Hörproben von ACE-Step 1.5 SFT (#329) und Stable Audio 3 Small Music (#330) verglichen, jeweils A ohne und B mit LoRA bei Stärke 1. Beide LoRAs wurden mit künstlichen Clips trainiert, die alle denselben auffälligen Chiptune-Klang haben.

| Nr. | Modell | Prompt | Urteil mit LoRA |
| --- | --- | --- | --- |
| 1 | ACE-Step | nah am Training, mit Triggerwort | Chiptune, teilweise hart links und rechts wie in der Vorlage |
| 2 | ACE-Step | Jazzballade mit Triggerwort | Chiptune |
| 3 | ACE-Step | Jazzballade ohne Triggerwort | Chiptune |
| 4 | ACE-Step | wie 1, mit Songplan des Sprachmodells | dem Original ähnlich, aber Chiptune |
| 5 | Stable Audio 3 | nah am Training, mit Triggerwort | hat geklappt |
| 6 | Stable Audio 3 | langsame Hymne mit Triggerwort | Chiptune-Hymne, passend |
| 7 | Stable Audio 3 | Jazz ohne Triggerwort | Chiptune |

## Was daraus folgt

- **Das Training wirkt hörbar.** Beide Modelle übernehmen den Klang der Trainingsclips, auch bei fremden Prompts.
- **Das Triggerwort schaltet den Klang nicht.** Er kommt auch ohne das Wort (3 und 7). Die Oberfläche darf deshalb nicht versprechen, dass der Stil nur mit Triggerwort erscheint. Ein- und ausgeschaltet wird er über die Auswahl der LoRA, dosiert über ihre Stärke.
- **Noch offen:** Wie gut das mit echter, abwechslungsreicher Musik klingt, ab wann eine LoRA überangepasst ist und welche Stärke sich als Vorgabe eignet. Alle Clips waren künstlich und sehr gleichförmig.
