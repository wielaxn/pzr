"""Self-tests for tools/audio/silence.py, the guard that keeps a launched client from reaching the owner's speakers.

Run: python3 -m unittest tests/test_audio_silence.py
"""
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools" / "audio"))

import silence  # noqa: E402


class SilenceGuard(unittest.TestCase):
    def test_a_start_without_the_variable_is_refused(self):
        with self.assertRaises(silence.SilenceError) as caught:
            silence.require_silent_audio({"HOME": "/x"}, "launcher")
        self.assertIn("PZR_AUDIO", str(caught.exception))

    def test_the_modes_that_can_make_sound_are_refused(self):
        for mode in ("live", "auto", "fallback", "loud", ""):
            with self.assertRaises(silence.SilenceError, msg=mode):
                silence.require_silent_audio({"PZR_AUDIO": mode})

    def test_the_silent_modes_pass_in_any_letter_case(self):
        for mode in ("off", "nosound", "NoSound", " off "):
            silence.require_silent_audio({"PZR_AUDIO": mode})

    def test_the_client_environment_is_silent_and_the_input_is_left_alone(self):
        source = {"DISPLAY": ":9"}
        made = silence.silent_client_env(source)
        self.assertEqual(made["PZR_AUDIO"], "nosound")
        self.assertEqual(made["DISPLAY"], ":9")
        self.assertNotIn("PZR_AUDIO", source)
        silence.require_silent_audio(made)

    def test_a_dangerous_inherited_value_is_replaced_and_a_silent_one_kept(self):
        self.assertEqual(silence.silent_client_env({"PZR_AUDIO": "live"})["PZR_AUDIO"], "nosound")
        self.assertEqual(silence.silent_client_env({"PZR_AUDIO": "off"})["PZR_AUDIO"], "off")

    def test_only_silent_modes_can_be_asked_for(self):
        with self.assertRaises(silence.SilenceError):
            silence.silent_client_env({}, mode="live")


if __name__ == "__main__":
    unittest.main()
