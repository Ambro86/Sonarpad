import sys
import tempfile
import unittest
from pathlib import Path
from contextlib import ExitStack
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "audio_description_runtime"))
from audio_describer.core import audio_describer as ad
from audio_describer.core import sonarpad_service as service


class SharedSegmentTests(unittest.TestCase):
    def setUp(self):
        stack = ExitStack()
        self.addCleanup(stack.close)
        path = Path(stack.enter_context(tempfile.TemporaryDirectory())) / "segment.mkv"
        path.write_bytes(b"fixture")
        self.client = SimpleNamespace(files=mock.Mock())
        self.files = self.client.files
        self.files.upload.side_effect = [
            SimpleNamespace(name=name, uri="https://example.invalid/"+name,
                            state="ACTIVE", mime_type="video/x-matroska")
            for name in ("files/first", "files/new")
        ]
        self.options = dict(client=self.client, model_name="test", video_path="movie.mkv",
            prepared_chunk_path=str(path), chunk_start=390, chunk_end=570, chunk_number=3,
            total_chunks=8, clipped_windows=[], intensive_slots=[], extended_anchors=[],
            intensive_mode=False, extended_mode=False, user_prompt="", character_continuity={},
            prior_descriptions=[], status_update_callback=lambda _: None)
        stack.enter_context(mock.patch.object(ad.config_model, "get_setting", side_effect={"application_language":"it"}.get))
        stack.enter_context(mock.patch.object(ad.gemini, "_lazy_import_gemini_sdk"))
        stack.enter_context(mock.patch.object(ad.gemini, "types", SimpleNamespace(
            Part=SimpleNamespace, FileData=SimpleNamespace, VideoMetadata=SimpleNamespace)))
        for name in ("build_generation_config", "save_raw_ai_output", "log_token_usage"):
            stack.enter_context(mock.patch.object(ad.gemini, name, return_value=None))
        self.send = stack.enter_context(mock.patch.object(ad.gemini, "generate_content_with_retry"))
        stack.enter_context(mock.patch.object(ad.gemini, "process_gemini_response", return_value=("", False)))

    def windows(self):
        parts = [service._jsonable(c.kwargs["contents"][1]) for c in self.send.call_args_list]
        return [(p["fileData"]["fileUri"].split("/")[-1], p["videoMetadata"]["startOffset"],
                 p["videoMetadata"]["endOffset"]) for p in parts]

    def test_personal_gemini_reuses_file_with_fresh_offsets(self):
        ad._generate_blocked_chunk_by_minutes(**self.options, clip_ranges=[(390,484.725),(484.725,570)])
        self.assertEqual(self.windows(), [("first","0.0s","94.725s"),("first","94.725s","180.0s")])
        self.files.upload.assert_called_once()
        self.files.delete.assert_called_once_with(name="files/first")

    def test_service_upload_and_cleanup_once_for_gemini_and_vertex(self):
        for name in ("files/gemini", "files/sp-vertex"):
            with self.subTest(name=name):
                svc = service.SonarpadServiceClient.__new__(service.SonarpadServiceClient)
                svc._uploads = {}
                svc.direct_google_upload = mock.Mock(return_value=name)
                svc._request_json = mock.Mock(side_effect=[
                    {"upload_id":"u1", "upload_url":"https://example.invalid/bytes"},
                    {"file_uri":"https://example.invalid/"+name, "state":"ACTIVE"}, {}])
                self.client.files = service._FilesApi(svc)
                self.send.reset_mock()
                ad._generate_blocked_chunk_by_minutes(**self.options)
                svc.direct_google_upload.assert_called_once()
                self.assertEqual([c.args[1] for c in svc._request_json.call_args_list],
                    ["/v1/upload/start","/v1/upload/complete","/v1/upload/delete"])
                self.assertEqual(self.windows(), [(name.split("/")[-1], f"{t}.0s", f"{t+60}.0s")
                                                   for t in (0,60,120)])
                self.assertFalse(svc._uploads)

    def test_expired_upload_refreshes_current_window_only(self):
        self.send.side_effect = [object(), service.SonarpadServiceError("file_not_owned_by_user",403),
                                 object(),object()]
        ad._generate_blocked_chunk_by_minutes(**self.options)
        self.assertEqual(self.windows(), [("first","0.0s","60.0s"),("first","60.0s","120.0s"),
                                          ("new","60.0s","120.0s"),("new","120.0s","180.0s")])
        self.assertEqual(self.files.upload.call_count, 2)
        self.assertCountEqual(self.files.delete.call_args_list,
                              [mock.call(name="files/first"),mock.call(name="files/new")])

    def test_stale_reference_retry_is_bounded(self):
        error = RuntimeError("File files/first has expired")
        self.send.side_effect = [object(),error,error]
        with self.assertRaises(RuntimeError):
            ad._generate_blocked_chunk_by_minutes(**self.options)
        self.assertEqual(self.files.upload.call_count, 2)
        self.assertEqual(self.files.delete.call_count, 2)

    def test_cancellation_releases_upload(self):
        self.send.side_effect = [object(), ad.gemini.GeminiRetryCancelledError("cancelled")]
        with self.assertRaises(ad.gemini.GeminiRetryCancelledError):
            ad._generate_blocked_chunk_by_minutes(**self.options)
        self.files.upload.assert_called_once()
        self.files.delete.assert_called_once_with(name="files/first")

    def test_borrowed_upload_is_released_only_by_full_chunk_owner(self):
        upload = SimpleNamespace(name="files/full", uri="https://example.invalid/full", mime_type="video/mp4")
        ad._generate_blocked_chunk_by_minutes(**self.options, existing_upload=upload)
        self.assertEqual([w[0] for w in self.windows()], ["full"]*3)
        self.files.upload.assert_not_called()
        self.files.delete.assert_not_called()


