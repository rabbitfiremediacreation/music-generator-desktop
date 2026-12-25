"""The texts of a song in the form the engine gives to the model."""


def caption_prompt(item, trigger, seconds):
    """Describe a song with the prompt template of the trainer, which the engine shares."""
    from acestep.training_v2.preprocess_prompt import build_simple_prompt

    return build_simple_prompt({
        "caption": item.caption, "custom_tag": trigger, "bpm": item.bpm, "keyscale": item.key, "duration": int(seconds),
    })


def lyric_prompt(item):
    return f"# Languages\n{item.language}\n\n# Lyric\n{item.lyrics}<|endoftext|>"
