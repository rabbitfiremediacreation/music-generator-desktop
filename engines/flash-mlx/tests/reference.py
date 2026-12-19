"""Record what the official Python runtime computes, for `src/reference.rs`.

Run with the interpreter of an installed ACE Music 0.3.2 runtime:
    python -I tests/reference.py MODEL_FOLDER SESSION_FOLDER OUTPUT_FOLDER [LORA_FILE STRENGTH]

SESSION_FOLDER is a finished session of that runtime. No model output leaves this computer.
"""

import json
import os
from pathlib import Path
import sys

models, session, output = map(Path, sys.argv[1:4])
lora = dict(file=sys.argv[4], scale=float(sys.argv[5])) if len(sys.argv) > 4 else None
BITS = int(os.environ.get("ACEMUSIC_WEIGHT_BITS", 4))
os.environ["ACEMUSIC_WEIGHT_BITS"] = str(BITS)

import mlx.core as mx
import numpy as np

from acemusic.backend.mlx.audio_decoder import AceMusicFlashAudioDecoder
from acemusic.backend.mlx.dit import AceMusicFlashDiT
from acemusic.backend.mlx.lm_runtime import LoopLMRuntime
from acemusic.lm.conditions import Condition, format_condition

if lora:
    from acemusic.lora import configure

    configure(lora["file"], lora["scale"], "flash")

FRAMES = 251
STEPS = 3
checkpoint = next(session.glob("compute-*.npz"))
saved = json.loads(str(np.load(checkpoint)["metadata"]))
state, options = saved["state"], saved["options"]
arrays = {}

runtime = LoopLMRuntime(models / f"lm-mlx-{BITS}bit", None)
runtime.load_models(BITS)
cache = runtime.model.make_cache()
prefix, ids = state["prefix"], state["ids"][:3]
logits = runtime.model(mx.array([prefix]), cache=cache)[0, -1].astype(mx.float32)
rows = [logits]
for token in ids:
    rows.append(runtime.model(mx.array([[token]]), cache=cache)[0, -1].astype(mx.float32))
arrays["logits"] = mx.stack(rows)
mx.eval(arrays["logits"])
prompt_text = runtime.tokenizer.decode(prefix, skip_special_tokens=False)
runtime.model = runtime.target = runtime.music_stage = None
del cache
mx.clear_cache()

dit = AceMusicFlashDiT(models / "dit")
(caption, lyrics), _ = dit.conditions(state["condition"])
arrays["caption"], arrays["lyrics"] = caption.astype(mx.float32), lyrics.astype(mx.float32)
texts = format_condition(Condition(**state["condition"]))
music = state["music_tokens"][:FRAMES]
for name, sampler, scale in (
    ("latent", "midpoint", 1.0), ("latent_euler", "euler", 1.0), ("latent_ab3", "ab3", 1.0), ("latent_guided", "midpoint", 3.0),
):
    arrays[name], _ = dit.generate(
        music, state["condition"], mx.zeros((0, 128)), seed=options["seed"], redo=0, steps=STEPS, scale=scale,
        sampler=sampler, full_context=True,
    )
mx.eval(arrays)
text_ids = [dit.tokenizer(text)["input_ids"] for text in texts]
del dit
mx.clear_cache()

decoder = AceMusicFlashAudioDecoder(models / "decoder")
arrays["decoder_input"] = mx.array(np.load(checkpoint)["latent"][:FRAMES])
arrays["pcm"] = mx.array(np.asarray(decoder.decode(arrays["decoder_input"])))

mx.save_safetensors(str(output / "reference.safetensors"), arrays)
(output / "reference.json").write_text(
    json.dumps(
        {
            "options": options, "prompt": prompt_text, "prefix": prefix, "ids": ids, "plan": state["plan"],
            "score": state.get("abc"), "texts": texts, "text_ids": text_ids, "music": music, "steps": STEPS,
            "seed": options["seed"], "bits": BITS, "lora": lora,
        },
        ensure_ascii=False,
    )
)
print({name: value.shape for name, value in arrays.items()})
