"""Private UTF-8 JSON-lines protocol for the Windows Libra synthesis worker."""
from functools import partial
from concurrent.futures import ThreadPoolExecutor
from types import SimpleNamespace
import base64
import hashlib
import json
import os
from pathlib import Path
import sys
import wave
from time import monotonic

import numpy as np
from libra_tts import LibraTTS
from libra_tts import onnx_backend
from libra_tts import sampling
from libra_tts.api import end_run_on
from libra_tts.prompt import build_prompt
from libra_tts.frontend import language_runs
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
    sessions = (model.backend.talker, model.backend.predictor, model.backend.decoder)
    if any(s.get_providers()[0] != "CUDAExecutionProvider" for s in sessions):
        raise RuntimeError("CUDA execution provider unavailable")
else:
    import onnxruntime as ort
    from unittest.mock import patch

    # Keep CPU threads ready between operators, then release them at each Run
    # boundary so the next session can immediately use the same cores.
    class CpuOptions(ort.SessionOptions):
        def add_session_config_entry(self, key, value):
            if key == "session.intra_op.allow_spinning":
                super().add_session_config_entry("session.force_spinning_stop", "1")
                value = "1"
            return super().add_session_config_entry(key, value)

    with patch.object(ort, "SessionOptions", CpuOptions):
        model = LibraTTS(model=sys.argv[1], backend="onnx", threads=threads)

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
    return finish_pcm(job, audio)


def finish_pcm(job, audio):
    if not len(audio) or not np.isfinite(audio).all():
        raise ValueError("Libra returned invalid audio")
    if job["rate"] or job["pitch"]:
        audio = time_stretch(audio, model.sample_rate,
                             stretch_factor=max(0.1, 1 + job["rate"] / 100),
                             pitch_shift_in_semitones=job["pitch"])
    return pcm16(audio, job["volume"])


def pcm16(audio, volume):
    if not np.isfinite(audio).all():
        raise ValueError("Libra returned invalid audio")
    return np.clip(audio * (32767 * volume / 100), -32768, 32767).astype("<i2")


def write_pcm(job, pcm):
    with wave.open(job["output"], "wb") as stream:
        stream.setparams((1, 2, model.sample_rate, 0, "NONE", "not compressed"))
        stream.writeframes(pcm.tobytes())


batch_predictor = None
gpu_batch_limit = 8


def load_batch_predictor():
    import onnxruntime as ort
    directory = Path(sys.argv[1]) / "onnx"
    # The metadata references byte ranges in the original immutable FP32 model.
    with (directory / "predictor.onnx").open("rb") as source:
        if hashlib.file_digest(source, "sha256").hexdigest() != "a4eecb0ec7842075f8d91e2ae32e62b399f220c334a8e3c63491e2d1a3792fc2":
            raise ValueError("Unsupported predictor for batching")
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = threads
    opts.add_session_config_entry("session.intra_op.allow_spinning", "0")
    session = ort.InferenceSession(str(directory / "predictor_batch_v1.onnx"), opts,
        providers=[("CUDAExecutionProvider", {"use_tf32": "0", "cudnn_conv_algo_search": "HEURISTIC"}),
                   "CPUExecutionProvider"])
    if session.get_providers()[0] != "CUDAExecutionProvider":
        raise RuntimeError("CUDA batch predictor unavailable")
    return session


def generate_batch(utterances):
    """Run the original talker per utterance. Predict residual codes together
    for just the lanes that still need audio, using their original RNG seeds."""
    backend = model.backend
    cfg = model.cfg
    policy = cfg.sampling
    zero = np.zeros(backend.kv_talker, np.float32)
    for u in utterances:
        u.hidden, logits, u.k, u.v = backend._talker(u.prompt, None, zero, zero)
        u.logits = logits[0]
        u.seen = np.zeros(u.logits.size, bool)
        u.codes = []
        u.limit = min(cfg.max_frames, int(u.estimate * 2.5) + 75)
    for frame in range(max(u.limit for u in utterances)):
        live = []
        for u in utterances:
            if frame >= u.limit:
                continue
            scores = sampling.first_code(u.logits, u.seen, frame, policy, backend.eos, cfg.suppressed)
            code = sampling.sample(scores, u.seed, frame, 0)
            if code == backend.eos:
                u.limit = frame
                continue
            u.seen[code] = True
            u.codes.append([code])
            live.append(u)
        if not live:
            break
        h = np.concatenate([u.hidden for u in live])
        ids = np.asarray([u.codes[-1][0] for u in live], np.int64)
        shape = list(backend.kv_pred)
        shape[1] = len(live)
        k = v = np.zeros(shape, np.float32)
        for group in range(cfg.num_groups):
            logits, k, v = batch_predictor.run(None, {"h": h, "code": ids, "past_k": k, "past_v": v})
            if group:
                for i, u in enumerate(live):
                    code = sampling.sample(sampling.residual_code(logits[i], policy), u.seed, frame, group)
                    ids[i] = code
                    u.codes[-1].append(code)
        for u in live:
            if frame + 1 < u.limit:
                u.hidden, logits, u.k, u.v = backend._talker(None, np.asarray([u.codes[-1]]), u.k, u.v)
                u.logits = logits[0]
    return [end_run_on(backend.decode(u.codes), u.estimate, model.sample_rate, cfg.frame_rate)
            for u in utterances]


