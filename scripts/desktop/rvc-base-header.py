"""Write the safetensors header for the voice-free part of the audio.cpp RVC package.

The GGUF stores HuBERT and RMVPE as one block between the packaged voices. The app downloads
only that block and puts this header in front of it. Run it after changing the pinned package:

    python3 scripts/desktop/rvc-base-header.py rvc-f16.gguf models/rvc-base.header.json
"""

import hashlib
import json
import math
import struct
import sys

SCALARS = {0: "B", 1: "b", 2: "H", 3: "h", 4: "I", 5: "i", 6: "f", 7: "?", 10: "Q", 11: "q", 12: "d"}
STRING, ARRAY, F16 = 8, 9, 1
BYTE = 0
BASE_MODELS = ("support_hubert_base/", "support_rmvpe/")

# audio.cpp only opens the package when its four voice slots have these shapes. A user voice
# replaces them before anything reads their values, so they may point at any bytes.
VOICE_SLOT = {
    "dec.ups.0.weight": [512, 256, 16],
    "dec.ups.1.weight": [256, 128, 16],
    "dec.ups.2.weight": [128, 64, 4],
    "dec.ups.3.weight": [64, 32, 4],
    "emb_g.weight": [1, 256],
}


def scalar(file, kind):
    return struct.unpack(f"<{kind}", file.read(struct.calcsize(f"<{kind}")))[0]


def string(file):
    return file.read(scalar(file, "Q")).decode()


def value(file, kind):
    """Read one metadata value. Byte arrays hold whole packaged files and are skipped."""
    if kind == STRING:
        return string(file)
    if kind != ARRAY:
        return scalar(file, SCALARS[kind])
    element, count = scalar(file, "I"), scalar(file, "Q")
    if element == STRING:
        return [string(file) for _ in range(count)]
    if element == BYTE:
        file.seek(count, 1)
        return None
    kinds = f"<{count}{SCALARS[element]}"
    return struct.unpack(kinds, file.read(struct.calcsize(kinds)))


def base_tensors(file):
    """Return name, shape and absolute byte range of every HuBERT and RMVPE tensor."""
    if file.read(4) != b"GGUF":
        raise SystemExit("Not a GGUF file")
    scalar(file, "I")
    tensors, entries = scalar(file, "Q"), scalar(file, "Q")
    metadata = {}
    for _ in range(entries):
        key = string(file)
        metadata[key] = value(file, scalar(file, "I"))
    offsets = []
    for _ in range(tensors):
        string(file)
        for _ in range(scalar(file, "I")):
            scalar(file, "Q")
        offsets.append((scalar(file, "I"), scalar(file, "Q")))
    alignment = metadata.get("general.alignment", 32)
    data = math.ceil(file.tell() / alignment) * alignment
    shapes = iter(metadata["audiocpp.tensor_shapes"])
    for name, rank, (kind, offset) in zip(
        metadata["audiocpp.tensor_names"], metadata["audiocpp.tensor_ranks"], offsets
    ):
        shape = [next(shapes) for _ in range(rank)]
        if name.startswith(BASE_MODELS):
            if kind != F16:
                raise SystemExit(f"Unexpected type of {name}")
            yield name, shape, data + offset, data + offset + 2 * math.prod(shape)


def main(package, target):
    with open(package, "rb") as file:
        tensors = list(base_tensors(file))
        first = min(start for _, _, start, _ in tensors)
        end = max(stop for _, _, _, stop in tensors)
        file.seek(first)
        block = file.read(end - first)

    def entry(shape, start, stop):
        return {"dtype": "F16", "shape": shape, "data_offsets": [start, stop]}

    header = {name: entry(shape, start - first, stop - first) for name, shape, start, stop in tensors}
    header |= {f"voice_slot/{name}": entry(shape, 0, 2 * math.prod(shape)) for name, shape in VOICE_SLOT.items()}
    text = json.dumps(header, separators=(",", ":"), sort_keys=True).encode()
    text += b" " * (-len(text) % 8)
    with open(target, "wb") as file:
        file.write(text)
    model = struct.pack("<Q", len(text)) + text + block
    print(f"first {first}\nbytes {len(model)}\nsha256 {hashlib.sha256(model).hexdigest()}")


if __name__ == "__main__":
    main(*sys.argv[1:])