class NarrationRestartTests(unittest.TestCase):
    def test_short_pause_after_long_dialogue_uses_description_threshold(self):
        # Regression: the two laughter descriptions fit before the old 3s restart.
        intervals = [(225.335, 311.656), (313.996, 315.284), (317.692, 318.524)]
        for minimum in (1.5, 2.0):
            self.assertEqual(
                ad._narration_restart_ranges(intervals, 360.996, 183.56, 360.996, minimum),
                [(183.56, 311.656), (311.656, 360.996)],
            )
        self.assertEqual(
            ad._narration_restart_ranges(intervals, 360.996, 183.56, 360.996, 2.5),
            [(183.56, 318.524), (318.524, 360.996)],
        )

    def test_capri_36_second_gap_restarts_before_the_boat_description(self):
        self.assertEqual(
            ad._narration_restart_ranges([(1147.216, 1183.840)], 1261.511,
                                        1080.664, 1261.511, 1.5),
            [(1080.664, 1183.840), (1183.840, 1261.511)],
        )

    def test_threshold_and_short_pauses(self):
        self.assertEqual(ad._narration_restart_ranges([(10,45)], 180, 0, 180, 3.0), [(0,45),(45,180)])
        self.assertIsNone(ad._narration_restart_ranges([(10,44.99)], 180, 0, 180, 3.0))
        self.assertEqual(ad._narration_restart_ranges([(10,30),(31,50),(52,65)],180,0,180,3.0), [(0,65),(65,180)])

    def test_normal_chunks_and_existing_boundaries_unchanged(self):
        for intervals, start, end in [([],0,180), ([(0,180)],0,180),
                                      ([(10,30),(34,65)],0,180),
                                      ([(10,55)],55,180), ([(10,55)],40,180),
                                      ([(10,55)],0,57)]:
            self.assertIsNone(ad._narration_restart_ranges(intervals,180,start,end,3.0))

    def test_existing_clipping_path_uses_original_file_and_exact_offsets(self):
        settings = {"application_language":"it", "enable_character_glossary":False}
        with ExitStack() as stack:
            stack.enter_context(mock.patch.object(ad.config_model,"get_setting",side_effect=settings.get))
            prepare = stack.enter_context(mock.patch.object(ad,"_prepare_video_for_gemini", return_value=("part",None)))
            stack.enter_context(mock.patch.object(ad.gemini,"generate_content_with_retry", return_value=object()))
            stack.enter_context(mock.patch.object(ad.gemini,"process_gemini_response",return_value=("{}",True)))
            stack.enter_context(mock.patch.object(ad,"_parse_with_optional_json_repair",
                side_effect=[([("00:01","00:02","Prima.")],[]),([("00:01","00:02","Dopo.")],[])]))
            stack.enter_context(mock.patch.object(ad,"_correct_description_language",side_effect=lambda c,m,d,s:(d,None)))
            stack.enter_context(mock.patch.object(ad,"_correct_glossary_language",side_effect=lambda c,m,d,s:(d,None)))
            for name in ("build_generation_config","save_raw_ai_output","log_token_usage"):
                stack.enter_context(mock.patch.object(ad.gemini,name,return_value=None))
            statuses = []
            descriptions, _, _ = ad._generate_blocked_chunk_by_minutes(
                client=object(),model_name="test",video_path="movie.mp4",
                prepared_chunk_path="existing.mkv",chunk_start=390,chunk_end=570,
                chunk_number=3,total_chunks=8,clipped_windows=[],intensive_slots=[],
                extended_anchors=[],intensive_mode=False,extended_mode=False,
                user_prompt="",character_continuity={},prior_descriptions=[],
                status_update_callback=statuses.append,
                clip_ranges=[(390,484.7256875),(484.7256875,570)])
            self.assertEqual(descriptions, [(391,392,"Prima."),(485.7256875,486.7256875,"Dopo.")])
            self.assertEqual(prepare.call_count,2)
            self.assertEqual(prepare.call_args_list[0].args[1],"existing.mkv")
            self.assertEqual(prepare.call_args_list[1].args[1],"existing.mkv")
            self.assertEqual(prepare.call_args_list[0].kwargs["start_offset_sec"],0)
            self.assertAlmostEqual(prepare.call_args_list[0].kwargs["end_offset_sec"],94.7256875)
            self.assertAlmostEqual(prepare.call_args_list[1].kwargs["start_offset_sec"],94.7256875)
            self.assertEqual(prepare.call_args_list[1].kwargs["end_offset_sec"],180)
            self.assertFalse(any("blocked" in s for s in statuses))

    def test_blocked_custom_segment_uses_minutes_without_repeating_neighbors(self):
        settings = {"application_language": "it", "enable_character_glossary": False}
        original_ranges = [(390, 415), (415, 550), (550, 570)]
        blocked = ad.ContentBlockedError("blocked", reason="PROHIBITED_CONTENT")
        with ExitStack() as stack:
            stack.enter_context(mock.patch.object(ad.config_model, "get_setting", side_effect=settings.get))
            prepare = stack.enter_context(mock.patch.object(ad, "_prepare_video_for_gemini", return_value=("part", None)))
            generate = stack.enter_context(mock.patch.object(ad.gemini, "generate_content_with_retry",
                side_effect=[object(), blocked, object(), blocked, blocked, object(), object()]))
            stack.enter_context(mock.patch.object(ad.gemini, "process_gemini_response", return_value=("{}", True)))
            stack.enter_context(mock.patch.object(ad, "_parse_with_optional_json_repair",
                return_value=([("00:01", "00:02", "Scena.")], [])))
            stack.enter_context(mock.patch.object(ad, "_correct_description_language", side_effect=lambda c,m,d,s:(d,None)))
            stack.enter_context(mock.patch.object(ad, "_correct_glossary_language", side_effect=lambda c,m,d,s:(d,None)))
            for name in ("build_generation_config", "save_raw_ai_output", "log_token_usage"):
                stack.enter_context(mock.patch.object(ad.gemini, name, return_value=None))
            descriptions, _, _ = ad._generate_blocked_chunk_by_minutes(
                client=object(), model_name="test", video_path="movie.mp4",
                prepared_chunk_path="existing.mkv", chunk_start=390, chunk_end=570,
                chunk_number=3, total_chunks=8, clipped_windows=[], intensive_slots=[],
                extended_anchors=[], intensive_mode=False, extended_mode=False,
                user_prompt="", character_continuity={}, prior_descriptions=[],
                status_update_callback=lambda _: None, clip_ranges=original_ranges)
            self.assertEqual([(c.kwargs["start_offset_sec"], c.kwargs["end_offset_sec"])
                              for c in prepare.call_args_list],
                             [(0,25),(25,160),(25,85),(85,145),(145,160),(160,180)])
            self.assertEqual([d[0] for d in descriptions], [391,416,536,551])
            self.assertEqual(generate.call_count, 7)
            self.assertEqual(original_ranges, [(390,415),(415,550),(550,570)])
            self.assertTrue(all(c.args[1] == "existing.mkv" for c in prepare.call_args_list))

    def test_full_chunk_safety_response_uses_minute_fallback(self):
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            video = Path(directory) / "original.mkv"
            video.write_bytes(b"x")
            stack.enter_context(mock.patch.object(ad.config_model, "get_setting", side_effect={
                "description_coverage_mode": "standard", "intensive_min_silence_seconds": 3.0,
            }.get))
            stack.enter_context(mock.patch.object(ad.gemini, "get_gemini_client", return_value=object()))
            stack.enter_context(mock.patch.object(ad.gemini, "validate_model_for_generate_content", return_value="test"))
            for name in ("build_generation_config", "generate_content_with_retry", "save_raw_ai_output", "log_token_usage"):
                stack.enter_context(mock.patch.object(ad.gemini, name, return_value=None))
            stack.enter_context(mock.patch.object(ad, "_prepare_video_for_gemini", return_value=("part", None)))
            stack.enter_context(mock.patch.object(ad.gemini, "process_gemini_response",
                side_effect=ad.ContentBlockedError("blocked", reason="SAFETY")))
            fallback = stack.enter_context(mock.patch.object(ad, "_generate_blocked_chunk_by_minutes",
                return_value=([(5, 7, "Una strada.")], [], [])))
            checkpoint = mock.Mock()
            ad.generate_descriptions_chunked(
                str(video), 180, dialogue_intervals=[],
                prepared_chunks=[{"path": str(video), "start_sec": 0, "end_sec": 180}],
                total_duration_override=180, checkpoint_callback=checkpoint)
            fallback.assert_called_once()
            self.assertNotIn("clip_ranges", fallback.call_args.kwargs)
            self.assertEqual(checkpoint.call_args.args[:2], (1, 1))

    def test_generation_reuses_existing_path_and_preserves_checkpoint_layout(self):
        settings = {"enable_character_glossary":False,
                    "enable_extended_audio_description":False,
                    "description_coverage_mode":"standard",
                    "intensive_min_silence_seconds":3.0}
        with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
            video = Path(directory)/"original.mkv"
            video.write_bytes(b"x")
            stack.enter_context(mock.patch.object(ad.config_model,"get_setting",side_effect=settings.get))
            stack.enter_context(mock.patch.object(ad.gemini,"get_gemini_client",return_value=object()))
            stack.enter_context(mock.patch.object(ad.gemini,"validate_model_for_generate_content",return_value="test"))
            stack.enter_context(mock.patch.object(ad.gemini,"build_generation_config",return_value=None))
            prepare = stack.enter_context(mock.patch.object(ad,"_prepare_video_for_gemini"))
            fallback = stack.enter_context(mock.patch.object(ad,"_generate_blocked_chunk_by_minutes",
                return_value=([(56,58,"Una strada.")],[],[])))
            checkpoint = mock.Mock()
            ad.generate_descriptions_chunked(
                str(video),180,dialogue_intervals=[(10,55)],
                prepared_chunks=[{"path":str(video),"start_sec":0,"end_sec":180}],
                total_duration_override=180,checkpoint_callback=checkpoint)
            prepare.assert_not_called()
            fallback.assert_called_once()
            self.assertEqual(fallback.call_args.kwargs["clip_ranges"],[(0,55),(55,180)])
            self.assertEqual(checkpoint.call_args.args[:2],(1,1))
