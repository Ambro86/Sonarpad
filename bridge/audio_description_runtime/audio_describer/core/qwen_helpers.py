"""Sonarpad AI Qwen transport for the Windows audio description worker."""
from __future__ import annotations

import hashlib
import json
import mimetypes
import os
import re
import time
from html import unescape
from pathlib import Path
from types import SimpleNamespace

from ..models import config_model
from ..utils.logger import app_logger
from .gemini_helpers import ContentBlockedError
from .language_detector import normalize_language_code
from .sonarpad_service import (
    SonarpadServiceError,
    _jsonable,
    _normalize_contents_for_rest,
    _normalize_system_instruction_for_rest,
    _objectify,
)

MODEL = "qwen3.8-omni-flash"
_ITALIAN_STYLE = (
    "Per le audiodescrizioni usa un italiano naturale, scorrevole e adatto all'ascolto. "
    "In description_text preferisci parole di uso comune, chiare al primo ascolto. Evita termini "
    "ricercati, letterari o tecnici quando un'espressione più semplice è altrettanto precisa. "
    "Per gli oggetti poco conosciuti, preferisci una breve descrizione visiva. "
    "Mantieni un tono adulto, fluido ed espressivo. "
    "In description_text evita gli elenchi di oggetti e le frasi telegrafiche. Anche per una "
    "scena immobile usa una frase completa con un verbo e indica dove si trovano gli oggetti "
    "se è visibile. Nelle pause brevi dai priorità al fatto principale e alla naturalezza. "
    "Per rispettare i tempi e il limite di parole, ometti un dettaglio secondario, "
    "mai gli articoli, le preposizioni o i complementi necessari. "
    "Esempi di solo stile, senza riprenderne i fatti. "
    "Da «Tavolo, vaso e due libri» a «Sul tavolo ci sono un vaso e due libri.» "
    "Con poco tempo, da «Ragazza chiude porta rossa» a «La ragazza chiude la porta.»"
)
_DEFAULT_STYLE = (
    "Write idiomatic audio descriptions that sound natural when read aloud in the target language. "
    "In description_text prefer everyday words that listeners understand immediately. Avoid "
    "ornate, literary or technical terms when a simpler expression is just as precise. "
    "For unfamiliar objects, prefer a brief visual description. "
    "Keep the tone mature, fluent and expressive. "
    "In description_text avoid object lists and headline fragments. Even in still scenes, "
    "use a complete sentence with a verb where the language requires one. Describe where "
    "objects are when visible. In short pauses, prioritize the main event and natural speech. "
    "To fit the time and word limits, omit a secondary detail and keep all grammatically "
    "necessary articles, prepositions and complements. "
    "These English examples illustrate style only. Do not copy their facts or switch languages. "
    "Rewrite 'Table, vase and two books' as 'A vase and two books sit on the table.' "
    "For a brief pause, rewrite 'Girl shuts red door' as 'The girl shuts the door.'"
)


class _QwenTransientError(RuntimeError):
    retry_qwen = True


class QwenHTTPError(_QwenTransientError):
    def __init__(self, status_code):
        super().__init__(f"QwenCloud HTTP {status_code}.")


class _ImageRejected(QwenHTTPError):
    """Qwen rejected the visual input, not a transport or billing error."""


class _AudioRejected(QwenHTTPError):
    """Request a video-only copy of this specific upload."""


class _InvalidVideoFile(QwenHTTPError):
    """Qwen could not decode the video, independently of content checks."""


def _alternative_portraits(person_id, original):
    import httpx

    token = os.environ.get("SONARPAD_ROUTE_CLIENT_TOKEN", "").strip()
    if not token:
        app_logger.warning("QwenCloud: TMDB lookup unavailable (no route token).")
        return
    response = httpx.get(
        "https://sonarpad.com/api/tmdb.php",
        params={"action": "person_images", "person_id": person_id, "language": "it-IT"},
        headers={"X-Sonarpad-Route-Token": token, "User-Agent": "Sonarpad/TMDB"},
        timeout=15, follow_redirects=False,
    )
    response.raise_for_status()
    data = response.json()
    if data.get("id") != person_id:
        raise ValueError("TMDB person mismatch")
    seen = {original}
    for profile in data.get("profiles") or []:
        path = profile.get("file_path")
        if not isinstance(path, str) or not re.fullmatch(r"/[A-Za-z0-9_-]+\.jpg", path):
            continue
        url = "https://image.tmdb.org/t/p/w185" + path
        if url not in seen:
            seen.add(url)
            yield url
            if len(seen) >= 4:
                break


