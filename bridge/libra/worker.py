"""Private UTF-8 JSON-lines protocol for the Windows Libra synthesis worker."""
from functools import partial
import json
import os
from pathlib import Path
import sys
import wave

import numpy as np
from libra_tts import LibraTTS
from libra_tts import onnx_backend
from pedalboard import time_stretch

sys.stdin.reconfigure(encoding="utf-8")
sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
threads = min(6, os.process_cpu_count() or 1)
if len(sys.argv) > 2:
    gpu = Path(sys.argv[2])
    sys.path.insert(0, str(gpu))
    dll_dirs = [Path(sys.argv[3]), gpu / "nvidia" / "cufft" / "bin"]
    handles = [os.add_dll_directory(str(d)) for d in dll_dirs]
    os.environ["PATH"] = os.pathsep.join(map(str, dll_dirs)) + os.pathsep + os.environ["PATH"]

    # The pinned Libra API constructs its ONNX backend internally.
    providers = [("CUDAExecutionProvider", {"cudnn_conv_algo_search": "HEURISTIC"}), "CPUExecutionProvider"]
    onnx_backend.OnnxBackend = partial(onnx_backend.OnnxBackend, providers=providers)

model = LibraTTS(model=sys.argv[1], backend="onnx", threads=threads)
if len(sys.argv) > 2:
    sessions = (model.backend.talker, model.backend.predictor, model.backend.decoder)
    if any(s.get_providers()[0] != "CUDAExecutionProvider" for s in sessions):
        raise RuntimeError("CUDA execution provider unavailable")

# Libra invokes the talker once for each generated audio frame. Interrupting at
# that boundary leaves the loaded ONNX sessions available for the next F5.
talker = model.backend._talker
cancel_path = None


def cancellable_talker(*args, **kwargs):
    if cancel_path is not None and cancel_path.is_file():
        raise InterruptedError("cancelled")
    return talker(*args, **kwargs)


model.backend._talker = cancellable_talker


def render_pcm(job):
    language = job["language"].split("-")[0]
    audio = model.synthesize(job["text"], voice=job["voice"].lower(),
                             lang=language if language in model.languages else "auto")
    if not len(audio) or not np.isfinite(audio).all():
        raise ValueError("Libra returned invalid audio")
    if job["rate"] or job["pitch"]:
        audio = time_stretch(audio, model.sample_rate,
                             stretch_factor=max(0.1, 1 + job["rate"] / 100),
                             pitch_shift_in_semitones=job["pitch"])
    return np.clip(audio * (32767 * job["volume"] / 100), -32768, 32767).astype("<i2")


last_short_key = last_short_pcm = None
for line in sys.stdin:
    try:
        job = json.loads(line)
        cancel_path = Path(job["output"]).with_suffix(".cancel")
        key = tuple(job[field] for field in ("text", "voice", "language", "rate", "pitch", "volume"))
        if key == last_short_key:
            pcm = last_short_pcm
        else:
            pcm = render_pcm(job)
            if len(job["text"]) <= 80 and pcm.nbytes <= 512 * 1024:
                last_short_key, last_short_pcm = key, pcm
        with wave.open(job["output"], "wb") as stream:
            stream.setparams((1, 2, model.sample_rate, 0, "NONE", "not compressed"))
            stream.writeframes(pcm.tobytes())
        print(json.dumps({"ok": True}))
    except Exception as error:
        print(json.dumps({"error": str(error)}))
