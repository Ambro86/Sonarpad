from __future__ import annotations

import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import audio_description_bridge as bridge
from audio_describer.core import audio_describer, gemini_helpers, qwen_helpers
from audio_describer.models import config_model


class QwenTransportTests(unittest.TestCase):
    def setUp(self):
        old = config_model.load_settings()
        self.addCleanup(config_model.configure, old)
        self.addCleanup(gemini_helpers.reset_gemini_client)
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        env = mock.patch.dict(os.environ, {"APPDATA": tmp.name})
        env.start()
        self.addCleanup(env.stop)
        self.file = Path(tmp.name) / "Sonarpad" / "audio_description_provider.txt"
        self.file.parent.mkdir()
        for attr in ("_QUOTA_DECISION_HANDLER", "_OVERLOAD_DECISION_HANDLER"):
            self.addCleanup(setattr, gemini_helpers, attr, getattr(gemini_helpers, attr))

    def test_personal_mode_ignores_old_flag_and_qwen_checkpoint(self):
        self.file.write_text("qwen")
        with mock.patch.object(gemini_helpers, "_create_gemini_client") as google, \
                mock.patch.object(gemini_helpers, "_lazy_import_gemini_sdk"):
            bridge._configure_omni({"gemini_model":qwen_helpers.MODEL, "gemini_api_key":"personal"})
            self.assertIs(gemini_helpers.get_gemini_client(), google.return_value)
            self.assertFalse(config_model.get_setting("use_qwen"))
            self.assertNotEqual(config_model.get_setting("gemini_model_override"), qwen_helpers.MODEL)
            google.assert_called_once_with("personal")

    def test_only_service_selection_uses_qwen(self):
        with mock.patch.object(gemini_helpers, "_lazy_import_gemini_sdk"), \
                mock.patch("audio_describer.core.sonarpad_service.SonarpadServiceClient") as service:
            service.return_value.model = "gemini-3.8-flash"
            service.return_value.balance_eur = 1.0
            req = {"sonarpad_ai_service_url":"https://example.invalid", "gemini_model":qwen_helpers.MODEL}
            bridge._configure_omni(req)
            self.assertIsInstance(gemini_helpers.get_gemini_client(), qwen_helpers.QwenClient)
            self.assertEqual(config_model.get_setting("gemini_model_override"), qwen_helpers.MODEL)
            req["gemini_model"] = "gemini-3.8-flash"
            bridge._configure_omni(req)
            self.assertIs(gemini_helpers.get_gemini_client(), service.return_value)

    def test_qwen_receives_optional_focus_with_video_without_logging_it(self):
        bridge._configure_omni({"gemini_model": qwen_helpers.MODEL, "language": "it",
                                "sonarpad_ai_service_url": "https://example.invalid"})
        client = self._tmdb_client(0)
        video = {"fileData": {"fileUri": "qwen://video", "mimeType": "video/mp4"}}
        focus = "Concentrati sugli abiti, sui colori e sugli accessori."
        for instruction in (focus, ""):
            with self.subTest(instruction=instruction), self.assertLogs(qwen_helpers.app_logger, level="INFO") as logs:
                system, prompt = audio_describer._build_unified_prompts(
                    instruction, qwen_helpers.MODEL, intensive_mode=True
                )
                client.generate_content(qwen_helpers.MODEL, [prompt, video], {"systemInstruction": system})
                body = client.service.generate_prepared.call_args.args[0]
                parts = body["messages"][-1]["content"]
                self.assertEqual(parts[0]["text"].count(focus), int(bool(instruction)))
                self.assertEqual(parts[1]["type"], "video_url")
                self.assertNotIn(focus, " ".join(logs.output))

    def test_low_effort_and_short_description_style_in_all_target_languages(self):
        client = qwen_helpers.QwenClient(mock.Mock())
        with mock.patch.object(client, "_send") as stream:
            languages = {**audio_describer._LANGUAGE_NAMES, "it-IT": "Italian",
                         "fr-FR": "French", "en_GB": "English"}
            for language, name in languages.items():
                with self.subTest(language=language):
                    config_model.configure({"application_language": language})
                    system, prompt = audio_describer._build_unified_prompts(
                        "", qwen_helpers.MODEL, intensive_mode=True
                    )
                    cfg = {"systemInstruction": system}
                    stream.reset_mock()
                    client.generate_content(qwen_helpers.MODEL, [prompt], cfg)
                    stream.assert_called_once()
                    body = stream.call_args.args[0]
                    self.assertEqual(body["reasoning_effort"], "low")
                    style = qwen_helpers._ITALIAN_STYLE if name == "Italian" else qwen_helpers._DEFAULT_STYLE
                    wording = ("parole di uso comune", "breve descrizione visiva") if name == "Italian" else (
                        "everyday words", "brief visual description"
                    )
                    for phrase in wording:
                        self.assertIn(phrase, body["messages"][0]["content"])
                    examples = ("Sul tavolo ci sono", "La ragazza chiude") if name == "Italian" else (
                        "A vase and two books sit", "The girl shuts"
                    )
                    for example in examples:
                        self.assertIn(example, style)
                        self.assertNotIn(example, system)
                    self.assertIn(f"written entirely in {name}", system)
                    self.assertEqual(body["messages"][0], {"role": "system", "content": system + "\n" + style})
                    self.assertEqual(body["messages"][1]["content"][0]["text"], prompt)
                    self.assertEqual(cfg, {"systemInstruction": system})

    def test_streamed_400_logs_only_safe_fields_and_keeps_retry_policy(self):
        import httpx

        payload = {
            "error": {"code": "InvalidParameter", "type": "invalid_request_error",
                      "message": "Video too long.\nQuota check: oss://bucket/private-file "
                                 "https://example.invalid/video?Signature=hidden sk-private "
                                 "Bearer private_key prompt=private_text"},
            "request_id": "test-request-123",
            "input": "private_media",
        }
        response = httpx.Response(400, stream=httpx.ByteStream(json.dumps(payload).encode()))
        with self.assertLogs(qwen_helpers.app_logger, level="WARNING") as logs, \
                self.assertRaises(qwen_helpers.QwenHTTPError) as error:
            qwen_helpers._check(response)
        self.assertEqual(str(error.exception), "QwenCloud HTTP 400.")
        self.assertTrue(gemini_helpers.is_retryable_transient_error(error.exception))
        line, = logs.output
        for expected in ("stage=generation", "status=400", "InvalidParameter", "invalid_request_error",
                         "test-request-123", "Video too long."):
            self.assertIn(expected, line)
        for hidden in ("private", "bucket", "example.invalid", "hidden", "\n"):
            self.assertNotIn(hidden, line)

    def test_upload_and_stream_errors_and_unreadable_body(self):
        import httpx

        response = httpx.Response(403, headers={"x-request-id": "r123"},
                                  json={"code": "AccessDenied", "message": "Denied"})
        with self.assertLogs(qwen_helpers.app_logger, level="WARNING") as logs:
            with self.assertRaises(qwen_helpers.QwenHTTPError) as error:
                qwen_helpers._check(response, "upload_policy")
            self.assertTrue(gemini_helpers.is_retryable_transient_error(error.exception))
            for body in (b"<html>private</html>", b'{"message":"private' + b'x' * 32768 + b'"}'):
                with self.assertRaisesRegex(qwen_helpers.QwenHTTPError, "HTTP 400"):
                    qwen_helpers._check(httpx.Response(400, content=body), "upload")
        self.assertIn("stage=upload_policy", logs.output[0])
        self.assertIn("request_id=r123 message=Denied", logs.output[0])
        self.assertIn("code=AccessDenied", logs.output[0])
        self.assertNotIn("private", " ".join(logs.output))

    def test_http_errors_in_nonstandard_formats(self):
        import httpx

        cases = [
            ("event: error\ndata: {\"error\":{\"code\":\"InvalidVideo\",\"message\":\"Bad frame\"}}\n\n",
             "sse", "Bad frame"),
            ("data: Input too long\ndata: [DONE]", "sse-text", "Input too long"),
            ('{"detail":[{"msg":"Field required","input":"private"}]}', "json", "Field required"),
            ('{"error_description":"Image count exceeded"}', "json", "Image count exceeded"),
            ('{"errors":[{"reason":"Image too large"}]}', "json", "Image too large"),
            ('data: {"id":"r1"}\n\ndata: {"error":"Invalid input"}', "sse", "Invalid input"),
            ('"Invalid video format"', "json-string", "Invalid video format"),
            ("Invalid duration\nprivate", "text", "Invalid duration"),
            ("<Error><Code>BadInput</Code><Message>Unsupported codec</Message>"
             "<RequestId>req42</RequestId><Key>private</Key></Error>", "xml", "Unsupported codec"),
            ("<html><title>400 &amp; invalid</title><body>private</body></html>", "html", "400 & invalid"),
            ("<html><h1>Bad Request</h1><script>private</script></html>", "html", "Bad Request"),
            ('{"broken":"private"', "unrecognized", "-"),
            ("", "empty", "-"),
        ]
        for body, source, message in cases:
            with self.subTest(source=source, message=message):
                response = httpx.Response(400, stream=httpx.ByteStream(body.encode()))
                with self.assertLogs(qwen_helpers.app_logger, level="WARNING") as logs, \
                        self.assertRaisesRegex(qwen_helpers.QwenHTTPError, "HTTP 400"):
                    qwen_helpers._check(response)
                line, = logs.output
                self.assertIn("format=" + source + " ", line)
                self.assertIn("message=" + message, line)
                self.assertNotIn("private", line)
                if source == "xml":
                    self.assertIn("code=BadInput", line)
                    self.assertIn("request_id=req42", line)

    def test_plain_and_streamed_error_redaction(self):
        import httpx

        for value in ("sk-private", "Bearer private", "https://private/path", "data:video/mp4,private",
                      "Cookie=private", "api_key: private", "access_token=private",
                      "input: private", "C:\\private\\clip.mp4", "oss://private"):
            with self.subTest(value=value), self.assertLogs(qwen_helpers.app_logger, level="WARNING") as logs:
                with self.assertRaises(qwen_helpers.QwenHTTPError):
                    qwen_helpers._check(httpx.Response(400, text="Request rejected " + value))
            for line in logs.output:
                self.assertIn("Request rejected", line)
                self.assertNotIn("private", line)

    def test_error_read_failure_preserves_status_and_request_id(self):
        import httpx

        def broken():
            yield b"private"
            raise httpx.ReadError("private")

        response = httpx.Response(403, headers={"x-dashscope-request-id": "r123"}, content=broken())
        with self.assertLogs(qwen_helpers.app_logger, level="WARNING") as logs, \
                self.assertRaises(qwen_helpers.QwenHTTPError) as error:
            qwen_helpers._check(response)
        self.assertTrue(error.exception.retry_qwen)
        self.assertIn("format=read-error", logs.output[0])
        self.assertIn("request_id=r123", logs.output[0])
        self.assertNotIn("private", logs.output[0])

    def test_qwen_errors_retry_the_same_uploaded_chunk_until_success(self):
        client = self._tmdb_client(0)
        clip = {"fileData": {"fileUri": "qwen://video", "mimeType": "video/mp4"}}
        send = client.service.generate_prepared
        expected = mock.Mock(candidates=[])
        send.side_effect = [qwen_helpers.SonarpadServiceError("qwen_provider_error",422), expected]
        with mock.patch.object(gemini_helpers, "_lazy_import_gemini_sdk"), \
                mock.patch.object(gemini_helpers.time, "sleep") as sleep:
            self.assertIs(gemini_helpers.generate_content_with_retry(client,qwen_helpers.MODEL,[clip],{}),expected)
            sleep.assert_called_once_with(5)
            self.assertEqual(send.call_args_list, [send.call_args_list[0]]*2)

    def test_qwen_all_http_errors_retry_without_changing_gemini(self):
        for code in range(400, 600):
            with self.subTest(code=code):
                self.assertTrue(gemini_helpers.is_retryable_transient_error(qwen_helpers.QwenHTTPError(code)))
        self.assertFalse(gemini_helpers.is_retryable_transient_error(RuntimeError("Gemini HTTP 403")))
        self.assertFalse(gemini_helpers.is_retryable_transient_error(RuntimeError("Gemini HTTP 400 invalid value")))

    def test_service_errors_and_credit_are_distinct(self):
        client = self._tmdb_client(0)
        for tag, error in (("qwen_rejected_image",qwen_helpers._ImageRejected),
                           ("qwen_rejected_video",gemini_helpers.ContentBlockedError),
                           ("qwen_rejected_audio",qwen_helpers._AudioRejected),
                           ("qwen_invalid_video",qwen_helpers._InvalidVideoFile)):
            client.service.generate_prepared.side_effect = qwen_helpers.SonarpadServiceError("HTTP 422: "+tag,422)
            with self.assertRaises(error):
                client._send({})
        for status in (401,402,403):
            client.service.generate_prepared.side_effect = qwen_helpers.SonarpadServiceError("denied",status)
            with self.assertRaises(qwen_helpers.SonarpadServiceError):
                client._send({})

    def test_service_poll_and_lost_response_keep_one_key(self):
        from audio_describer.core.sonarpad_service import SonarpadServiceClient, SonarpadServiceError
        svc = SonarpadServiceClient.__new__(SonarpadServiceClient)
        svc._request_json = mock.Mock(side_effect=[SonarpadServiceError("generation_in_progress",503),
            SonarpadServiceError("gateway",502),{"usageMetadata":{"promptTokenCount":50}}])
        with mock.patch("time.sleep"), self.assertLogs(qwen_helpers.app_logger, level="INFO") as logs:
            svc.generate_prepared({"model":qwen_helpers.MODEL,"messages":["secret-prompt"]},qwen=True)
        self.assertEqual(len({c.kwargs["headers"]["X-Idempotency-Key"] for c in svc._request_json.call_args_list}),1)
        self.assertNotIn("secret-prompt"," ".join(logs.output))

    def test_diagnostics_follow_provider_without_changing_text_arguments(self):
        req = {"sonarpad_ai_service_url": "https://example.invalid", "gemini_model": qwen_helpers.MODEL}
        for model, label in ((qwen_helpers.MODEL, "Qwen"), ("gemini-3.8-flash", "Gemini")):
            bridge._configure_omni(dict(req, gemini_model=model))
            with self.assertLogs(bridge.app_logger, level="INFO") as logs:
                bridge.app_logger.info("Gemini request %s", "Gemini")
            self.assertTrue(logs.output[0].endswith(label + " request Gemini"))

    def test_failed_response_diagnostics_preserve_classification_and_privacy(self):
        import io
        import urllib.error
        from audio_describer.core.sonarpad_service import SonarpadServiceClient
        svc = SonarpadServiceClient.__new__(SonarpadServiceClient)
        svc.base_url, svc.session_token = "https://example.invalid", "private"
        for finish, expected in (("content_filter", "content_filter"), ("private", "-")):
            body = json.dumps({"error": {"message": "qwen_provider_error", "provider_status": 200,
                "cause": "unexpected_finish", "finish_reason": finish, "content_bytes": 4,
                "reasoning": "private"}, "usageMetadata": {"totalTokenCount": 48716}}).encode()
            error = urllib.error.HTTPError(svc.base_url, 422, "error", {}, io.BytesIO(body))
            with mock.patch("urllib.request.urlopen", side_effect=error), \
                    self.assertLogs(bridge.app_logger, level="INFO") as logs, \
                    self.assertRaises(qwen_helpers._QwenTransientError):
                qwen_helpers.QwenClient(svc)._send({"model":qwen_helpers.MODEL,"messages":["private"]})
            self.assertIn(f"cause=unexpected_finish finish={expected} content_bytes=4", logs.output[-1])
            self.assertIn("reported_tokens=48716", logs.output[-1])
            self.assertNotIn("private", " ".join(logs.output))

    def test_video_reuse_across_windows_and_expiry(self):
        import httpx
        src = self.file.with_name("clip.mkv")
        copy = src.with_name("other.mkv")
        src.write_bytes(b"first")
        copy.write_bytes(src.read_bytes())
        service = mock.Mock()
        service._request_json.side_effect = [
            {"upload_host":"https://bucket.oss-ap-southeast-1.aliyuncs.com", "fields":{},
             "name":f"file{i}.mkv", "reference":f"private-{i}"} for i in range(6)]
        files = qwen_helpers._Files(service)
        def part(path, mime="video/x-matroska"):
            video = files.upload(path, {"mime_type":mime})
            reference = files.urls[video.uri]
            files.delete(video.name)
            self.assertNotIn(video.uri, files.urls)
            return reference
        with mock.patch("httpx.post", return_value=httpx.Response(200)) as post, \
                mock.patch.object(qwen_helpers.time, "monotonic", return_value=10) as clock, \
                self.assertLogs(bridge.app_logger, level="INFO") as logs:
            self.assertEqual(part(src), "private-0")
            self.assertEqual(part(copy), "private-0")
            self.assertEqual(part(src), "private-0")
            self.assertEqual((post.call_count, service._request_json.call_count), (1,1))
            clock.return_value += 3601
            self.assertEqual(part(src), "private-1")
            src.write_bytes(b"other")
            self.assertEqual(part(src), "private-2")
            self.assertEqual(part(src, "video/mp4"), "private-3")
            files = qwen_helpers._Files(service)
            self.assertEqual(part(src, "video/mp4"), "private-4")
        self.assertIn("Qwen OSS reuse", " ".join(logs.output))
        self.assertNotIn("private-", " ".join(logs.output))

    def test_upload_policy_has_no_media_or_provider_credentials(self):
        import httpx
        src=self.file.with_name("clip.mp4")
        src.write_bytes(b"test media")
        service=mock.Mock()
        files=qwen_helpers._Files(service)
        service._request_json.return_value={"upload_host":"https://bucket.oss-ap-southeast-1.aliyuncs.com",
            "fields":{"Signature":"secret-signature"},"name":"abc.mp4","reference":"test-reference"}
        with mock.patch("httpx.post",return_value=httpx.Response(200)) as post, \
                self.assertLogs(qwen_helpers.app_logger,level="INFO") as logs:
            video=files.upload(src,{"mime_type":"video/mp4"})
        service._request_json.assert_called_once_with("POST","/v1/qwen/upload",{"mime_type":"video/mp4","bytes":10},timeout=60)
        self.assertNotIn("headers",post.call_args.kwargs)
        self.assertFalse(post.call_args.kwargs["follow_redirects"])
        self.assertEqual(files.urls[video.uri],"test-reference")
        self.assertNotIn("secret-signature"," ".join(logs.output))
        service._request_json.return_value["upload_host"]="https://example.invalid"
        with self.assertRaises(RuntimeError):
            files.upload(src,{"mime_type":"video/mp4"})

    def _tmdb_client(self, count):
        client = qwen_helpers.QwenClient(mock.Mock())
        client.files.urls["qwen://video"] = "oss://video"
        for i in range(count):
            ref = f"qwen://{i}"
            client.files.urls[ref] = f"oss://{i}"
            client.files.tmdb_portraits[ref] = (i + 1, f"https://image.tmdb.org/t/p/w185/{i}.jpg")
        return client

    def test_isolate_reject_and_reuse_replacement_in_next_video_request(self):
        import httpx
        from google.genai import types
        from audio_describer.core import tmdb_references

        client = self._tmdb_client(0)
        glossary = [{"name": str(i), "tmdb": {"person_id": i + 1, "actor_name": str(i),
                     "profile_image_url": f"https://image.tmdb.org/t/p/w185/{i}.jpg"}} for i in range(26)]
        calls = []

        def upload(file, config):
            key = Path(file).stem
            client.files.urls["qwen://" + key] = "oss://" + key
            return qwen_helpers.SimpleNamespace(uri="qwen://" + key, name=key)

        def send(body):
            parts = body["messages"][-1]["content"]
            images = [p["image_url"]["url"] for p in parts if "image_url" in p]
            video = [p["video_url"]["url"] for p in parts if "video_url" in p]
            calls.append((video, images))
            if "oss://12" in images or "oss://alt1" in images:
                error = {"error": {"code": "data_inspection_failed",
                                    "message": "Input image data may contain inappropriate content."}}
                qwen_helpers._check(httpx.Response(400, text="data: " + json.dumps(error)))
            return qwen_helpers._objectify({"candidates":[{"content":{"parts":[{"text":"OK"}]}}]})

        with mock.patch.object(tmdb_references, "download_image", side_effect=lambda url: Path(url)), \
                mock.patch.object(client.files, "upload", side_effect=upload), \
                mock.patch.object(qwen_helpers, "_alternative_portraits", return_value=["alt1.jpg", "alt2.jpg"]) as lookup, \
                mock.patch.object(client, "_send", side_effect=send):
            refs, _ = tmdb_references.prepare(client, glossary)
            client._sonarpad_character_references = refs
            clip = types.Part.from_uri(file_uri="qwen://video", mime_type="video/mp4")
            for _ in range(2):
                client.generate_content(qwen_helpers.MODEL, tmdb_references.with_references(client, ["prompt", clip]))
        lookup.assert_called_once_with(13, "https://image.tmdb.org/t/p/w185/12.jpg")
        self.assertIn(([], ["oss://12"]), calls)
        self.assertLessEqual(len(calls), 14)
        video_calls = [images for video, images in calls if video]
        self.assertEqual(len(video_calls), 3)
        expected = [f"oss://{i}" for i in range(26)]
        self.assertEqual(video_calls[0], expected)
        expected[12] = "oss://alt2"
        self.assertEqual(video_calls[1:], [expected, expected])
        self.assertTrue(all(video == ["oss://video"] for video, _ in calls if video))

    def test_only_confirmed_failed_portraits_are_omitted_if_no_alternatives(self):
        client = self._tmdb_client(6)
        with mock.patch.object(client, "_check_portraits",
                               side_effect=lambda urls: not {"oss://1", "oss://4"}.intersection(urls)), \
                mock.patch.object(qwen_helpers, "_alternative_portraits", return_value=[]):
            self.assertTrue(client._repair_portraits(list(client.files.tmdb_portraits)))
        self.assertEqual(client._omitted, {"qwen://1", "qwen://4"})
        parts = [{"text": "prompt"}, {"text": "Reference portrait of actor A"},
                 {"fileData": {"fileUri": "qwen://1", "mimeType": "image/jpeg"}},
                 {"text": "Reference portrait of actor B"},
                 {"fileData": {"fileUri": "qwen://2", "mimeType": "image/jpeg"}}]
        rendered = list(client._parts(parts))
        self.assertEqual(len(rendered), 3)
        self.assertEqual(rendered[1]["text"], "Reference portrait of actor B")
        self.assertEqual(rendered[2]["image_url"]["url"], "oss://2")

    def test_video_rejection_does_not_remove_valid_cast_or_loop(self):
        client = self._tmdb_client(3)
        media = [{"fileData": {"fileUri": "qwen://video", "mimeType": "video/mp4"}}]
        photos = [{"fileData": {"fileUri": ref, "mimeType": "image/jpeg"}}
                  for ref in client.files.tmdb_portraits]
        with mock.patch.object(client, "_send", side_effect=qwen_helpers._ImageRejected(400)) as send, \
                mock.patch.object(client, "_check_portraits", return_value=True) as check, \
                mock.patch.object(qwen_helpers, "_alternative_portraits") as lookup:
            for parts in (media, media + photos):
                with self.assertRaises(qwen_helpers._ImageRejected):
                    client.generate_content(qwen_helpers.MODEL, parts)
        self.assertEqual(send.call_count, 2)
        check.assert_called_once()
        lookup.assert_not_called()
        self.assertFalse(client._omitted)

    def test_alternatives_are_scoped_to_same_actor_and_official_tmdb_host(self):
        import httpx
        response = httpx.Response(200, request=httpx.Request("GET", "https://example.invalid"),
                                  json={"id": 13, "profiles": [{"file_path": path} for path in
                                        ["/original.jpg", "/../file.jpg", "https://other.invalid/img.jpg",
                                         "/alt.jpg", "/alt.jpg", "/second.jpg", "/third.jpg", "/extra.jpg"]]})
        with mock.patch.dict(os.environ, {"SONARPAD_ROUTE_CLIENT_TOKEN": "test"}), \
                mock.patch("httpx.get", return_value=response):
            prefix = "https://image.tmdb.org/t/p/w185/"
            self.assertEqual(list(qwen_helpers._alternative_portraits(13, prefix + "original.jpg")),
                             [prefix + f + ".jpg" for f in ("alt", "second", "third")])
            with self.assertRaises(ValueError):
                list(qwen_helpers._alternative_portraits(14, prefix + "original.jpg"))

    def test_only_video_moderation_enters_minute_recovery(self):
        import httpx

        payload = {"error": {"code": "data_inspection_failed",
                             "message": "Input video data may contain inappropriate content."}}
        line = "data: " + json.dumps(payload)
        with self.assertRaises(gemini_helpers.ContentBlockedError) as blocked:
            qwen_helpers._check(httpx.Response(400, text=line))
        self.assertEqual(blocked.exception.reason, "PROHIBITED_CONTENT")
        self.assertTrue(gemini_helpers.is_retryable_transient_error(blocked.exception))
        for msg in ("Input image data may contain inappropriate content.",
                    "Output video data may contain inappropriate content.", "Malformed input."):
            payload["error"]["message"] = msg
            with self.assertRaises(qwen_helpers.QwenHTTPError):
                qwen_helpers._check(httpx.Response(400, json=payload))

    def test_audio_video_400_retries_full_segment_before_minute_recovery(self):
        client = self._tmdb_client(0)
        stream = client.service.generate_prepared
        stream.side_effect = qwen_helpers.SonarpadServiceError("qwen_rejected_audio",422)
        with mock.patch.object(gemini_helpers, "_lazy_import_gemini_sdk"), \
                mock.patch.object(gemini_helpers.time, "sleep") as sleep:
            with self.assertRaises(gemini_helpers.ContentBlockedError) as blocked:
                gemini_helpers.generate_content_with_retry(
                    client, qwen_helpers.MODEL, ["prompt"], {},
                    prohibited_content_max_attempts=2,
                )
            self.assertEqual(blocked.exception.reason, "PROHIBITED_CONTENT")
            sleep.assert_called_once_with(5)
            self.assertEqual(stream.call_args_list, [stream.call_args_list[0]] * 2)

    def test_only_confirmed_mkv_decode_errors_request_host_mp4_fallback(self):
        contents = [{"fileData": {"fileUri": "qwen://video", "mimeType": "video/x-matroska"}}]
        client = self._tmdb_client(0)
        client.files.video_paths["qwen://video"] = "chunk.mkv"
        with mock.patch.object(gemini_helpers, "_lazy_import_gemini_sdk"), \
                mock.patch.object(gemini_helpers.time, "sleep") as sleep:
            client.service.generate_prepared.side_effect = qwen_helpers.SonarpadServiceError("qwen_invalid_video",422)
            with self.assertRaisesRegex(RuntimeError, "^QWEN_INVALID_MKV:") as error:
                gemini_helpers.generate_content_with_retry(client, qwen_helpers.MODEL, contents, {})
            sleep.assert_called_once_with(5)
            self.assertFalse(gemini_helpers.is_retryable_transient_error(error.exception))
            client.files.video_paths["qwen://video"] = "chunk.mp4"
            for _ in range(3):
                with self.assertRaises(qwen_helpers.QwenHTTPError) as error:
                    client.generate_content(qwen_helpers.MODEL, contents)
                self.assertTrue(gemini_helpers.is_retryable_transient_error(error.exception))

    def test_oversized_mkv_requests_smaller_host_chunks_before_upload(self):
        import httpx

        source = self.file.with_name("chunk.mkv")
        source.write_bytes(b"x" * (1024 * 1024 + 1))
        service = mock.Mock()
        service._request_json.side_effect = qwen_helpers.SonarpadServiceError("file_size_not_allowed",413)
        with mock.patch("httpx.post") as post, self.assertRaisesRegex(ValueError, "^QWEN_MKV_TOO_LARGE:"):
            qwen_helpers._Files(service).upload(source, {"mime_type": "video/x-matroska"})
        post.assert_not_called()

    def test_audio_rejection_retries_only_the_refused_upload_without_sound(self):
        import httpx

        self.file.write_text("qwen")
        source = self.file.with_name("sorgente è.mkv")
        minute = self.file.with_name("minute.mp4")
        silent = self.file.with_name("silent.mkv")
        for path in (source, minute, silent):
            path.write_bytes(b"test")
        bridge._configure_omni({"sonarpad_ai_service_url":"https://example.invalid", "gemini_model":qwen_helpers.MODEL, "chunks": [{"path": str(source)}]})
        env = {"SONARPAD_QWEN_MINUTE_PATH": str(minute), "SONARPAD_QWEN_VIDEO_ONLY_PATH": str(silent)}
        for path, index, mode in [(source, 1, "audio, video"), (minute, 0, "audio")]:
            client = self._tmdb_client(1)
            video = qwen_helpers.SimpleNamespace(uri="qwen://video", name="video", mime_type="video/mp4")
            with mock.patch.object(audio_describer, "_upload_and_wait_for_active", return_value=video), \
                    mock.patch.object(audio_describer, "_build_video_part", return_value={}):
                audio_describer._prepare_video_for_gemini(client, str(path), trusted_prepared_video=True)
            calls = []

            def send(body):
                calls.append(body["messages"][-1]["content"])
                if len(calls) == 1:
                    error = {"error": {"code": "data_inspection_failed",
                                       "message": f"Input {mode} data may contain inappropriate content."}}
                    qwen_helpers._check(httpx.Response(400, json=error))
                return "OK"

            def upload(file, config):
                self.assertEqual(file, str(silent))
                client.files.urls["qwen://silent"] = "oss://silent"
                return qwen_helpers.SimpleNamespace(uri="qwen://silent")

            contents = ["prompt", {"fileData": {"fileUri": "qwen://0", "mimeType": "image/jpeg"}},
                        {"fileData": {"fileUri": "qwen://video", "mimeType": "video/mp4"}}]
            with mock.patch.dict(os.environ, env), mock.patch.object(bridge, "_emit") as emit, \
                    mock.patch.object(bridge.sys.stdin, "readline", return_value="true\n"), \
                    mock.patch.object(client, "_send", side_effect=send), \
                    mock.patch.object(client.files, "upload", side_effect=upload) as put:
                for _ in range(2):
                    self.assertEqual(client.generate_content(qwen_helpers.MODEL, contents), "OK")
                emit.assert_called_once_with("QWEN_VIDEO_ONLY", index)
                put.assert_called_once()
            self.assertEqual([c[-1]["video_url"]["url"] for c in calls],
                             ["oss://video", "oss://silent", "oss://silent"])
            self.assertEqual(calls[0][:-1], calls[1][:-1])
            client.files.delete("video")
            self.assertNotIn("qwen://video", client.files.urls)

    def test_video_only_rejection_goes_directly_to_minute_recovery(self):
        import httpx

        for accepted in (True, False):
            client = self._tmdb_client(1)
            client.files.video_paths["qwen://video"] = "chunk.mkv"
            client.files.urls["qwen://silent"] = "oss://silent"
            silent = qwen_helpers.SimpleNamespace(uri="qwen://silent")
            config_model.configure({"qwen_video_only": lambda _: "silent.mkv"})
            contents = ["prompt", {"fileData": {"fileUri": "qwen://0", "mimeType": "image/jpeg"}},
                        {"fileData": {"fileUri": "qwen://video", "mimeType": "video/mp4"},
                         "videoMetadata": {"startOffset": "10s", "endOffset": "20s"}}]
            calls = []

            def send(body):
                calls.append(body["messages"][-1]["content"])
                if accepted and len(calls) == 2:
                    return "OK"
                kind = "audio" if len(calls) == 1 else "video"
                payload = {"error": {"code": "data_inspection_failed",
                                     "message": f"Input {kind} data may contain inappropriate content."}}
                qwen_helpers._check(httpx.Response(400, json=payload))

            with self.subTest(accepted=accepted), mock.patch.object(client, "_send", side_effect=send), \
                    mock.patch.object(client.files, "upload", return_value=silent) as upload:
                if accepted:
                    self.assertEqual(client.generate_content(qwen_helpers.MODEL, contents), "OK")
                else:
                    for _ in range(2):
                        with self.assertRaises(gemini_helpers.ContentBlockedError) as error:
                            client.generate_content(qwen_helpers.MODEL, contents)
                        self.assertFalse(gemini_helpers.is_retryable_transient_error(error.exception))
                upload.assert_called_once()
            self.assertEqual(len(calls), 2)
            self.assertEqual(calls[0][2], {"type": "video_url", "video_url": {"url": "oss://video"}})
            self.assertEqual(calls[1][2], {"type": "video_url", "video_url": {"url": "oss://silent"}})
            self.assertEqual(calls[0][:2] + calls[0][3:], calls[1][:2] + calls[1][3:])
            client.files.delete("video")
            self.assertFalse(client.files.video_only)

    def test_minute_protocol_requires_host_acknowledgement(self):
        bridge._configure_omni({"sonarpad_ai_service_url":"https://example.invalid", "gemini_model":qwen_helpers.MODEL})
        minute = config_model.get_setting("qwen_minute")
        path = self.file.with_name("minute.mp4")
        path.write_bytes(b"clip")
        with mock.patch.dict(os.environ, {"SONARPAD_QWEN_MINUTE_PATH": str(path)}), \
                mock.patch.object(bridge, "_emit") as emit, \
                mock.patch.object(bridge.sys.stdin, "readline", side_effect=["true\n", "false\n"]):
            self.assertEqual(minute(25, 60.0, 120.0), str(path))
            emit.assert_called_once_with("QWEN_MINUTE", {"chunk": 25, "start_sec": 60.0, "end_sec": 120.0})
            with self.assertRaises(RuntimeError):
                minute(25, 120.0, 180.0)
        self.file.write_text("gemini")
        bridge._configure_omni({})
        self.assertIsNone(config_model.get_setting("qwen_minute"))

    def test_qwen_resume_skips_only_refused_minute_and_saves_next_chunk(self):
        from contextlib import ExitStack

        ad = audio_describer
        source = self.file.with_name("chunk.mkv")
        source.write_bytes(b"test")
        cuts = mock.Mock(return_value="minute.mp4")
        blocked = ad.ContentBlockedError("blocked", reason="SAFETY")
        settings = {"application_language": "it", "enable_character_glossary": False,
                    "description_coverage_mode": "standard", "use_qwen": True, "qwen_minute": cuts}
        with ExitStack() as stack:
            stack.enter_context(mock.patch.object(config_model, "get_setting", side_effect=settings.get))
            stack.enter_context(mock.patch.object(ad.gemini, "get_gemini_client", return_value=object()))
            stack.enter_context(mock.patch.object(ad.gemini, "validate_model_for_generate_content",
                                                  return_value=qwen_helpers.MODEL))
            for name in ("build_generation_config", "save_raw_ai_output", "log_token_usage"):
                stack.enter_context(mock.patch.object(ad.gemini, name, return_value=None))
            prepare = stack.enter_context(mock.patch.object(ad, "_prepare_video_for_gemini",
                                                             return_value=("part", None)))
            stack.enter_context(mock.patch.object(ad.gemini, "generate_content_with_retry",
                side_effect=[blocked, object(), blocked, blocked, object(), object(), object()]))
            stack.enter_context(mock.patch.object(ad.gemini, "process_gemini_response", return_value=("{}", True)))
            stack.enter_context(mock.patch.object(ad, "_parse_with_optional_json_repair",
                side_effect=[([("00:01", "00:02", text)], []) for text in
                             ("Primo.", "Terzo.", "Coda.", "Successivo.")]))
            for name in ("_correct_description_language", "_correct_glossary_language"):
                stack.enter_context(mock.patch.object(ad, name, side_effect=lambda c, m, d, s: (d, None)))
            stack.enter_context(mock.patch.object(ad, "_recover_large_chunk_gaps",
                side_effect=lambda **kw: (kw["descriptions"], None)))
            checkpoint = mock.Mock()
            chunks = [{"path": str(source), "start_sec": start, "end_sec": end}
                      for start, end in [(0, 180), (180, 364), (364, 430)]]
            ad.generate_descriptions_chunked(
                str(source), 180, dialogue_intervals=[], prepared_chunks=chunks, total_duration_override=430,
                resume_completed_chunks=1, resume_descriptions=[{"start_sec": 2, "end_sec": 4, "text": "Prima."}],
                checkpoint_callback=checkpoint)
        self.assertEqual(cuts.call_args_list, [mock.call(2, 0, 60), mock.call(2, 60, 120),
                                               mock.call(2, 120, 180), mock.call(2, 180, 184)])
        self.assertEqual([call.args[1] for call in prepare.call_args_list],
                         [str(source)] + ["minute.mp4"] * 4 + [str(source)])
        for call in prepare.call_args_list[1:5]:
            self.assertIsNone(call.kwargs["start_offset_sec"])
            self.assertIsNone(call.kwargs["end_offset_sec"])
        self.assertEqual([call.args[:2] for call in checkpoint.call_args_list], [(2, 3), (3, 3)])
        self.assertEqual([r[0] for r in checkpoint.call_args.args[2]], [2, 181, 301, 361, 365])

    def test_refused_qwen_restart_keeps_previously_accepted_interval(self):
        from contextlib import ExitStack

        ad = audio_describer
        cutter = mock.Mock(return_value="minute.mp4")
        blocked = ad.ContentBlockedError("blocked", reason="SAFETY")
        settings = {"application_language": "it", "use_qwen": True, "qwen_minute": cutter}
        with ExitStack() as stack:
            stack.enter_context(mock.patch.object(config_model, "get_setting", side_effect=settings.get))
            stack.enter_context(mock.patch.object(ad, "_prepare_video_for_gemini", return_value=("part", None)))
            stack.enter_context(mock.patch.object(ad.gemini, "generate_content_with_retry",
                side_effect=[object(), blocked, object(), blocked, blocked, object()]))
            stack.enter_context(mock.patch.object(ad.gemini, "process_gemini_response", return_value=("{}", True)))
            stack.enter_context(mock.patch.object(ad, "_parse_with_optional_json_repair",
                return_value=([("00:01", "00:02", "Scena.")], [])))
            for name in ("_correct_description_language", "_correct_glossary_language"):
                stack.enter_context(mock.patch.object(ad, name, side_effect=lambda c, m, d, s: (d, None)))
            for name in ("build_generation_config", "save_raw_ai_output", "log_token_usage"):
                stack.enter_context(mock.patch.object(ad.gemini, name, return_value=None))
            rows, _, _ = ad._generate_blocked_chunk_by_minutes(
                client=object(), model_name=qwen_helpers.MODEL, video_path="movie.mp4",
                prepared_chunk_path="chunk.mkv", chunk_start=390, chunk_end=570,
                chunk_number=3, total_chunks=8, clipped_windows=[], intensive_slots=[],
                extended_anchors=[], intensive_mode=False, extended_mode=False, user_prompt="",
                character_continuity={}, prior_descriptions=[], status_update_callback=lambda _: None,
                clip_ranges=[(390, 415), (415, 450), (450, 570)])
        self.assertEqual(cutter.call_args_list, [mock.call(3, 25, 85), mock.call(3, 85, 145),
                                                 mock.call(3, 145, 180)])
        self.assertEqual([r[0] for r in rows], [391, 416, 536])

    def test_media_references_and_recovery_window(self):
        client = qwen_helpers.QwenClient(mock.Mock())
        client.files.urls.update({"qwen://photo": "oss://photo", "qwen://clip": "oss://video"})
        parts = [
            {"text": "prompt"},
            {"fileData": {"fileUri": "qwen://photo", "mimeType": "image/jpeg"}},
            {"fileData": {"fileUri": "qwen://clip", "mimeType": "video/mp4"},
             "videoMetadata": {"startOffset": "60s", "endOffset": "120s"}},
        ]
        out = list(client._parts(parts))
        self.assertEqual(out[0]["text"], "prompt")
        self.assertEqual(out[1]["image_url"]["url"], "oss://photo")
        self.assertEqual(out[2]["video_url"]["url"], "oss://video")
        self.assertIn("60s to 120s", out[3]["text"])
        client.files.delete("clip")
        with self.assertRaises(ValueError):
            list(client._parts(parts))
