import threading, platform, hashlib, json, os, shutil, subprocess, sys, time, traceback
from pathlib import Path
import numpy as np
import soundfile as sf
import psutil

print(platform.platform(), platform.processor())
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
    print(label)
    def phases(pipe):
        for line in pipe:
            if "phase" in line:
                print(label, round(time.monotonic()-start,3),line.strip())

    start = time.monotonic()
    with subprocess.Popen(args,stdout=subprocess.PIPE,text=True) as p:
        reader = threading.Thread(target=phases,args=(p.stdout,))
        reader.start()
        report = 0
        process = psutil.Process(p.pid)
        peak = 0
        while p.poll() is None:
            try:
                mem = process.memory_info()
                if time.monotonic() - start >= report:
                    print(label, report, "s RSS MiB",round(mem.rss/2**20,1))
                    report += 15
                peak = max(peak, getattr(mem, "peak_wset", mem.rss))
            except psutil.NoSuchProcess:
                break
            if time.monotonic() - start > 1200:
                p.kill()
                raise TimeoutError()
            time.sleep(.025)
        reader.join()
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
    print("Begin",model,"logical processors",os.cpu_count())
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
    (folder/"align.json").write_text(json.dumps(dict(input="test.wav",first=0,frames=432003,source_rate=48000,target_frames=396903,output="aligned.wav")))
    runner("align",folder/"align.json")
    audio = sf.read("aligned.wav",dtype="float32")[0]
    sf.write("input.wav", np.tile(audio[:396900],(20,1)) if not six else audio[:396900],44100,subtype="FLOAT")
    job = dict(input="input.wav",first=0,frames=396900*(1 if six else 20),source_rate=44100,output=str(ref),weights=str(weights),roles=roles,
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
            if six:
                original = folder/"develop"
                original.mkdir()
                measure("Develop",Path("develop")/cli,"--task","sep","--family",family,"--model",folder,"--model-spec-override",runtime/"model_specs"/(family+".json"),
                        "--backend",backend,"--audio",work/"input.wav","--out-dir",original,"--log")
                for role in roles:
                    print(role, "max delta to develop", np.max(abs(sf.read(work/(role+".wav"))[0]-sf.read(original/(role+".wav"))[0])))
            for role in ["original"]+job["outputs"]:
                a = sf.read(out/(role+".wav"))[0]
                b = sf.read(ref/(role+".wav"))[0]
                assert np.isfinite(a).all() and (a.std(axis=0)>0).all() and (b.std(axis=0)>0).all()
                print(role, "AC SNR dB", round(10*np.log10(b.var()/(a-b).var()),2) if (a-b).var() else "identical")
        except Exception:
            failures.append((model,backend))
            traceback.print_exc()


failures = []
for six in [False, True]:
    try:
        compare(six)
    except Exception:
        failures.append(("reference",six))
        traceback.print_exc()
assert not failures, failures
