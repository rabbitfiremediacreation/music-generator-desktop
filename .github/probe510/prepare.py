import hashlib, json, subprocess, zipfile
from pathlib import Path
def download(url, sha, dest):
    subprocess.run(["curl.exe","-fsSL","--retry","3","-o",dest+".zip",url],check=True)
    assert hashlib.sha256(Path(dest+".zip").read_bytes()).hexdigest()==sha
    with zipfile.ZipFile(dest+".zip") as z:
        z.extractall(dest)

download("https://github.com/rabbitfiremediacreation/music-generator-desktop/releases/download/develop-1031/Music-Generator-Engine-audio-cpp-0.6.0-windows-x64.zip","d6bd53508d58501b6417b042327efa09ed1ccb5a842cfe14366b23c52bc683cc","develop")
sdk=json.loads(Path("models/audio-cpp-runtime.json").read_text())["windows_x64_vulkan"]
download(sdk["url"],sdk["sha256"],"sdk")