def job_utterances(job):
    language = job["language"].split("-")[0]
    runs = [(language, job["text"])] if language in model.languages else language_runs(job["text"])
    return [(lang, u, len(u) / model.cfg.language(lang)["chars_per_second"])
            for lang, text in runs for u in model.front.utterances(text, lang)]


def render_gpu_batch(jobs, limit):
    parts = [[] for _ in jobs]
    group = []

    def flush():
        for u, audio in zip(group, generate_batch(group), strict=True):
            parts[u.job_index].append(audio)
        group.clear()
    for index, job in enumerate(jobs):
        for ordinal, (lang, text, seconds) in enumerate(job_utterances(job)):
            prompt = build_prompt(model.cfg, model.front.encode(text, lang), job["voice"].lower(), lang, None)
            group.append(SimpleNamespace(job_index=index, prompt=prompt, estimate=seconds * model.cfg.frame_rate,
                                         seed=(7919 * ordinal) & 0x7fffffff))
            if len(group) == limit:
                flush()
    if group:
        flush()
    pause = np.zeros(round(.3 * model.sample_rate), np.float32)
    for job, audio_parts in zip(jobs, parts):
        audio = [block for part in audio_parts for block in (part, pause)][:-1]
        write_pcm(job, finish_pcm(job, np.concatenate(audio)))


