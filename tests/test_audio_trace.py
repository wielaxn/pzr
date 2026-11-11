"""Tests of the audio call trace: the format reader, checks, summary and canonical form (tools/audio/audio_trace.py, trace_summary.py), the stub generator
and, where the install and a C compiler exist, the preloaded shim itself on a short no-sound FMOD session.

Run: python3 -m unittest tests/test_audio_trace.py
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO / "tools" / "audio"))
sys.path.insert(0, str(REPO / "tools" / "audio" / "trace_shim"))

import audio_trace as T  # noqa: E402
import gen_stubs  # noqa: E402
import trace_summary  # noqa: E402


def call(n, fn, ms, fr, a=None, o=None, name=None, r=0, **extra):
    row = {"k": "call", "n": n, "t": ms * 1000, "ms": ms, "fr": fr, "th": 1, "fn": "FMOD_" + fn, "a": a or [], "r": r, "us": 1}
    if o is not None:
        row["o"] = o
    if name:
        row["name"] = name
    row.update(extra)
    return row


def sample_rows():
    """A small session: start-up, two phases, one click event, a volume command and a listener count repeated every frame."""
    rows = [{"k": "header", "format": T.FORMAT, "producer": "stock", "pid": 1, "start_unix_ms": 1000},
            {"k": "info", "what": "output_forced", "output": "NOSOUND", "result": 0, "fmod_version": "2.03.09", "fmod_build": 1, "ms": 1000},
            {"k": "info", "what": "output_type", "output": 2, "ms": 1001},
            call(1, "Studio_System_LoadBankFile", 1002, 0, ["studio#1", "a.bank", 0], ["bank#1"], "a.bank"),
            call(2, "Studio_EventDescription_GetPath", 1003, 0, ["desc#1", 256, 256], ["event:/UI/Click", 15])]
    ms, frame = 1010, 0
    for index in range(130):
        rows.append(call(10 + index, "Studio_System_Update", ms, frame, ["studio#1"]))
        rows.append(call(500 + index, "Studio_System_SetNumListeners", ms, frame, ["studio#1", 1]))
        if index == 30:
            rows.append(call(2000, "Studio_EventDescription_CreateInstance", ms, frame, ["desc#1"], ["inst#1"], "event:/UI/Click"))
            rows.append(call(2001, "Studio_EventInstance_Start", ms, frame, ["inst#1"], None, "event:/UI/Click"))
            rows.append(call(2002, "Studio_EventInstance_SetParameterByName", ms, frame, ["inst#1", "Pitch", 0.5, False], None, "event:/UI/Click"))
        if index == 60:
            rows.append(call(2003, "Studio_VCA_SetVolume", ms, frame, ["vca#1", 0.25], None, "vca:/Settings_Sfx"))
            rows.append(call(2004, "Studio_System_SetParameterByID", ms, frame, ["studio#1", [1, 2], 0.0, False], None, None, param="Rain"))
        if index == 90:
            rows.append(call(2005, "Studio_EventInstance_Release", ms, frame, ["inst#1"], None, "event:/UI/Click"))
        ms += 16
        frame += 1
    rows += [{"k": "mark", "name": "idle_start", "ms": 1010, "gf": 10}, {"k": "mark", "name": "idle_end", "ms": 1500, "gf": 40},
             {"k": "mark", "name": "click_start", "ms": 1500, "gf": 40}, {"k": "mark", "name": "click_end", "ms": 3000, "gf": 130}]
    return rows


def write_trace(folder, rows):
    path = Path(folder) / "trace.jsonl"
    path.write_text("".join(json.dumps(r) + "\n" for r in rows))
    return path


class TraceFormat(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="trace-test-")
        self.addCleanup(shutil.rmtree, self.folder, True)
        self.trace = T.read_trace(write_trace(self.folder, sample_rows()))

    def test_reads_every_kind_of_line(self):
        self.assertEqual(self.trace.header["format"], T.FORMAT)
        self.assertEqual(len(self.trace.marks), 4)
        self.assertEqual(len(self.trace.infos), 2)
        self.assertEqual(len(T.update_calls(self.trace)), 130)
        self.assertIsNone(self.trace.end)

    def test_a_line_that_is_not_json_is_an_error_with_its_number(self):
        path = Path(self.folder) / "bad.jsonl"
        path.write_text('{"k":"header"}\nnot json\n')
        with self.assertRaisesRegex(ValueError, "bad.jsonl:2"):
            T.read_trace(path)

    def test_names_and_classes(self):
        self.assertEqual(T.short_name("FMOD_Studio_EventInstance_Start"), "EventInstance_Start")
        self.assertEqual(T.short_name("FMOD_System_Create"), "System_Create")
        by_name = {c["fn"]: c for c in self.trace.calls}
        self.assertTrue(T.is_catalogue(by_name["FMOD_Studio_EventDescription_GetPath"]))
        self.assertTrue(T.is_query(by_name["FMOD_Studio_EventDescription_GetPath"]))
        self.assertTrue(T.is_pump(by_name["FMOD_Studio_System_Update"]))
        self.assertTrue(T.is_command(by_name["FMOD_Studio_EventInstance_Start"]))
        self.assertFalse(T.is_command(by_name["FMOD_Studio_System_Update"]))

    def test_validity_passes_for_a_good_run_and_names_each_failure(self):
        checks = T.validity(self.trace, ["idle_start", "click_end"])
        self.assertTrue(T.all_valid(checks), checks)
        failed = {c["check"]: c for c in T.validity(self.trace, ["idle_start", "missing_mark"])}
        self.assertFalse(failed["scenario_marks"]["ok"])
        self.assertIn("missing_mark", failed["scenario_marks"]["message"])
        self.assertFalse({c["check"]: c for c in T.validity(self.trace, [], audio_streams=[("sink-input", "7")])}["output_nosound"]["ok"])

    def test_a_wrong_output_version_and_an_error_result_fail_their_checks(self):
        rows = sample_rows()
        rows[1]["fmod_version"] = "2.02.00"
        rows.append(call(9000, "Studio_EventInstance_Start", 1100, 5, ["inst#9"], None, "event:/X", r=36))
        checks = {c["check"]: c for c in T.validity(T.read_trace(write_trace(self.folder, rows)))}
        self.assertFalse(checks["library_and_banks"]["ok"])
        self.assertFalse(checks["no_unexpected_errors"]["ok"])

    def test_event_not_found_is_an_expected_result(self):
        rows = sample_rows() + [call(9001, "Studio_System_GetEvent", 1100, 5, ["studio#1", "event:/Nope"], [None], "event:/Nope", r=74)]
        checks = {c["check"]: c for c in T.validity(T.read_trace(write_trace(self.folder, rows)))}
        self.assertTrue(checks["no_unexpected_errors"]["ok"])

    def test_a_starved_update_thread_fails_the_rate_check(self):
        rows = [r for r in sample_rows() if not (r.get("fn") == "FMOD_Studio_System_Update" and r["fr"] % 2)]
        self.assertFalse({c["check"]: c for c in T.validity(T.read_trace(write_trace(self.folder, rows)))}["update_rate"]["ok"])


class TraceTables(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.mkdtemp(prefix="trace-test-")
        self.addCleanup(shutil.rmtree, self.folder, True)
        self.trace = T.read_trace(write_trace(self.folder, sample_rows()))

    def test_event_table_counts_and_first_use(self):
        row = T.event_table(self.trace)["event:/UI/Click"]
        self.assertEqual((row["created"], row["started"], row["stopped"], row["released"]), (1, 1, 0, 1))
        self.assertEqual(row["first_frame"], 30)
        self.assertEqual(row["first_phase"], "idle")
        self.assertEqual(row["phases"], {"idle": 1})

    def test_parameter_and_mix_tables(self):
        params = T.parameter_table(self.trace)
        self.assertEqual(params[("event:/UI/Click", "Pitch")]["last_value"], 0.5)
        self.assertEqual(params[("global", "Rain")]["count"], 1)
        self.assertEqual(T.mix_table(self.trace)[("vca:/Settings_Sfx", "SetVolume")]["last"], 0.25)

    def test_commands_by_phase_leave_out_the_pump_and_the_repeated_listener_count(self):
        phases = T.commands_by_phase(self.trace)
        self.assertEqual([c[0] for c in phases["idle"] if c[0] != "System_SetNumListeners"],
                         ["EventDescription_CreateInstance", "EventInstance_Start", "EventInstance_SetParameterByName"])
        self.assertNotIn("System_Update", [c[0] for cmds in phases.values() for c in cmds])
        listeners = [c for cmds in phases.values() for c in cmds if c[0] == "System_SetNumListeners"]
        self.assertEqual(len(listeners), 1)

    def test_canonical_form_renames_handles_by_first_use_and_drops_times(self):
        rows = sample_rows()
        for r in rows:
            if r.get("k") == "call":
                r["a"] = [("inst#7" if a == "inst#1" else a) for a in r["a"]]
                r["o"] = [("inst#7" if a == "inst#1" else a) for a in r.get("o", [])] if "o" in r else None
                if r["o"] is None:
                    del r["o"]
                r["ms"] += 5
                r["t"] += 5000
        other = T.read_trace(write_trace(self.folder, rows))
        self.assertEqual(T.canonical_commands(self.trace), T.canonical_commands(other))
        first = [c for c in T.canonical_commands(self.trace) if c[1].endswith("EventInstance_Start")][0]
        self.assertEqual(first[3], ["inst#1"])

    def test_the_summary_prints_the_events_and_phases(self):
        text = "\n".join(trace_summary.format_table(self.trace))
        for needle in ("event:/UI/Click", "vca:/Settings_Sfx", "Rain", "idle", "click", "130 updates"):
            self.assertIn(needle, text)


class GameFrames(unittest.TestCase):
    def test_marks_are_merged_in_time_order_and_calls_get_an_interpolated_game_frame(self):
        rows = [{"k": "header"}, call(1, "Studio_System_Update", 100, 0), call(2, "Studio_System_Update", 150, 1), call(3, "Studio_System_Update", 200, 2)]
        merged = T.add_marks(rows, [{"name": "a_start", "ms": 140, "gf": 14}], [(100, 10), (200, 20)])
        self.assertEqual([r["k"] for r in merged], ["header", "call", "mark", "call", "call"])
        self.assertEqual([r.get("gf") for r in merged if r["k"] == "call"], [10, 15, 20])

    def test_calls_before_the_first_sample_have_no_game_frame(self):
        merged = T.add_marks([call(1, "Studio_System_Update", 50, 0)], [], [(100, 10), (200, 20)])
        self.assertNotIn("gf", merged[0])


class StubGenerator(unittest.TestCase):
    def test_a_cplusplus_studio_method_is_named_by_its_public_c_name(self):
        cases = {"_ZN4FMOD6Studio13EventInstance5startEv": "FMOD_Studio_EventInstance_Start",
                 "_ZNK4FMOD6Studio16EventDescription14createInstanceEPPNS0_13EventInstanceE": "FMOD_Studio_EventDescription_CreateInstance",
                 "_ZN4FMOD6Studio6System6createEPPS1_j": "FMOD_Studio_System_Create",
                 "_ZNK4FMOD6Studio4Bank13getEventCountEPi": "FMOD_Studio_Bank_GetEventCount"}
        for symbol, expected in cases.items():
            self.assertEqual(gen_stubs.c_name_of(symbol), (expected, gen_stubs.STUDIO), symbol)

    def test_public_c_names_stay_and_other_symbols_are_ignored(self):
        self.assertEqual(gen_stubs.c_name_of("FMOD_System_SetOutput"), ("FMOD_System_SetOutput", gen_stubs.CORE))
        self.assertEqual(gen_stubs.c_name_of("memcpy"), (None, None))

    def test_the_typed_table_only_lists_known_argument_kinds(self):
        kinds = {"i", "u", "l", "f", "b", "s", "v3", "a3d", "pid", "x", "oi", "ou", "of", "ob", "ol", "os", "ox", "ov3", "oa3d", "oguid"}
        for name, spec in gen_stubs.read_api(REPO / "tools" / "audio" / "trace_shim" / "api.tsv").items():
            for token in filter(None, spec.split(",")):
                base = token.split(":")[0] if token.startswith(("h:", "e:", "oe:", "oh:")) else token
                self.assertTrue(token in kinds or base in ("h", "e", "oe", "oh"), f"{name}: {token}")


INSTALL = REPO / ".local" / "oracle-install"
BANKS = INSTALL / "media" / "sound" / "banks" / "ZomboidSound.bank"


@unittest.skipUnless(shutil.which("gcc") and BANKS.exists() and (INSTALL / "natives" / "libfmodintegration64.so").exists(),
                     "needs a C compiler and the oracle install")
class ShimOnFmod(unittest.TestCase):
    """Builds the shim, runs a short session of FMOD calls under it (private runtime folder, no route to a sound server) and reads the trace."""

    @classmethod
    def setUpClass(cls):
        cls.folder = Path(tempfile.mkdtemp(prefix="trace-shim-test-"))
        subprocess.run([sys.executable, str(REPO / "tools" / "audio" / "trace_shim" / "build.py"), "--out-dir", str(cls.folder / "build")],
                       check=True, capture_output=True)
        runtime = cls.folder / "runtime"
        runtime.mkdir(mode=0o700)
        env = {"PATH": os.environ["PATH"], "HOME": str(cls.folder), "XDG_RUNTIME_DIR": str(runtime), "PULSE_SERVER": "unix:" + str(runtime / "none"),
               "ALSOFT_DRIVERS": "null", "LD_PRELOAD": str(cls.folder / "build" / "libpzr_audio_trace.so"),
               "PZR_AUDIO_TRACE_FILE": str(cls.folder / "trace.jsonl")}
        cls.session = subprocess.run([sys.executable, str(REPO / "tools" / "audio" / "trace_shim" / "selftest_child.py"), str(INSTALL)], env=env,
                                 capture_output=True, text=True, timeout=120)
        cls.trace = T.read_trace(cls.folder / "trace.jsonl")

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.folder, ignore_errors=True)

    def test_the_session_ran_and_the_trace_has_a_header_and_an_end_line(self):
        self.assertEqual(self.session.returncode, 0, self.session.stderr)
        self.assertEqual(self.trace.header["format"], T.FORMAT)
        self.assertIsNotNone(self.trace.end)
        self.assertEqual(self.trace.end["calls"], len(self.trace.calls))

    def test_the_output_is_forced_to_no_sound_and_the_request_is_recorded(self):
        self.assertEqual(self.trace.info("output_type")["output"], T.OUTPUT_NOSOUND)
        self.assertEqual(self.trace.info("output_forced")["fmod_version"], T.EXPECTED_FMOD_VERSION)
        override = self.trace.info("output_override")
        self.assertEqual((override["requested"], override["used"]), (0, 2))

    def test_calls_carry_event_and_parameter_names_and_handles_are_counters(self):
        starts = [c for c in self.trace.calls if c["fn"] == "FMOD_Studio_EventInstance_Start"]
        self.assertEqual([c["name"] for c in starts], ["event:/Object/Door/Unlock"])
        self.assertEqual(starts[0]["a"], ["inst#1"])
        parameter = [c for c in self.trace.calls if c["fn"] == "FMOD_Studio_EventInstance_SetParameterByName"][0]
        self.assertEqual(parameter["a"], ["inst#1", "Occlusion", 0.5, False])
        vca = [c for c in self.trace.calls if c["fn"] == "FMOD_Studio_VCA_SetVolume"][0]
        self.assertEqual((vca["name"], vca["a"][1]), ("vca:/Settings_Music", 0.25))

    def test_updates_advance_the_frame_and_the_core_calls_are_in_order(self):
        updates = T.update_calls(self.trace)
        self.assertEqual([u["fr"] for u in updates], [0, 1])
        order = [c["n"] for c in self.trace.calls]
        self.assertEqual(sorted(order), sorted(set(order)))

    def test_the_trace_passes_the_format_and_bank_checks(self):
        checks = {c["check"]: c for c in T.validity(self.trace)}
        self.assertTrue(checks["format"]["ok"] and checks["output_nosound"]["ok"] and checks["library_and_banks"]["ok"], checks)


class ScenarioFile(unittest.TestCase):
    def test_every_scenario_names_an_existing_script_and_its_marks_are_written_by_it(self):
        scenarios = tomllib.loads((REPO / "tools" / "parity" / "audio_trace" / "scenario.toml").read_text())["scenarios"]
        self.assertIn("ui_menu_click", scenarios)
        for name, scenario in scenarios.items():
            script = (REPO / scenario["script"]).read_text()
            for mark in scenario["required_marks"]:
                base = mark.rsplit("_", 1)[0] if mark.endswith(("_start", "_end")) else mark
                self.assertIn(base, script, f"{name}: mark {mark} is never written by {scenario['script']}")


if __name__ == "__main__":
    unittest.main()
