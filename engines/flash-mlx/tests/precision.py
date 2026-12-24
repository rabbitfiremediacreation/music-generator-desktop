"""Check the DiT precisions and Low VRAM with the real model. Needs the GPU for every run.

    cargo build --release --locked
    python3 -I tests/precision.py plan    --work WORK
    python3 -I tests/precision.py run     --work WORK --models MODEL_FOLDER [--baseline PROGRAM] [--only NAME ...]
    python3 -I tests/precision.py report  --work WORK
    python3 -I tests/precision.py listen  --work WORK --folder FOLDER

`run` works through the plan one song at a time. Ctrl-C ends it at once; finished runs are kept and
skipped the next time, unless the engine, the models or the request changed since. PROGRAM is the
engine built from the state to compare with, for bit equality. `report` fails unless every run is
there, comes from the same build and models, and turned out as expected. `plan`, `report` and `listen` only read what the runs left and use no GPU. The model files are only
read. Songs and measurements stay in WORK, and no lyrics are printed.
"""

import argparse
from array import array
import functools
import hashlib
import http.client
import itertools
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
ENDED = {"complete", "failed", "stopped"}
SECONDS_PER_RUN = 20 * 60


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


def request(song):
    return json.loads((HERE / "precision" / f"{song}.json").read_text())


def build(program):
    """Checksum of an engine with the kernels beside it."""
    checksum = hashlib.sha256()
    for path in [program, *sorted(program.parent.glob("*.metallib"))]:
        checksum.update(path.read_bytes())
    return checksum.hexdigest()


def checksum(path):
    """Checksum of a file of any size."""
    content = hashlib.sha256()
    with path.open("rb") as file:
        while block := file.read(1 << 20):
            content.update(block)
    return content.hexdigest()


@functools.lru_cache(maxsize=None)
def revision(models):
    """Checksum of the model files, wherever the folder is and without a trace of its path. Hidden
    files are none of the engine's. Read once per call of this script, it takes some seconds."""
    files = [Path(folder, name) for folder, _, names in os.walk(models, followlinks=True) for name in names]
    listed = sorted((path.relative_to(models).as_posix(), checksum(path)) for path in files if not path.name.startswith("."))
    if not listed:
        raise SystemExit("The model folder has no files")
    return hashlib.sha256(json.dumps(listed).encode()).hexdigest()


def inputs(name, options):
    """Everything that decides what a run computes, to tell whether a finished one still counts."""
    song, precision, low_vram, kind = plan()[name]
    program = options.baseline if kind == "baseline" else options.program
    return {
        "kind": kind,
        "build": build(program),
        "models": revision(options.models),
        "bits": options.bits,
        "dit_precision": precision,
        "low_vram": low_vram,
        "request": request(song),
    }


def facts(folder):
    """What a run noted, or nothing if it did not finish or its results are gone."""
    results = ("facts.json", "song.wav", "out/versions/*/session.json", "out/versions/*/timeline.bin")
    complete = all(any(folder.glob(result)) for result in results)
    return json.loads((folder / "facts.json").read_text()) if complete else {}


class Service:
    """The engine as the app starts it, inside `time` for the most memory it ever held."""

    def __init__(self, program, arguments, folder):
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            self.port = probe.getsockname()[1]
        self.deadline = time.monotonic() + SECONDS_PER_RUN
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

    def wait(self, path, reached):
        """Ask until `reached` accepts the answer. The service needs a moment before it answers at
        all. A song or an engine that has ended does not change any more, so that is a failure."""
        while time.monotonic() < self.deadline:
            if self.process.poll() is not None:
                raise SystemExit(f"The engine ended, see {self.log}")
            try:
                answer = self.ask("GET", path)
            except ConnectionRefusedError:
                answer = {}
            if answer and reached(answer):
                return answer
            state = answer.get("status") or answer.get("readiness")
            if state in ENDED:
                raise SystemExit(f"{path} is already {state}")
            time.sleep(0.2)
        raise SystemExit(f"The run took longer than {SECONDS_PER_RUN / 60:.0f} minutes")

    def wait_cold(self):
        """Wait until no models are in memory and return what the service tells about itself."""
        return self.wait("/api/info", lambda info: info["readiness"] == "cold")

    def wait_status(self, song, status):
        self.wait(song, lambda answer: answer["status"] == status)

    def pause_while_rendering(self, song):
        """Pause after the first window of audio, let the models go and go on."""

        def has_audio(page):
            return page["status"] not in ENDED and any(event["event"] == "audio" for event in page["events"])

        self.wait(f"{song}/events?since=0", has_audio)
        self.ask("POST", f"{song}/pause")
        self.wait_status(song, "paused")
        self.wait_cold()
        self.ask("POST", f"{song}/resume")

    def peak(self):
        """Bytes, known once the process has ended."""
        return int(re.search(r"(\d+)\s+peak memory footprint", self.log.read_text(errors="replace"))[1])


