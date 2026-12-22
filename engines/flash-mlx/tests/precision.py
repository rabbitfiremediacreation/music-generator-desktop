"""Check the DiT precisions and Low VRAM with the real model. Needs the GPU for every run.

    cargo build --release --locked
    python3 -I tests/precision.py plan    --work WORK
    python3 -I tests/precision.py run     --work WORK --models MODEL_FOLDER [--baseline PROGRAM] [--only NAME ...]
    python3 -I tests/precision.py report  --work WORK
    python3 -I tests/precision.py listen  --work WORK --folder FOLDER

`run` works through the plan one song at a time. Ctrl-C ends it at once; finished runs are kept and
skipped the next time. PROGRAM is the engine built from the state to compare with, for bit equality.
`plan`, `report` and `listen` only read what the runs left and use no GPU. The model files are only
read. Songs and measurements stay in WORK, and no lyrics are printed.
"""

import argparse
from array import array
import hashlib
import http.client
import json
import math
import os
from pathlib import Path
import re
import shutil
import signal
import socket
import subprocess
import time

HERE = Path(__file__).resolve().parent
PROGRAM = HERE.parent / "target/release/flash-mlx"
FIRST, SECOND = (path.stem for path in sorted((HERE / "precision").glob("*.json")))
PRECISIONS = {"BF16": "A", "8-bit": "B", "4-bit": "C"}
LATENT_WIDTH, FRAME_RATE = 128, 25


def plan():
    """Every run as name -> (song, precision, low_vram, kind), the most telling ones first."""
    runs = {f"{FIRST}.baseline": (FIRST, "BF16", False, "baseline")}
    for low_vram in (False, True):
        for precision in PRECISIONS:
            suffix = ".low-vram" if low_vram else ""
            runs[f"{FIRST}.{precision}{suffix}"] = (FIRST, precision, low_vram, "song")
    runs[f"{FIRST}.BF16.low-vram.paused"] = (FIRST, "BF16", True, "paused")
    runs |= {f"{SECOND}.{precision}": (SECOND, precision, False, "song") for precision in PRECISIONS}
    return runs


class Service:
    """The engine as the app starts it, inside `time` for the most memory it ever held."""

    def __init__(self, program, arguments, folder):
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            self.port = probe.getsockname()[1]
        self.log = folder / "time.log"
        command = ["/usr/bin/time", "-l", program, "serve", "--port", self.port, "--out", folder / "out", *arguments]
        with self.log.open("wb") as log:
            self.process = subprocess.Popen([str(part) for part in command], stdout=log, stderr=log, start_new_session=True)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        try:
            self.ask("POST", "/api/shutdown")
            self.process.wait(20)
        except (OSError, subprocess.TimeoutExpired):
            os.killpg(self.process.pid, signal.SIGKILL)
            self.process.wait()

    def ask(self, method, path, body=None):
        connection = http.client.HTTPConnection("127.0.0.1", self.port, timeout=60)
        try:
            connection.request(method, path, json.dumps(body or {}))
            response = connection.getresponse()
            content = response.read()
        finally:
            connection.close()
        if response.status != 200:
            raise SystemExit(f"{path} answered {response.status}")
        return content if path.endswith("/wav") else json.loads(content)

    def wait(self, path, field, wanted):
        """Poll until `field` is `wanted`. The service needs a moment before it answers at all."""
        while True:
            if self.process.poll() is not None:
                raise SystemExit(f"The engine ended, see {self.log}")
            try:
                value = self.ask("GET", path)[field]
            except ConnectionRefusedError:
                value = None
            if value == wanted:
                return
            if value == "failed":
                raise SystemExit("The engine reports a failure")
            time.sleep(0.2)

    def pause_while_rendering(self, song):
        """Pause after the first window of audio, let the models go and go on."""
        while not any(event["event"] == "audio" for event in self.ask("GET", f"{song}/events?since=0")["events"]):
            time.sleep(0.2)
        self.ask("POST", f"{song}/pause")
        self.wait(song, "status", "paused")
        self.wait("/api/info", "readiness", "cold")
        self.ask("POST", f"{song}/resume")

    def peak(self):
        """Bytes, known once the process has ended."""
        return int(re.search(r"(\d+)\s+peak memory footprint", self.log.read_text(errors="replace"))[1])


