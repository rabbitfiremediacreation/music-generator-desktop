"""The text of a clip in the form the app sends to the model when it generates music."""


def prompt(item, trigger):
    """Describe a clip like `stable_audio_text` in model_conditioning.rs, including the replaced pipe.

    Lyrics and language are left out because the model is instrumental.
    """
    parts = [trigger, item.caption.strip(), item.bpm and f"{item.bpm} BPM", item.key]
    description = ", ".join(part for part in parts if part).replace("|", ",")
    return f"TrackType: Music, VocalType: Instrumental, {description}"