def run(name, options):
    """Make one song in a folder of its own that takes its final name only when it is complete."""
    song, precision, low_vram, kind = plan()[name]
    folder, partial = options.work / name, options.work / f"{name}.partial"
    wanted = inputs(name, options)
    if facts(folder).get("inputs") == wanted:
        return print(f"{name}: done")
    shutil.rmtree(partial, ignore_errors=True)
    partial.mkdir(parents=True)
    arguments = ["--models", options.models, "--bits", options.bits]
    if kind != "baseline":
        arguments += ["--dit-precision", precision, "--low-vram", str(low_vram).lower()]
    program = options.baseline if kind == "baseline" else options.program
    started = time.monotonic()
    with Service(program, arguments, partial) as service:
        info = service.wait_cold()
        path = f"/api/sessions/{service.ask('POST', '/api/sessions', request(song))['id']}"
        if kind == "paused":
            service.pause_while_rendering(path)
        service.wait_status(path, "complete")
        (partial / "song.wav").write_bytes(service.ask("GET", f"{path}/wav"))
    seconds, peak = round(time.monotonic() - started, 1), service.peak()
    noted = {"inputs": wanted, "info": info, "seconds": seconds, "peak": peak}
    (partial / "facts.json").write_text(json.dumps(noted, indent=2))
    shutil.rmtree(folder, ignore_errors=True)
    partial.rename(folder)
    print(f"{name}: about {seconds:.0f} s, peak {peak / 1e9:.1f} GB", flush=True)


class Result:
    """What a finished run left behind."""

    def __init__(self, folder):
        [session] = (folder / "out/versions").iterdir()
        self.facts = facts(folder)
        self.music = json.loads((session / "session.json").read_text())["state"]["music"]
        self.wav = hashlib.sha256((folder / "song.wav").read_bytes()).hexdigest()
        stored = (session / "timeline.bin").read_bytes()
        count = int.from_bytes(stored[16:24], "little")
        self.latents = array("f", stored[24:24 + 4 * count])

    def difference(self, other):
        """Size of the difference between the latents, relative to those of `other`."""
        assert len(self.latents) == len(other.latents), "The same tokens have to give the same length"
        distance = sum((a - b) ** 2 for a, b in zip(self.latents, other.latents))
        size = sum(b * b for b in other.latents)
        return math.sqrt(distance / size) if size else math.inf


def mismatches(results):
    """Runs that cannot be compared: from other builds, models or requests than the rest, or by an
    engine that reports another precision or Low VRAM than the run asked for."""
    noted = {name: result.facts["inputs"] for name, result in results.items()}
    builds = {kind: {noted[name]["build"] for name in noted if (plan()[name][3] == "baseline") == kind} for kind in (True, False)}
    if len(builds[False]) > 1:
        yield "The runs come from different builds of the engine"
    if builds[True] & builds[False]:
        yield "The baseline is the same build as the engine it is compared with"
    if len({(each["models"], each["bits"]) for each in noted.values()}) > 1:
        yield "The runs used different models"
    for name, result in results.items():
        song, precision, low_vram, kind = plan()[name]
        info = result.facts["info"]
        if noted[name]["kind"] != kind:
            yield f"{name}: this is a run of the kind {noted[name]['kind']}"
        if noted[name]["request"] != request(song):
            yield f"{name}: the request changed since"
        reported = info.get("dit_precision"), info.get("low_vram")
        # The state to compare with is from before the settings and reports neither.
        if reported != ((None, None) if kind == "baseline" else (precision, low_vram)):
            yield f"{name}: the engine reported {reported}"
        if info["flash_precision"] != f"{noted[name]['bits']}-bit":
            yield f"{name}: the language model ran with {info['flash_precision']}"


def deviations(name, results):
    """Compare a run with the one it belongs to: a line to print and what is wrong with it."""
    song, precision, low_vram, kind = plan()[name]
    result = results[name]
    line, wrong = f"{name}: about {result.facts['seconds']:.0f} s, peak {result.facts['peak'] / 1e9:.2f} GB", []
    reference = f"{song}.{precision}" if low_vram else f"{song}.BF16"
    if name == reference or reference not in results:
        return line, wrong
    expected = results[reference]
    if result.music != expected.music:
        return f"{line}, other tokens than {reference}", [f"{name}: other tokens than {reference}"]
    difference = result.difference(expected)
    line += f", latents differ from {reference} by {difference:.2%}"
    if not math.isfinite(difference):
        wrong.append(f"{name}: no usable difference to {reference}")
    if (low_vram or kind == "baseline") and (result.wav, result.latents) != (expected.wav, expected.latents):
        wrong.append(f"{name}: not identical to {reference}")
    return line, wrong


def same_precisions(results):
    """Precisions that make no difference to a song: then the engine did not apply them."""
    for song in (FIRST, SECOND):
        present = [name for name in (f"{song}.{precision}" for precision in PRECISIONS) if name in results]
        for one, other in itertools.combinations(present, 2):
            if results[one].latents == results[other].latents:
                yield f"{one} and {other} have identical latents"
            if results[one].wav == results[other].wav:
                yield f"{one} and {other} have identical audio"


def report(options):
    """Print every run and fail if one is missing, does not fit the others or is not as expected."""
    results = {name: Result(options.work / name) for name in plan() if facts(options.work / name)}
    problems = [f"{name}: missing" for name in plan() if name not in results]
    problems += mismatches(results)
    problems += [f"{name}: latents are not finite" for name, result in results.items() if not all(map(math.isfinite, result.latents))]
    for models, bits in sorted({(noted["models"], noted["bits"]) for noted in (result.facts["inputs"] for result in results.values())}):
        print(f"Model files {models[:12]}, language model with {bits}-bit")
    for name in results:
        line, wrong = deviations(name, results)
        print(line)
        problems += wrong
    problems += same_precisions(results)
    if problems:
        raise SystemExit("\nFAILED\n" + "\n".join(problems))
    print("\nEvery run is there and as expected.")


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
        return report(options)
    if options.step == "listen":
        return listen(options)
    for name in options.only or plan():
        if options.step == "plan":
            print(f"{name}: {'done' if facts(options.work / name) else 'open'}")
        elif plan()[name][3] == "baseline" and not options.baseline:
            print(f"{name}: skipped, it needs --baseline")
        else:
            run(name, options)


if __name__ == "__main__":
    main()