def run(name, options):
    """Make one song in a folder of its own that takes its final name only when it is complete."""
    song, precision, low_vram, kind = plan()[name]
    folder, partial = options.work / name, options.work / f"{name}.partial"
    shutil.rmtree(partial, ignore_errors=True)
    partial.mkdir(parents=True)
    arguments = ["--models", options.models, "--bits", options.bits]
    if kind != "baseline":
        arguments += ["--dit-precision", precision, "--low-vram", str(low_vram).lower()]
    program = options.baseline if kind == "baseline" else options.program
    started = time.monotonic()
    with Service(program, arguments, partial) as service:
        service.wait("/api/info", "readiness", "cold")
        request = json.loads((HERE / "precision" / f"{song}.json").read_text())
        path = f"/api/sessions/{service.ask('POST', '/api/sessions', request)['id']}"
        if kind == "paused":
            service.pause_while_rendering(path)
        service.wait(path, "status", "complete")
        (partial / "song.wav").write_bytes(service.ask("GET", f"{path}/wav"))
    facts = {"seconds": round(time.monotonic() - started, 1), "peak": service.peak()}
    (partial / "facts.json").write_text(json.dumps(facts))
    partial.rename(folder)
    print(f"{name}: about {facts['seconds']:.0f} s, peak {facts['peak'] / 1e9:.1f} GB", flush=True)


class Result:
    """What a finished run left behind."""

    def __init__(self, folder):
        [session] = (folder / "out/versions").iterdir()
        self.facts = json.loads((folder / "facts.json").read_text())
        self.music = json.loads((session / "session.json").read_text())["state"]["music"]
        self.wav = hashlib.sha256((folder / "song.wav").read_bytes()).hexdigest()
        stored = (session / "timeline.bin").read_bytes()
        count = int.from_bytes(stored[16:24], "little")
        self.latents = array("f", stored[24:24 + 4 * count])

    def difference(self, other):
        """Size of the difference between the latents, relative to those of `other`."""
        assert len(self.latents) == len(other.latents), "The same tokens have to give the same length"
        distance = sum((a - b) ** 2 for a, b in zip(self.latents, other.latents))
        return math.sqrt(distance / sum(b * b for b in other.latents))


def report(options):
    """Compare what is there. A run that has to equal another one and does not is a failure."""
    results = {name: Result(options.work / name) for name in plan() if (options.work / name).is_dir()}
    failed = False
    for name, result in results.items():
        song, precision, low_vram, kind = plan()[name]
        reference = f"{song}.{precision}" if low_vram else f"{song}.BF16"
        line = f"{name}: about {result.facts['seconds']:.0f} s, peak {result.facts['peak'] / 1e9:.2f} GB"
        if name != reference and reference in results:
            expected = results[reference]
            same_tokens = result.music == expected.music
            line += f", tokens {'equal' if same_tokens else 'DIFFERENT'}"
            failed |= not same_tokens
            if same_tokens:
                line += f", latents differ by {result.difference(expected):.2%}"
            if low_vram or kind == "baseline":
                same = result.wav == expected.wav and result.latents == expected.latents
                line += f", {'identical to' if same else 'NOT IDENTICAL to'} {reference}"
                failed |= not same
        print(line)
    missing = [name for name in plan() if name not in results]
    if missing:
        print("Missing:", ", ".join(missing))
    raise SystemExit(1 if failed else 0)


def listen(options):
    """Copy the songs of the listening test under the names `ab-bundle.py` expects."""
    options.folder.mkdir(parents=True, exist_ok=True)
    for name, (song, precision, low_vram, kind) in plan().items():
        if kind == "song" and not low_vram:
            target = options.folder / f"{song}-{PRECISIONS[precision]}-{precision.replace('-', '')}.wav"
            shutil.copyfile(options.work / name / "song.wav", target)
            print(target)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("step", choices=["plan", "run", "report", "listen"])
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--models", type=Path)
    parser.add_argument("--bits", default="8", choices=["4", "8"], help="language model, drafter and text encoders")
    parser.add_argument("--program", type=Path, default=PROGRAM)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--only", nargs="+", choices=list(plan()), metavar="NAME")
    parser.add_argument("--folder", type=Path)
    options = parser.parse_args()
    if options.step == "report":
        report(options)
    if options.step == "listen":
        return listen(options)
    for name in options.only or plan():
        done = (options.work / name).is_dir()
        if options.step == "plan":
            print(f"{name}: {'done' if done else 'open'}")
        elif plan()[name][3] == "baseline" and not options.baseline:
            print(f"{name}: skipped, it needs --baseline")
        elif not done:
            run(name, options)


if __name__ == "__main__":
    main()