def _raise_provider_error(payload, status=200, stage="generation"):
    # Only errors reported by Qwen get the default retry. Local validation,
    # file errors and cancellation must never be swallowed by this fallback.
    data = payload if isinstance(payload, dict) else {}
    error = data.get("error")
    detail = error if isinstance(error, dict) else data
    codes = {
        str(value).lower().replace("_", "") for value in
        (detail.get("code"), detail.get("type"), data.get("code")) if value
    }
    message = str(detail.get("message") or data.get("message") or "").strip().lower()
    if stage == "generation" and "datainspectionfailed" in codes:
        if "input image" in message:
            raise _ImageRejected(400)
        if "input audio" in message:
            raise _AudioRejected(400)
        if "input video" in message:
            # Retry the full chunk before the existing minute-by-minute recovery.
            raise ContentBlockedError("QwenCloud rejected the input video.", reason="PROHIBITED_CONTENT")
    if (stage == "generation" and status in (200, 400) and "invalidparametererror" in codes
            and message.rstrip(".") == "invalid video file"):
        raise _InvalidVideoFile(400)

    if status != 200:
        raise QwenHTTPError(status)
    raise _QwenTransientError("QwenCloud ha interrotto la generazione.")


def _safe_detail(value, limit=500):
    if not isinstance(value, (str, int)):
        return "-"
    text = " ".join(unescape(str(value)).split())
    text = re.sub(r"(?i)\b(?:[\w+.-]+://|data:|sk-|bearer\s+)\S+", "[redacted]", text)
    text = re.sub(
        r"""(?ix)\b(?:authorization|api[ _-]?key|signature|(?:access[_-]?)?token|cookie|secret|
            ossaccesskeyid|policy|prompt|messages|input(?:_text)?|content|image_url|video_url|
            file_uri|request_body|password)["']?\s*[:=].*""",
        "[redacted]", text,
    )
    text = re.sub(r"(?i)\b[a-z]:[\\/].*|[A-Za-z0-9_+/=-]{80,}", "[redacted]", text)
    return text[:limit] or "-"


def _parse_error_body(text):
    """Extract diagnostic fields without dumping payloads or reflected requests."""
    text = text.strip()
    if not text:
        return {}, "empty"
    if text.startswith("<"):
        # Read only service error tags and HTML headings, never the full page.
        def field(tag):
            match = re.search(rf"(?is)<{tag}\b[^>]*>(.*?)</{tag}\s*>", text)
            return re.sub(r"<[^>]*>", " ", match[1]).strip() if match else ""

        title = field("title") or field("h1")
        if title or re.search(r"(?i)<(?:html|body)\b", text):
            return {"message": title}, "html"
        return {"code": field("Code"), "message": field("Message"),
                "request_id": field("RequestId")}, "xml"
    if re.search(r"(?m)^data:", text):
        for line in text.splitlines():
            if line.startswith("data:"):
                value = line[5:].strip()
                if not value or value == "[DONE]":
                    continue
                try:
                    event = json.loads(value)
                except ValueError:
                    return {"message": value}, "sse-text"
                if isinstance(event, dict) and any(
                    key in event for key in ("error", "message", "detail", "msg", "error_description")
                ):
                    return event, "sse"
                if isinstance(event, str):
                    return {"message": event}, "sse-text"
        return {}, "sse"
    try:
        payload = json.loads(text)
    except ValueError:
        if text.startswith(("{", "[")) or "\x00" in text:
            return {}, "unrecognized"
        return {"message": text.splitlines()[0]}, "text"
    if isinstance(payload, str):
        return {"message": payload}, "json-string"
    return payload, "json"


def _log_error(stage, status, payload, request_id=None, source="sse"):
    # Keep provider text out of exceptions: retries also depend on their message.
    if isinstance(payload, list) and payload:
        payload = payload[0]
    data = payload if isinstance(payload, dict) else {}
    error = data.get("error") or data.get("detail") or data.get("errors")
    if isinstance(error, list):
        error = error[0] if error else None
    detail = error if isinstance(error, dict) else data
    message = (
        detail.get("message") or detail.get("msg") or detail.get("error_description")
        or detail.get("reason") or data.get("message")
        or (error if isinstance(error, str) else detail.get("detail"))
    )
    app_logger.warning(
        "QwenCloud stage=%s status=%s format=%s code=%s type=%s request_id=%s message=%s",
        stage, status, source, _safe_detail(detail.get("code") or data.get("code"), 96),
        _safe_detail(detail.get("type"), 96),
        _safe_detail(data.get("request_id") or data.get("requestId") or detail.get("request_id") or request_id, 128),
        _safe_detail(message),
    )


