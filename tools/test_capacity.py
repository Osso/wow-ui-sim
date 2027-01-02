import importlib
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
capacity = importlib.import_module("capacity")
GIB = 1024**3


class CapacityTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name, value in (("PERMITS", self.root / "permits"), ("PROJECT", self.root)):
            self.change(capacity, name, value)
        self.change(capacity.places, "enough_memory", lambda: True)
        self.change(capacity.os, "getloadavg", lambda: (1, 1, 1))
        self.change(capacity.os, "cpu_count", lambda: 8)
        self.disk(100)
        (self.root / "permits").write_text("*\n")

    def change(self, place, name, value):
        change = patch.object(place, name, value)
        change.start()
        self.addCleanup(change.stop)

    def disk(self, free):
        self.change(capacity.shutil, "disk_usage", lambda _: type("Usage", (), {"free": free * GIB}))

    def test_a_computer_with_room_admits_each_name(self):
        self.assertIsNone(capacity.refusal("lane"))

    def test_a_permit_file_admits_only_its_patterns(self):
        (self.root / "permits").write_text("full-suite-*\nlane-1\n")
        self.assertIsNone(capacity.refusal("full-suite-abc-retail"))
        self.assertIsNone(capacity.refusal("lane-1"))
        self.assertIn("does not allow lane-2", capacity.refusal("lane-2"))

    def test_without_a_permit_file_nothing_may_start(self):
        (self.root / "permits").unlink()
        self.assertIn("does not allow lane; to allow it, add a line", capacity.refusal("lane"))

    def test_each_shortage_is_named(self):
        self.change(capacity.os, "getloadavg", lambda: (8, 1, 1))
        self.assertIn("load 8", capacity.refusal("lane"))
        self.change(capacity.places, "enough_memory", lambda: False)
        self.assertIn("memory", capacity.refusal("lane"))

    def test_a_full_disk_is_refused(self):
        self.disk(49)
        with self.assertRaisesRegex(ValueError, "capacity refused: 49 GiB of disk"):
            capacity.check("lane")

    def test_the_memory_limit_of_a_project_counts_without_the_cache(self):
        (self.root / "memory.high").write_text(str(20 * GIB))
        stat = {"anon": 13 * GIB, "file": 9 * GIB, "kernel": 2 * GIB, "slab_reclaimable": GIB}
        for anon, refused in ((13, False), (14, True)):
            stat["anon"] = anon * GIB
            (self.root / "memory.stat").write_text("".join(f"{name} {value}\n" for name, value in stat.items()))
            self.assertEqual(capacity.refusal("lane") is not None, refused, json.dumps(stat))


if __name__ == "__main__":
    unittest.main()
