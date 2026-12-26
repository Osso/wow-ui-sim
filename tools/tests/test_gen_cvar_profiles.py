import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "gen_cvar_profiles.py"
IDENTITY = ["-c", "user.name=test", "-c", "user.email=test@example.com"]


def run(*command):
    return subprocess.run([str(part) for part in command], capture_output=True, text=True)


class MissingHistoryTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def clone(self, *options):
        source, target = self.root / "source", self.root / "clone"
        run("git", "init", "-q", source)
        for message in ("first", "second"):
            run("git", "-C", source, *IDENTITY, "commit", "-q", "--allow-empty", "-m", message)
        run("git", "clone", "-q", *options, f"file://{source}", target)
        return target

    def test_shallow_clone_names_the_unshallow_command(self):
        repo = self.clone("--depth", "1")
        result = run(sys.executable, SCRIPT, repo)
        self.assertEqual(result.returncode, 1)
        self.assertIn("is a shallow clone and lacks 10b4a6c1", result.stderr)
        self.assertIn(f"run: git -C {repo} fetch --unshallow\n", result.stderr)
        self.assertEqual(result.stdout, "")

    def test_full_clone_without_the_revision_names_fetch(self):
        repo = self.clone()
        result = run(sys.executable, SCRIPT, repo)
        self.assertEqual(result.returncode, 1)
        self.assertIn(f"run: git -C {repo} fetch\n", result.stderr)

    def test_help_and_unknown_argument_do_not_read_the_clone(self):
        result = run(sys.executable, SCRIPT, "--help")
        self.assertEqual(result.returncode, 0)
        self.assertIn("not a shallow clone", " ".join(result.stdout.split()))
        self.assertEqual(run(sys.executable, SCRIPT, "--bad").returncode, 2)


if __name__ == "__main__":
    unittest.main()