def _check(response, stage="generation"):
    if response.status_code == 200:
        return

    payload, source, request_id = {}, "read-error", None
    body = bytearray()
    try:
        request_id = (
            response.headers.get("x-request-id") or response.headers.get("x-oss-request-id")
            or response.headers.get("x-dashscope-request-id")
        )
        for block in response.iter_bytes():
            if len(body) + len(block) > 32768:
                source = "oversized"
                break
            body.extend(block)
        else:
            payload, source = _parse_error_body(body.decode("utf-8-sig", errors="replace"))
    except Exception:
        # Diagnostic failures must preserve the original HTTP status.
        source = "read-error"
    _log_error(stage, response.status_code, payload, request_id, source)
    _raise_provider_error(payload, response.status_code, stage)


class _Files:
    """Expose opaque references to the core, never signed URLs or file contents."""

    def __init__(self, service):
        self.service = service
        self.urls = {}
        self.video_paths = {}
        self.video_only = {}
        self.tmdb_portraits = {}
        self._last_video = None

    def upload(self, file, config=None):
        import httpx

        path = Path(file)
        mime = (_jsonable(config) or {}).get("mimeType") or mimetypes.guess_type(path)[0]
        if not mime or not mime.startswith(("video/", "image/")):
            raise ValueError("QwenCloud richiede un video o un’immagine.")
        size = path.stat().st_size
        start = time.monotonic()
        # A window can use a new temporary filename for the same bytes. Retain
        # only the last successful video in this job, never the active overrides.
        if mime.startswith("video/"):
            with path.open("rb") as stream:
                digest = hashlib.file_digest(stream, "sha256").digest()
            if self._last_video:
                previous, previous_mime, name, reference, uploaded_at = self._last_video
                ref = "qwen://" + name
                age = time.monotonic() - uploaded_at
                # PHP signs references for 23 hours. Reuse for at most one hour,
                # after the previous part has released its local handle.
                if (previous == digest and previous_mime == mime and ref not in self.urls
                        and 0 <= age < 3600):
                    self.urls[ref] = reference
                    app_logger.info("Qwen OSS reuse upload=%s mime=%s bytes=%d age=%.1fs", name, mime, size, age)
                    return _objectify({"name": name, "uri": ref, "mimeType": mime, "state": "ACTIVE"})
        try:
            policy = self.service._request_json(
                "POST", "/v1/qwen/upload", {"mime_type": mime, "bytes": size}, timeout=60,
            )
        except SonarpadServiceError as exc:
            app_logger.warning("Qwen policy failed http=%s mime=%s bytes=%d elapsed=%.2fs",
                               exc.status_code, mime, size, time.monotonic() - start)
            if exc.status_code == 413 and path.suffix.lower() == ".mkv":
                raise ValueError("QWEN_MKV_TOO_LARGE: Segmento troppo grande per QwenCloud.") from None
            if exc.status_code == 401 and "invalid_session" in str(exc):
                self.service._activate()
                raise _QwenTransientError("Sonarpad AI session refreshed.") from None
            if exc.status_code in (429, 500, 502, 503, 504):
                raise QwenHTTPError(exc.status_code) from None
            raise
        host = policy.get("upload_host", "")
        if not re.fullmatch(r"https://[a-z0-9-]+\.oss-ap-southeast-1\.aliyuncs\.com", host):
            raise RuntimeError("Destinazione di caricamento QwenCloud non valida.")
        name = policy["name"]
        fields = policy["fields"]
        app_logger.info("Qwen policy ready upload=%s mime=%s bytes=%d elapsed=%.2fs", name, mime,
                        size, time.monotonic() - start)
        start = time.monotonic()
        try:
            with path.open("rb") as stream:
                response = httpx.post(
                    host, data=fields, files={"file": (name, stream, mime)},
                    timeout=httpx.Timeout(300, connect=12), follow_redirects=False,
                )
        except httpx.TransportError as exc:
            app_logger.warning("Qwen direct OSS upload=%s failed type=%s elapsed=%.2fs",
                               name, type(exc).__name__, time.monotonic() - start)
            raise _QwenTransientError("QwenCloud upload interrupted.") from None
        _check(response, "upload")
        ref = "qwen://" + name
        self.urls[ref] = policy["reference"]
        if mime.startswith("video/"):
            self._last_video = (digest, mime, name, self.urls[ref], start)
        app_logger.info("Qwen direct OSS upload=%s http=%d elapsed=%.2fs", name,
                        response.status_code, time.monotonic() - start)
        return _objectify({"name": name, "uri": ref, "mimeType": mime, "state": "ACTIVE"})

    def delete(self, name):
        # QwenCloud expires temporary objects automatically.
        self.urls.pop("qwen://" + name, None)
        self.video_paths.pop("qwen://" + name, None)
        self.video_only.pop("qwen://" + name, None)