def render_jobs(jobs):
    global batch_predictor, gpu_batch_limit
    if len(sys.argv) > 2:
        while gpu_batch_limit > 1:
            try:
                if batch_predictor is None:
                    batch_predictor = load_batch_predictor()
                render_gpu_batch(jobs, gpu_batch_limit)
                return "cuda-batch"
            except InterruptedError:
                raise
            except Exception as error:
                detail = str(error).lower()
                if batch_predictor is not None and (isinstance(error, MemoryError) or
                        "out of memory" in detail or "failed to allocate" in detail):
                    gpu_batch_limit //= 2
                    continue
                batch_predictor = None
                gpu_batch_limit = 1
        batch_predictor = None
        for job in jobs:
            write_pcm(job, render_pcm(job))
        return "cuda-sequential"
    cores = os.process_cpu_count() or 1
    workers = min(len(jobs), max(1, min(8, cores // 3)))
    if workers == 1:
        for job in jobs:
            write_pcm(job, render_pcm(job))
        return "cpu-1"
    with ThreadPoolExecutor(workers) as pool:
        for job, pcm in zip(jobs, pool.map(render_pcm, jobs), strict=True):
            write_pcm(job, pcm)
    return f"cpu-{workers}"


def stream_utterance(prompt, seed, estimate, send):
    backend = model.backend
    residuals = backend._residuals
    frames = []
    state = {name: np.zeros(shape, np.float32) for name, shape in backend.dec_state}
    names = ["wave"] + ["new_" + name for name, _ in backend.dec_state]
    position = 0
    frame_size = round(model.sample_rate / model.cfg.frame_rate)
    # Same end_run_on parameters as the pinned batch API: once an utterance
    # runs on into silence, keep only the first 350 ms of that silence.
    tail_samples = round(.35 * model.sample_rate)
    quiet_limit = round(3.5 * model.cfg.frame_rate)
    quiet_frames = 0
    heard_voice = trimmed = False
    pending_quiet = []

    def decode(final=False):
        nonlocal position, state, quiet_frames, heard_voice, trimmed
        ready = []
        if frames and not trimmed:
            inputs = {"codes": np.asarray(frames, np.int64)[None],
                      "start": np.array([position], np.int64), **state}
            wave_block, *states = backend.decoder.run(names, inputs)
            state = dict(zip(state, states))
            samples = wave_block[0].reshape(-1, frame_size)
            voiced = np.square(samples.astype(np.float64)).mean(1) > 1e-5
            for index, frame in enumerate(samples):
                if voiced[index]:
                    ready.extend(pending_quiet)
                    pending_quiet.clear()
                    heard_voice = True
                    quiet_frames = 0
                elif heard_voice:
                    keep = max(0, min(frame_size, tail_samples - quiet_frames * frame_size))
                    if keep:
                        ready.append(frame[:keep])
                    if keep < frame_size:
                        pending_quiet.append(frame[keep:])
                    quiet_frames += 1
                    if quiet_frames >= quiet_limit and position + index + 1 >= .3 * estimate:
                        pending_quiet.clear()
                        trimmed = True
                        break
                    continue
                ready.append(frame)
        position += len(frames)
        frames.clear()
        if final:
            ready.extend(pending_quiet)
            pending_quiet.clear()
        if ready:
            send(np.concatenate(ready))

    def capture_frame(*args):
        codes = residuals(*args)
        frames.append(codes)
        if len(frames) == onnx_backend.CHUNK:
            decode()
        return codes

    backend._residuals = capture_frame
    try:
        cap = min(model.cfg.max_frames, int(estimate * 2.5) + 75)
        backend.generate(prompt, seed, cap, model.cfg.sampling)
        decode(final=True)
    finally:
        backend._residuals = residuals


def emit_pcm(pcm, expected_samples):
    print(json.dumps({"pcm": base64.b64encode(pcm).decode("ascii"),
                      "expected_samples": expected_samples}))


def stream_job(job):
    utterances = job_utterances(job)
    estimated = sum(seconds for _, _, seconds in utterances) + .3 * max(0, len(utterances) - 1)
    pending = bytearray()
    sent = produced = 0
    started = monotonic()
    # Preserve the short-phrase cache shared with ordinary WAV synthesis.
    cached = bytearray() if len(job["text"]) <= 80 else None

    def enqueue(audio):
        nonlocal produced, sent, cached
        pcm = pcm16(audio, job["volume"]).tobytes()
        pending.extend(pcm)
        if cached is not None:
            cached.extend(pcm)
            if len(cached) > 512 * 1024:
                cached = None
        produced += len(audio)
        buffered = produced / model.sample_rate
        ratio = (monotonic() - started) / buffered
        remaining = max(0, estimated - buffered)
        # Cover the remaining production deficit, with a margin for jitter.
        # On a fast device a full decoder block is enough to start: the
        # next one should arrive before playback consumes the first. Keep
        # the larger reserve when synthesis approaches real time.
        block_seconds = onnx_backend.CHUNK / model.cfg.frame_rate
        reserve = block_seconds if ratio <= .78 else 1.28
        lead = reserve + remaining * max(0, 1.12 * ratio - 1)
        # If generation takes twice as long as playback, a small duration
        # estimation error could exhaust the buffer mid-word. In that case
        # release this sentence at completion (or if throughput recovers).
        if sent or (ratio < 2.0 and buffered >= lead):
            emit_pcm(pending, max(produced, round(estimated * model.sample_rate)))
            pending.clear()
            sent = produced

    for index, (lg, text, seconds) in enumerate(utterances):
        if index:
            enqueue(np.zeros(round(.3 * model.sample_rate), np.float32))
        prompt = build_prompt(model.cfg, model.front.encode(text, lg), job["voice"].lower(), lg, None)
        stream_utterance(prompt, (7919 * index) & 0x7fffffff, seconds * model.cfg.frame_rate, enqueue)
    if not produced:
        raise ValueError("Libra returned empty audio")
    if pending:
        emit_pcm(pending, produced)
    return np.frombuffer(cached, dtype="<i2") if cached is not None else None


last_short_key = last_short_pcm = None
for line in sys.stdin:
    try:
        job = json.loads(line)
        cancel_path = Path(job["output"]).with_suffix(".cancel")
        if "items" in job:
            mode = render_jobs(job["items"])
            print(json.dumps({"ok": True, "batch_mode": mode}))
            continue
        key = tuple(job[field] for field in ("text", "voice", "language", "rate", "pitch", "volume"))
        if job.get("stream"):
            if key == last_short_key:
                emit_pcm(last_short_pcm, len(last_short_pcm))
            else:
                cached_pcm = stream_job(job)
                if cached_pcm is not None:
                    last_short_key, last_short_pcm = key, cached_pcm
            print(json.dumps({"ok": True}))
            continue
        if key == last_short_key:
            pcm = last_short_pcm
        else:
            pcm = render_pcm(job)
            if len(job["text"]) <= 80 and pcm.nbytes <= 512 * 1024:
                last_short_key, last_short_pcm = key, pcm
        write_pcm(job, pcm)
        print(json.dumps({"ok": True}))
    except Exception as error:
        print(json.dumps({"error": str(error)}))
