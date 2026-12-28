"""Record what the official language-model worker samples for one request, for `src/reference.rs`.

Run with the interpreter of an installed ACE Music 0.3.2 runtime:
    python -I tests/rounds.py MODEL_FOLDER BITS REQUEST.json OUTPUT.json

To reproduce the first music token regression, use the 8-bit model and song seed 1
(the music call uses seed 2). The music call for song seed 42 matches even without the fix.
    mkdir -p target
    python -I tests/rounds.py "$FLASH_MODELS" 8 tests/first-token.json target/rounds.json
    MACOSX_DEPLOYMENT_TARGET=26.2 MLX_RS_METAL_PATH="$PWD/target/macos26/metal" FLASH_ROUNDS=target/rounds.json \
        cargo test --locked --lib --target-dir target/macos26 drafter_rounds_match -- --ignored --nocapture
The build for macOS 26.2 needs its own target folder: Cargo does not compile MLX again when only
MACOSX_DEPLOYMENT_TARGET changes, and the test would run with the kernels of the older build.

REQUEST.json holds the options of one song as the service takes them. The stage
driver runs in this process, without a service or a session folder. The output lists every sampling
call: stage, seed, limit, prefix ids, the ids the stage had before, and the ids after the call.
No model output leaves this computer.
"""

import json
import os
from pathlib import Path
import sys

models, bits, request, output = Path(sys.argv[1]), int(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4])
os.environ["ACEMUSIC_WEIGHT_BITS"] = str(bits)

from acemusic.backend.mlx.lm import AceMusicFlashLoopLM
from acemusic.lm.stages import Cancel
from acemusic.options import validate_options

worker = AceMusicFlashLoopLM(models / f"lm-mlx-{bits}bit", models / "drafter")
calls = []
sample = worker.sample


def recorded(state, *, seed, limit, cancel, emit):
    """Run one sampling call and keep what went in and what came out."""
    call = dict(stage=state["stage"], seed=seed, limit=limit, prefix=list(state["prefix"]), history=list(state["ids"]))
    call["sampling"] = options["sampling"]
    result = sample(state, seed=seed, limit=limit, cancel=cancel, emit=emit)
    calls.append(call | dict(ids=list(state["ids"])))
    return result


worker.sample = recorded
options = json.loads(request.read_text())
options.setdefault("abc", options.pop("compose", True))
options = validate_options(options)
worker.run_stages({"options": options}, Cancel(output.with_suffix(".cancel")), lambda event, **values: None)
output.write_text(json.dumps(dict(bits=bits, calls=calls), ensure_ascii=False))
print([(call["stage"], len(call["ids"]) - len(call["history"])) for call in calls])
