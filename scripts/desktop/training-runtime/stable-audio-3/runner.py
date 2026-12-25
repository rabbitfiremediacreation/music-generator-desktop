"""Train a Stable Audio 3 Small Music LoRA from a request file and report the progress as JSON lines."""

import sys
from pathlib import Path

# Isolated Python excludes the script directory. The folder `common` lies next to it.
sys.path[:0] = map(str, Path(__file__).resolve().parents[:2])

from common import cli, songs  # noqa: E402
from common.checkpoints import Checkpoints  # noqa: E402
from common.events import report  # noqa: E402
from common.stopwatch import Stopwatch  # noqa: E402


def train(request):
    import training
    import upstream
    from common.memory import peak_footprint
    from latent_cache import Cache, Encoder
    from prompts import prompt

    watch = Stopwatch()
    keys = songs.identify(request, upstream.RELEASE, lambda item: prompt(item, request.trigger))
    checkpoints = Checkpoints(request.work)
    checkpoints.bind(upstream.RELEASE, keys, request.options)
    upstream.connect()
    upstream.read_weights_from(request.base)
    watch.lap("prepare")

    import mlx.core as mx

    cache = Cache(request.work / "cache", keys)
    songs.fill(cache, request.items, keys, lambda: Encoder(request.trigger))
    mx.clear_cache()
    watch.lap("cache")

    training.run(request, cache.longest(), checkpoints)
    watch.lap("train")

    adapter = checkpoints.publish(request.options.steps, request.output)
    report("result", **adapter, peak_memory_bytes=peak_footprint(), seconds=watch.seconds)


def probe():
    """Check that the runtime is complete and has an accelerator."""
    import upstream

    upstream.connect()
    for name in ("lora_train_mlx", "pre_encode_mlx"):
        upstream.module(name)

    from importlib.metadata import version

    report("probe", base=upstream.RELEASE["revision"], device="metal", versions={"mlx": version("mlx")})


if __name__ == "__main__":
    cli.main(train, probe)
