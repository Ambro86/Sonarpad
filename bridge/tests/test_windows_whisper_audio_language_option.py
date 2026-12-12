import json
import re
import sys
import unittest
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "bridge"))
import faster_whisper_bridge as whisper


class WindowsWhisperAudioLanguageOptionTests(unittest.TestCase):
    def test_settings_store_explicit_audio_language_instead_of_auto_detection_flag(self):
        source = (ROOT / "src" / "settings.rs").read_text(encoding="utf-8")
        self.assertIn("pub whisper_audio_language: String", source)
        self.assertIn("whisper_audio_language: String::new()", source)
        self.assertNotIn("whisper_keep_original_language", source)

    def test_options_use_combobox_with_all_sonarpad_languages(self):
        source = (ROOT / "src" / "app_windows" / "options_window.rs").read_text(
            encoding="utf-8"
        )
        self.assertIn("label_whisper_audio_language", source)
        self.assertIn("combo_whisper_audio_language", source)
        self.assertIn("WC_COMBOBOXW", source)
        self.assertIn("CBS_DROPDOWNLIST", source)
        self.assertIn("settings.whisper_audio_language =", source)
        self.assertIn("label_dictation_language", source)
        self.assertIn("combo_dictation_language", source)
        self.assertIn("settings.dictation_language =", source)
        self.assertNotIn("whisper_keep_original_language", source)
        self.assertIn("for code in TRANSCRIPTION_LANGUAGES", source)
        bridge = (ROOT / "src/tools/faster_whisper_bridge.rs").read_text(encoding="utf-8")
        catalog = bridge.split("const TRANSCRIPTION_LANGUAGES:", 1)[1].split("= &[", 1)[1].split("];", 1)[0]
        codes = re.findall(r'"([^"]+)"', catalog)
        self.assertEqual(len(codes), len(set(codes)))
        self.assertIn("he", codes)
        for path in (ROOT / "i18n").glob("*.json"):
            labels = json.loads(path.read_text(encoding="utf-8"))
            for code in codes:
                self.assertTrue(labels.get(f"voice.lang.{code}"), (path.name, code))

    def test_multilingual_recording_does_not_affect_next_fixed_language_request(self):
        model = Mock()
        model.transcribe.return_value = ([], SimpleNamespace(language="en"))
        with patch.object(whisper, "audio_duration_seconds", return_value=15):
            whisper.transcribe_input(model, __file__, "", False, multilingual=True)
            whisper.transcribe_input(model, __file__, "tr", False)
        first, second = model.transcribe.call_args_list
        self.assertIsNone(first.kwargs["language"])
        self.assertTrue(first.kwargs["multilingual"])
        self.assertEqual(second.kwargs["language"], "tr")
        self.assertFalse(second.kwargs["multilingual"])

    def test_long_recording_keeps_detecting_languages_after_first_chunk(self):
        model = Mock()
        model.transcribe.side_effect = [
            ([SimpleNamespace(text=text, start=1, end=2)], SimpleNamespace(language=lang))
            for text, lang in [("Merhaba", "tr"), ("Hello", "en")]
        ]
        chunk = SimpleNamespace(shape=(900 * whisper.WHISPER_SAMPLE_RATE,))
        with patch.object(whisper, "audio_duration_seconds", return_value=1800), \
             patch.object(whisper, "iter_resampled_audio_chunks", return_value=[(chunk, 0), (chunk, 900)]), \
             patch("builtins.print"):
            result = whisper.transcribe_input(model, __file__, "", True, multilingual=True)
        self.assertEqual(result["text"], "[00:01] Merhaba\n[15:01] Hello")
        for call in model.transcribe.call_args_list:
            self.assertTrue(call.kwargs["multilingual"])
            self.assertIsNone(call.kwargs["language"])

    def test_every_interface_language_has_audio_language_label(self):
        files = sorted((ROOT / "i18n").glob("*.json"))
        self.assertEqual(19, len(files))
        for path in files:
            data = json.loads(path.read_text(encoding="utf-8"))
            self.assertIn("options.label.whisper_audio_language", data, path.name)
            self.assertTrue(data.get("options.label.dictation_language"), path.name)
            self.assertNotEqual(data["options.label.dictation_language"],
                                data["options.label.whisper_audio_language"], path.name)
            self.assertTrue(data.get("options.label.whisper_multilingual"), path.name)
            self.assertNotIn("options.label.whisper_keep_original_language", data, path.name)


if __name__ == "__main__":
    unittest.main()