class QwenClient:
    model = MODEL

    def __init__(self, service):
        self.service = service
        self.files = _Files(service)
        self.models = self
        self._omitted = set()
        self._invalid_mkv = None

    @property
    def balance_eur(self):
        return self.service.balance_eur

    def get(self, model):
        return SimpleNamespace(name=MODEL, supported_actions=["generateContent"])

    def _parts(self, parts):
        for index, part in enumerate(parts):
            if self._omitted:
                if part.get("fileData", {}).get("fileUri") in self._omitted:
                    continue
                if (part.get("text", "").startswith("Reference portrait of actor ")
                        and index + 1 < len(parts)
                        and parts[index + 1].get("fileData", {}).get("fileUri") in self._omitted):
                    continue
            if "text" in part:
                yield {"type": "text", "text": part["text"]}
                continue
            media = part.get("fileData", {})
            url = self.files.urls.get(media.get("fileUri"))
            if not url:
                raise ValueError("Riferimento multimediale Qwen non valido.")
            kind = "image_url" if media["mimeType"].startswith("image/") else "video_url"
            yield {"type": kind, kind: {"url": url}}
            meta = part.get("videoMetadata") or {}
            if "startOffset" in meta or "endOffset" in meta:
                # The recovery pass requests a local time window inside the same chunk.
                start = meta.get("startOffset", "0s")
                end = meta.get("endOffset", "end")
                yield {"type": "text", "text": (
                    f"Use only the interval {start} to {end} of this video. "
                    f"Return timestamps relative to {start}, starting at 00:00."
                )}

    def _check_portraits(self, urls):
        # No video, character names or descriptions are submitted for these checks.
        parts = [{"type": "text", "text": (
            "These are official TMDB cast reference portraits for a TV episode. "
            "Verify image readability only. Reply with the word OK. Do not describe the people."
        )}]
        parts.extend({"type": "image_url", "image_url": {"url": url}} for url in urls)
        try:
            result = self._send({
                "model": MODEL, "messages": [{"role": "user", "content": parts}],
                "modalities": ["text"], "reasoning_effort": "low", "max_tokens": 32, "temperature": 0.3,
            })
        except _ImageRejected:
            return False
        if result.candidates[0].content.parts[0].text.strip().rstrip(".!").upper() != "OK":
            raise _QwenTransientError("Unexpected Qwen portrait check response")
        return True

    def _repair_portraits(self, refs):
        from .tmdb_references import download_image

        # A video frame can trigger the same error. Require a reproducible
        # rejection of the portraits alone, then of each suspect on its own.
        checks = {}

        def accepted(group):
            key = tuple(self.files.urls[ref] for ref in group)
            if key not in checks:
                if len(checks) >= 24:
                    raise RuntimeError("Qwen portrait check limit reached")
                checks[key] = self._check_portraits(key)
                app_logger.info("QwenCloud: TMDB check %d, portraits=%d accepted=%s",
                                len(checks), len(key), checks[key])
            return checks[key]

        remaining = list(refs)
        rejected = []
        while remaining and not accepted(remaining):
            suspects = remaining
            while len(suspects) > 1:
                mid = len(suspects) // 2
                suspects = suspects[mid:] if accepted(suspects[:mid]) else suspects[:mid]
            if accepted(suspects):
                return False
            rejected.extend(suspects)
            remaining.remove(suspects[0])
        if not rejected:
            return False

        replacements = {}
        for ref in rejected:
            person_id, original = self.files.tmdb_portraits[ref]
            app_logger.info("QwenCloud: isolated rejected TMDB portrait person_id=%d", person_id)
            try:
                alternatives = list(_alternative_portraits(person_id, original))
            except Exception as exc:
                app_logger.warning("QwenCloud: TMDB lookup failed (%s)", type(exc).__name__)
                continue
            for url in alternatives:
                try:
                    path = download_image(url)
                    candidate = self.files.upload(str(path), {"mime_type": "image/jpeg"})
                except (OSError, ValueError) as exc:
                    app_logger.warning("QwenCloud: TMDB download failed (%s)", type(exc).__name__)
                    continue
                if accepted(remaining + [candidate.uri]):
                    replacements[ref] = candidate.uri
                    remaining.append(candidate.uri)
                    break
                self.files.delete(candidate.name)
        if not remaining:
            return False

        # Keep the existing opaque IDs: the current request, JSON repairs and
        # every subsequent segment all reuse the same client and references.
        for ref in rejected:
            if ref in replacements:
                self.files.urls[ref] = self.files.urls.pop(replacements[ref])
            else:
                self._omitted.add(ref)
        app_logger.info("QwenCloud: TMDB replacements=%d omitted=%d retained=%d",
                        len(replacements), len(rejected) - len(replacements), len(remaining))
        return True

    def generate_content(self, model, contents, config=None):
        cfg = _jsonable(config) or {}
        system = _normalize_system_instruction_for_rest(cfg.get("systemInstruction"))
        instructions = [p["text"] for p in system["parts"]] if system else []
        language = normalize_language_code(config_model.get_setting("application_language"))
        instructions.append(_ITALIAN_STYLE if language == "it" else _DEFAULT_STYLE)
        messages = [{"role": "system", "content": "\n".join(instructions)}]
        normalized = _normalize_contents_for_rest(contents)
        for item in normalized:
            role = "assistant" if item.get("role") == "model" else "user"
            messages.append({"role": role, "content": list(self._parts(item["parts"]))})
        body = {
            "model": MODEL, "messages": messages, "modalities": ["text"],
            "reasoning_effort": "low", "max_tokens": 8000,
            "temperature": cfg.get("temperature", 0.3),
        }
        repaired = False
        ref = next((part["fileData"]["fileUri"]
                    for item in normalized for part in item["parts"]
                    if part.get("fileData", {}).get("fileUri") in self.files.video_paths), None)
        while True:
            if self.files.video_only.get(ref) == "blocked":
                raise ContentBlockedError("QwenCloud rejected the video-only clip.", reason="SAFETY")
            try:
                result = self._send(body)
                self._invalid_mkv = None
                return result
            except _InvalidVideoFile:
                path = self.files.video_paths.get(ref)
                if not path or Path(path).suffix.lower() != ".mkv":
                    raise
                if self._invalid_mkv != ref:
                    self._invalid_mkv = ref
                    raise
                # Leave the exception context before requesting the host's MP4
                # fallback, otherwise the shared retry loop sees the old 400.
                break
            except (_AudioRejected, ContentBlockedError) as exc:
                if ref in self.files.video_only:
                    self.files.video_only[ref] = "blocked"
                    app_logger.info("QwenCloud: video-only analysis refused, returning to minute recovery.")
                    continue
                if isinstance(exc, _AudioRejected):
                    video_only = config_model.get_setting("qwen_video_only")
                    source = self.files.video_paths.get(ref)
                    silent = video_only(source) if source and video_only else None
                    if not silent:
                        raise ContentBlockedError("QwenCloud rejected the clip.", reason="PROHIBITED_CONTENT") from None
                    uploaded = self.files.upload(silent, {"mime_type": "video/x-matroska"})
                    self.files.urls[ref] = self.files.urls.pop(uploaded.uri)
                    self.files.video_paths[ref] = None
                    self.files.video_only[ref] = "normal"
                    app_logger.info("QwenCloud: audio rejected, retrying this clip without audio.")
                else:
                    raise
            except _ImageRejected:
                if repaired:
                    raise
                refs = list(dict.fromkeys(
                    part["fileData"]["fileUri"]
                    for item in normalized for part in item["parts"]
                    if part.get("fileData", {}).get("fileUri") in self.files.tmdb_portraits
                    and part["fileData"]["fileUri"] not in self._omitted
                ))
                if not refs or not self._repair_portraits(refs):
                    raise
                repaired = True
            for item, message in zip(normalized, messages[1:]):
                message["content"] = list(self._parts(item["parts"]))
        raise RuntimeError("QWEN_INVALID_MKV: Invalid video file.")

    def _send(self, body):
        try:
            return self.service.generate_prepared(body, qwen=True)
        except SonarpadServiceError as exc:
            if exc.status_code == 422:
                reason = str(exc).rsplit(": ", 1)[-1]
                if reason == "qwen_rejected_image":
                    raise _ImageRejected(400) from None
                if reason == "qwen_rejected_audio":
                    raise _AudioRejected(400) from None
                if reason == "qwen_rejected_video":
                    raise ContentBlockedError("QwenCloud rejected the input video.", reason="PROHIBITED_CONTENT") from None
                if reason == "qwen_invalid_video":
                    raise _InvalidVideoFile(400) from None
                if reason.startswith("qwen_"):
                    raise _QwenTransientError("QwenCloud generation interrupted.") from None
            raise
