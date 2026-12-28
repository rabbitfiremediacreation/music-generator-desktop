import hashlib, json, os, shutil, subprocess, sys, time, traceback
from pathlib import Path
import numpy as np
import soundfile as sf
import psutil

runtime = Path("engine/providers/audio.cpp")
cli = runtime / ("audiocpp_cli.exe" if os.name == "nt" else "audiocpp_cli")
pin = json.loads(Path("models/audio-cpp-runtime.json").read_text())
for spec in pin["model_specs"]:
    if "htdemucs" in spec["path"]:
        data = (runtime / spec["path"]).read_bytes()
        assert len(data) == spec["bytes"] and hashlib.sha256(data).hexdigest() == spec["sha256"]
        print("Verified", spec["path"], spec["sha256"])
print("Input SHA-256", hashlib.sha256(Path("test.wav").read_bytes()).hexdigest())

def run(*args):
    subprocess.run(args, check=True)

def runner(*args):
    run(sys.executable, "scripts/desktop/stems-runtime/runner.py", *args)

def measure(label,*args):
    start = time.monotonic()
    with subprocess.Popen(args) as p:
        process = psutil.Process(p.pid)
        peak = 0
        while p.poll() is None:
            try:
                mem = process.memory_info()
                peak = max(peak, getattr(mem, "peak_wset", mem.rss))
            except psutil.NoSuchProcess:
                break
            if time.monotonic() - start > 720:
                p.kill()
                raise TimeoutError()
            time.sleep(.025)
        print(f"{label} elapsed {time.monotonic()-start:.3f}s, peak RSS {peak/2**20:.1f} MiB, status {p.wait()}")
        assert p.returncode == 0

def compare(six):
    if six:
        model, family, repo = "htdemucs-6s", "htdemucs_6stems", "HTDemucs-6s"
        revision = "3c5ee475be622df764938de97e4281a7b07ffa58"
        sig, size, digest = "5c90dfd2", 54885744, "d2a1745f0744721f6b8ca5bf469b67c651ea5ed1b52998cab033b2158609d411"
    else:
        model, family, repo = "htdemucs", "htdemucs", "HTDemucs"
        revision = "cbc8a9b1a87023b7fd74e7b3412e6321c0eab003"
        sig, size, digest = "955717e8", 84025440, "d9fa14133cfcc034a6758923bb3a8ca9f8dfd0b582134643bbf83f72c17576dd"
    folder = Path(model)
    sub = folder / sig
    sub.mkdir(parents=True)
    file = sig + ".safetensors"
    weights = sub / "model.safetensors"
    run("curl", "-fsSL", "--retry", "3", "-o", weights, f"https://huggingface.co/adefossez/{repo}/resolve/{revision}/{file}")
    assert weights.stat().st_size == size and hashlib.sha256(weights.read_bytes()).hexdigest() == digest
    print("Verified", model, digest)
    with weights.open("rb") as f:
        meta = json.loads(f.read(int.from_bytes(f.read(8),"little")))["__metadata__"]
    kwargs = json.loads(meta["kwargs"])
    kwargs["segment"] = 7.8
    roles = ["drums","bass","other","vocals"] + (["guitar","piano"] if six else [])
    assert kwargs["sources"] == roles
    (folder/"manifest.json").write_text(json.dumps(dict(model_type="demucs_single",name=family,model=dict(signature=sig,output_dir=sig))))
    (sub/"config.json").write_text(json.dumps(dict(model_type="demucs",class_name="HTDemucs",signature=sig,checkpoint_file=file,
        sources=roles,samplerate=44100,audio_channels=2,segment=7.8,args=[],kwargs=kwargs)))
    ref = folder/"reference"
    ref.mkdir()
    audio, _ = sf.read("test.wav", frames=12000)
    audio = audio[np.arange(11025)*160//147]
    sf.write(ref/"original.wav", audio, 44100, subtype="FLOAT")


def debug(driver, icd, short):
    work = Path(driver + ("-short" if short else "-full"))
    work.mkdir()
    print("DIAGNOSTIC",work,icd)
    env = dict(os.environ, VK_DRIVER_FILES=str(icd), GGML_VK_VISIBLE_DEVICES="0", GGML_VK_ALLOW_SYSMEM_FALLBACK="1",
               VK_INSTANCE_LAYERS="VK_LAYER_KHRONOS_validation", DEBUGINFOD_URLS="")
    info = subprocess.run(["vulkaninfo","--summary"],env=env,capture_output=True,text=True)
    print(info.stdout[-1200:],info.stderr[-500:])
    if "deviceName" not in info.stdout:
        print("Driver unavailable")
        return
    ref = Path("htdemucs/reference/original.wav")
    if short:
        sf.write(work/"input.wav",sf.read(ref,frames=11025)[0],44100,subtype="FLOAT")
    else:
        shutil.copyfile(ref,work/"input.wav")
    command = ["gdb","-q","--batch","-ex","set pagination off","-ex","set print thread-events off","-ex","-x",".github/probe510/trace.gdb",
               "-ex","bt 25","-ex","info symbol $pc","-ex","thread 1","-ex","bt 16","--args",
               cli,"--task","sep","--family","htdemucs","--model","htdemucs","--model-spec-override",runtime/"model_specs/htdemucs.json",
               "--backend","vulkan","--audio",work/"input.wav","--out-dir",work,"--log"]
    try:
        with (work/"validation.log").open("w") as log:
            subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,env=env,timeout=420)
    except subprocess.TimeoutExpired:
        print("Debugger timed out")
    lines = (work/"validation.log").read_text(errors="replace").splitlines()
    print("Diagnostic lines",len(lines))
    for line in lines:
        print(line[:1200])
    if not (work/"vocals.wav").exists():
        failures.append(str(work))
    else:
        print("Output",sf.info(work/"vocals.wav"))

failures = []
compare(False)
mesa = next(Path("/usr/share/vulkan/icd.d").glob("lvp*.json"))
debug("lavapipe",mesa,True)
assert not failures, failures
