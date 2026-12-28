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
    request = folder/"request.json"
    job = dict(input="test.wav",first=0,frames=432003,source_rate=48000,output=str(ref),weights=str(weights),roles=roles,
        outputs=roles+["instrumental","residual"]+["no_"+r for r in roles if r!="vocals"],quality="standard",overlap=.25,
        inference=dict(backend="cpu",segment=None,no_split=False,shifts=0,transition_power=None,num_workers=0))
    request.write_text(json.dumps(job))
    measure("PyTorch",sys.executable,"scripts/desktop/stems-runtime/runner.py","separate",request)
    for backend in ["cpu"]:
        try:
            print(model, backend)
            work = folder/backend
            work.mkdir()
            out = work/"project"
            out.mkdir()
            job["output"] = str(out)
            request.write_text(json.dumps(job))
            shutil.copyfile(ref/"original.wav",work/"input.wav")
            measure("Native",cli,"--task","sep","--family",family,"--model",folder,"--model-spec-override",runtime/"model_specs"/(family+".json"),
                    "--backend",backend,"--audio",work/"input.wav","--out-dir",work,"--log")
            runner("finish-native", request, work)
            run("node",".github/probe510/metrics.mjs",model,out,ref)
            for role in ["original"]+job["outputs"]:
                a = sf.read(out/(role+".wav"))[0]
                b = sf.read(ref/(role+".wav"))[0]
                assert np.isfinite(a).all() and (a.std(axis=0)>0).all() and (b.std(axis=0)>0).all()
                print(role, "AC SNR dB", round(10*np.log10(b.var()/(a-b).var()),2) if (a-b).var() else "identical")
        except Exception:
            failures.append((model,backend))
            traceback.print_exc()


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
    command = ["gdb","-q","--batch","-ex","set pagination off","-ex","set print thread-events off","-ex","run",
               "-ex","bt 25","-ex","info symbol $pc","-ex","thread apply all bt 12","--args",
               cli,"--task","sep","--family","htdemucs","--model","htdemucs","--model-spec-override",runtime/"model_specs/htdemucs.json",
               "--backend","vulkan","--audio",work/"input.wav","--out-dir",work,"--log"]
    try:
        with (work/"validation.log").open("w") as log:
            subprocess.run(command,stdout=log,stderr=subprocess.STDOUT,env=env,timeout=420)
    except subprocess.TimeoutExpired:
        print("Debugger timed out")
    lines = (work/"validation.log").read_text(errors="replace").splitlines()
    print("Diagnostic lines",len(lines))
    for line in lines[:90] + (["..."]+lines[max(90,len(lines)-180):] if len(lines)>90 else []):
        print(line[:1200])
    if not (work/"vocals.wav").exists():
        failures.append(str(work))
    else:
        print("Output",sf.info(work/"vocals.wav"))

failures = []
for six in [False, True]:
    try:
        compare(six)
    except Exception:
        failures.append(("reference",six))
        traceback.print_exc()
if os.name != "nt":
    mesa = next(Path("/usr/share/vulkan/icd.d").glob("lvp*.json"))
    debug("lavapipe",mesa,False)
    debug("lavapipe",mesa,True)
    swift = Path("/opt/google/chrome/vk_swiftshader_icd.json")
    if swift.is_file():
        debug("swiftshader",swift,True)
    else:
        print("SwiftShader not installed")
assert not failures, failures
