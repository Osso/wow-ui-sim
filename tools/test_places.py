"""Tests of scripts/places.py with real processes."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/places.py"
sys.path.insert(0, str(SCRIPT.parent))
import places  # noqa: E402


class PlacesTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.folder = Path(directory.name)
        self.settings = self.folder / "places.json"
        self.set(build=2)
        environment = patch.dict(os.environ, WOW_UI_SIM_PLACES=str(self.settings))
        environment.start()
        self.addCleanup(environment.stop)

    def set(self, **values):
        self.settings.write_text(json.dumps({"folder": str(self.folder), **values}))

    def start(self, name, kind="build"):
        """A command that keeps its place until it is killed."""
        errors = (self.folder / f"{name}.err").open("w")
        self.addCleanup(errors.close)
        worker = subprocess.Popen([sys.executable, str(SCRIPT), kind, "--", "sh", "-c",
                                   f"touch {self.folder / name}; exec sleep 60"],
                                  stderr=errors, start_new_session=True)
        self.addCleanup(worker.wait)
        self.addCleanup(self.kill, worker)
        return worker

    def kill(self, worker):
        if worker.poll() is None:
            os.killpg(worker.pid, 9)

    def started(self, name, seconds=10):
        end = time.time() + seconds
        while time.time() < end and not (self.folder / name).exists():
            time.sleep(0.02)
        return (self.folder / name).exists()

    def test_third_build_starts_when_a_killed_one_leaves_its_place(self):
        first = self.start("first")
        self.start("second")
        self.assertTrue(self.started("first") and self.started("second"))
        self.start("third")
        self.start("test", kind="run")
        self.assertTrue(self.started("test"))
        self.assertFalse(self.started("third", seconds=2.5))
        self.assertIn("wow-ui-sim-compile.lock", (self.folder / "third.err").read_text())
        self.kill(first)
        self.assertTrue(self.started("third"))

    def test_work_waits_for_memory_without_a_place(self):
        answers = iter([places.MIN_MEM_AVAILABLE_GIB * 1024**3 - 1, 64 * 1024**3])
        waits = []
        with patch.object(places, "mem_available_bytes", side_effect=answers), \
             patch.object(places.time, "sleep", side_effect=lambda _: waits.append(
                 [path.exists() for path in places.place_files("build")])):
            with places.place("build") as taken:
                self.assertEqual(taken, self.folder / "wow-ui-sim-compile.lock")
        self.assertEqual(waits, [[False, False]])

    def test_default_is_one_build_and_four_run_places(self):
        self.settings.unlink()
        self.assertEqual(places.place_files("build"), [Path("/tmp/wow-ui-sim-compile.lock")])
        self.assertEqual(len(set(places.place_files("run"))), 4)

    def test_wrong_settings_are_refused(self):
        for values in ({"build": 0}, {"build": "2"}, {"run": True}, {"run": 1}, {"builds": 2}):
            self.set(**values)
            with self.assertRaisesRegex(ValueError, "places.json"):
                places.place_files("build")

    def test_sealed_run_uses_the_place_of_a_measurement_but_not_a_build(self):
        self.set(build=1, run=2)
        code = '''
import places
with places.sealed_run_place():
    files = places.place_files("run")
    other = places.lock_free_file(files)
    assert other and places.lock_free_file(files) is None
'''
        for kind in ("build", "run"):
            subprocess.run([sys.executable, str(SCRIPT), kind, "--", sys.executable, "-B", "-c", code],
                           cwd=SCRIPT.parent, timeout=10, check=True)

    def test_command_result_is_the_exit_code(self):
        run = subprocess.run([sys.executable, str(SCRIPT), "run", "--", "sh", "-c", "exit 7"])
        self.assertEqual(run.returncode, 7)


if __name__ == "__main__":
    unittest.main()
