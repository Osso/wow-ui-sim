"""Tests of tools/client_tests.py with small test programs."""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import client_tests  # noqa: E402
from client_tests import Result, Run  # noqa: E402

PROGRAM = """#!/usr/bin/env python3
import sys
BAD = {"a::bad"}
NAMES = ["a::good", "a::bad", "a::skips", "x_perf::slow"]
arguments = sys.argv[1:]
if "--list" in arguments:
    print("" if "--ignored" in arguments else "\\n".join(name + ": test" for name in NAMES))
    sys.exit()
names = [name for name in arguments if name in NAMES]
for name in names:
    print("test " + name + " ... ", end="")
    if name == "a::skips":
        print("skipping: no install")
    if name in BAD:
        print("\\nthread 'x' panicked at f.rs:1:1:\\nleft != right\\nnote: more\\nFAILED")
    else:
        print("ok")
bad = len(BAD & set(names))
print("test result: %s. %d passed; %d failed; 0 ignored" % ("FAILED" if bad else "ok", len(names) - bad, bad))
sys.exit(101 if bad else 0)
"""
MAIN = "#!/usr/bin/env python3\nprint('test place ... ok')\n"


class ClientTestsTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.folder = Path(directory.name)

    def program(self, name, text):
        path = self.folder / name
        path.write_text(text)
        path.chmod(0o755)
        return str(path)

    def finished_run(self):
        programs = {"integration_03": self.program("one", PROGRAM), "frame_positions": self.program("two", MAIN)}
        run = Run(programs, {"PATH": "/usr/bin:/bin"}, self.folder)
        client_tests.run_all(run, 2)
        return run

    def test_a_red_is_repeated_alone_and_keeps_its_message(self):
        run = self.finished_run()
        reds = {key: result.message for key, result in run.results.items() if not result.passed}
        self.assertEqual(reds, {"integration a::bad": "left != right"})
        self.assertEqual(len(run.results), 5)
        self.assertEqual(run.skips, {"integration a::skips": "skipping: no install"})

    def test_a_new_red_a_green_known_red_and_an_absent_name_are_red(self):
        results = {"p new": Result(False, 1, "why"), "p known": Result(False, 1), "p repaired": Result(True, 1)}
        known = {"p known": "r", "p repaired": "r", "p renamed": "r"}
        self.assertEqual(client_tests.compare(results, known), (["p new"], ["p repaired"], ["p renamed"]))
        run = Run({}, {}, self.folder, results)
        self.assertTrue(client_tests.report("ptr", run, known)[1])
        self.assertFalse(client_tests.report("ptr", Run({}, {}, self.folder, {"p known": Result(False, 1)}), {"p known": "r"})[1])

    def test_the_list_needs_a_client_and_a_reason_in_each_line(self):
        self.assertEqual(client_tests.known_reds("# text\nptr\tp\tt\twhy\nera\tp\tu\twhy\n", "ptr"), {"p t": "why"})
        for line in ("ptr\tp\tt", "ptr\tp\tt\t", "other\tp\tt\twhy"):
            with self.assertRaises(SystemExit):
                client_tests.known_reds(line, "ptr")

    def test_the_list_in_the_repository_can_be_read(self):
        text = client_tests.KNOWN_REDS.read_text()
        for client in client_tests.CLIENTS:
            client_tests.known_reds(text, client)  # stops at a line that is not valid

    def test_all_tests_run_only_with_release(self):
        tool = Path(client_tests.__file__)
        for more in ([], ["--release", "some_test"]):
            done = subprocess.run([sys.executable, tool, "retail", "--out", self.folder / "out", *more], capture_output=True, text=True)
            self.assertEqual(done.returncode, 2)
            self.assertIn("or --release for all tests", done.stderr)
        self.assertFalse((self.folder / "out").exists())

    def test_only_the_named_tests_run(self):
        tests = {"one": ["a::first", "b::first", "b::not_first"], "two": ["c::second"]}
        self.assertEqual(client_tests.named_tests(tests, ["b::first"]), {"one": ["b::first"], "two": []})
        self.assertEqual(client_tests.named_tests(tests, ["first", "second"]), {"one": ["a::first", "b::first"], "two": ["c::second"]})
        with self.assertRaises(SystemExit):
            client_tests.named_tests(tests, ["first", "absent"])

    def test_a_test_at_its_time_limit_is_red(self):
        run = Run({"p": self.program("slow", "#!/bin/sh\nsleep 60\n")}, {"PATH": "/usr/bin:/bin"}, self.folder)
        self.assertEqual(client_tests.run_process(run, "slow", [run.programs["p"]], 0.2), (None, ""))
        self.assertEqual(client_tests.short_message(None, ""), "stopped at the time limit")

    def test_programs_come_from_the_messages_of_cargo(self):
        def record(name, kind, test, library=None):
            return json.dumps({"reason": "compiler-artifact", "executable": None if library else f"/{name}-{test}", "filenames": [library or f"/{name}-{test}"], "profile": {"test": test}, "target": {"name": name, "kind": [kind]}})
        records = "\n".join(["warning: text", record("wow-cli", "bin", True), record("wow-cli", "bin", False), record("integration_00", "test", True),
                             record("core", "dylib", False, "/build/core/1f/out/libcore.so")])
        self.assertEqual(client_tests.test_programs(records), ({"wow_cli_unit": "/wow-cli-True", "integration_00": "/integration_00-True"}, "/wow-cli-False", ["/build/core/1f/out"]))


if __name__ == "__main__":
    unittest.main()
