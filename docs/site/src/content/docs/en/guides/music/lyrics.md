---
title: Lyrics and vocals
description: Create songs with your own lyrics, automatic lyrics or as an instrumental.
sidebar:
  order: 2
---

Open the **Lyrics** section in the form. The text next to its title shows the current mode:

| Display | Result | How to set it |
| --- | --- | --- |
| **[Instrumental]** | Music without vocals (default) | Click **[instrumental]** below the text field |
| **own lyrics** | The model sings your text | Type or paste your text |
| **[Automatic]** | The model writes the text itself | Click the dice next to **Lyrics** |

## Structure your text

Section tags tell the model what is a verse and what is a chorus. Click them below the text field or type them:

```text
[verse]
The city sleeps, the rails are singing
Lights are drifting past the glass

[chorus]
Night train, take me with you
Until the morning finds us
```

Available tags are `[intro]`, `[verse]`, `[pre-chorus]`, `[chorus]`, `[bridge]`, `[outro]` and `[instrumental]`. The **[instrumental]** button switches the whole song to instrumental.

## Set the language

Choose the language of the vocals under **Language**. English is the default, so change it for lyrics in other languages. Ten languages are available.

## Tips

- [Room for your texts](../text-length/) shows how much text a model accepts.
- Text and length have to match. Too much text in a short song sounds rushed, or lines go missing.
- Lines of similar length are easier to sing.
- Describe the voice under **Style**, for example `warm female vocals`.

If the model wrote the text, click the song title in the library and then **Show the lyrics the model wrote**. You can also save the text as a file there.

Not every model can sing. The form only shows fields the selected [model](../../settings/models/) supports.
