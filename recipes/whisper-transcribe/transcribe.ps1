& uv venv --allow-existing .yonder-whisper --python 3.12; if ($LASTEXITCODE) { exit $LASTEXITCODE }
# faster-whisper passes an argument newer PyAV releases dropped.
$pkgs = @('faster-whisper', 'av>=14,<15')
if ($env:YONDER_OPT_GPU -eq 'true') { $pkgs += 'nvidia-cublas-cu12', 'nvidia-cudnn-cu12' }
& uv pip install --python .yonder-whisper --only-binary av @pkgs; if ($LASTEXITCODE) { exit $LASTEXITCODE }
$py = @'
import glob, os, sys
from faster_whisper import WhisperModel
device = "cuda" if os.environ.get("YONDER_OPT_GPU") == "true" else "cpu"
model = WhisperModel(os.environ["YONDER_OPT_MODEL"], device=device, compute_type="float16" if device == "cuda" else "int8")
lang = os.environ.get("YONDER_OPT_LANGUAGE") or None
os.makedirs("transcripts", exist_ok=True)
files = [f for p in os.environ["YONDER_OPT_FILES"].splitlines() if p.strip() for f in glob.glob(p.strip(), recursive=True)]
if not files: sys.exit("no files match")
def ts(t): h, r = divmod(t, 3600); m, s = divmod(r, 60); return f"{int(h):02}:{int(m):02}:{s:06.3f}".replace(".", ",")
for f in files:
    print("> " + f, flush=True)
    segments, info = model.transcribe(f, language=lang, vad_filter=True)
    base = os.path.join("transcripts", os.path.splitext(os.path.basename(f))[0])
    with open(base + ".txt", "w", encoding="utf-8") as txt, open(base + ".srt", "w", encoding="utf-8") as srt:
        for i, s in enumerate(segments, 1):
            txt.write(s.text.strip() + "\n")
            srt.write(f"{i}\n{ts(s.start)} --> {ts(s.end)}\n{s.text.strip()}\n\n")
    print(f"  {info.language}, {info.duration:.0f} s -> {base}.txt, .srt", flush=True)
'@
Set-Content -Path .yonder-whisper\transcribe.py -Value $py -Encoding UTF8
# Through uv: some antivirus tools block an environment's own python.exe.
& uv run --no-project --python .yonder-whisper python .yonder-whisper\transcribe.py
exit $LASTEXITCODE
