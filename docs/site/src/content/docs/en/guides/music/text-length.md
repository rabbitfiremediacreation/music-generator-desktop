---
title: Room for your texts
description: See how much description, style and lyrics a model accepts.
draft: true
sidebar:
  order: 2
  badge: "0.6.0"
---

Every model reads only a limited amount of text. The form shows how much room is left. What you see depends on the selected model:

| Model | What you see | What counts |
| --- | --- | --- |
| **ACE Music v1 Flash** | Characters left, 4,061 at most | Description, style and lyrics together |
| **YuE2**, **HeartMuLa**, **MuLaCover** and others | Share used in percent | Description, style and lyrics together |
| **Mimetic A0** | Tokens left, 128 at most | Description and style. The negative prompt has its own display |
| **Stable Audio 3** | A note about 256 tokens at most | Description and style. The model leaves out anything beyond that |
| **Text2midi** | A note about 512 tokens at most | Description and style. The model refuses longer texts |

Tokens are the pieces of words that the model reads. Details that the app adds itself count too. For **Mimetic A0** the app counts the tokens once the model is installed. Before that it only names the limit.

Where you see a percentage, accents, emoji and many scripts need more room than plain letters. That is why Flash can also show a percentage instead of characters, for example with Japanese texts.

**ACE-Step** has no display, because the app knows of no limit there.

## When the text is too long

From 90% on, the display says **Almost full**, and beyond the limit **Too long**. The generate button is then disabled, and a message next to it names the texts to shorten. The app never shortens anything itself.

- **Empty description:** The app inserts a random prompt when generating. The display already counts it.
- **Instrumental with Flash:** The lyrics do not count.
- **Your own song plan description:** It may have up to 2,048 characters. With **Use only this description**, the display can read **Room for song plan description and lyrics**. Those two texts then have the least room left.

## When you extend a song

If you extend a Flash song with vocals, the display also appears under **Extend**. The description of the original counts there too. If shortening the lyrics is not enough, click **Copy settings to the form** and shorten the description there.

If an older Flash song has more than 4,061 characters, **Retry** and **New ending** no longer work for it. Shorten its texts in the form as well.
