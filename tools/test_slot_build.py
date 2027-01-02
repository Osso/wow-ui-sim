"""Test the stable-path launcher without launching Cargo."""
import contextlib
import importlib.util
import fcntl
import io
import hashlib
import json
import shutil
import os
import signal
import time
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "scripts/slot-build.py"


def setUpModule():
    """The workers of these tests must not wait for real builds."""
    folder = tempfile.TemporaryDirectory()
    unittest.addModuleCleanup(folder.cleanup)
    settings = Path(folder.name) / "places.json"
    settings.write_text(json.dumps({"build": 2, "folder": folder.name}))
    environment = patch.dict(os.environ, WOW_UI_SIM_PLACES=str(settings))
    environment.start()
    unittest.addModuleCleanup(environment.stop)


def full_identity(slot):
    """Receipts are summaries; the latest attempt's full identity stays beside the slot."""
    return json.loads((slot / ".source-identity.json").read_text())


def process_alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


class SlotBuildTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue(SCRIPT.is_file(), "stable-path helper is not implemented")
        spec = importlib.util.spec_from_file_location("slot_build", SCRIPT)
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)
        directory, compiler = tempfile.TemporaryDirectory(), tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.addCleanup(compiler.cleanup)
        self.slot = Path(directory.name)
        self.module.FASTBUILD_RUSTC = Path(compiler.name) / "sim-rustc"
        self.module.FASTBUILD_RUSTC.touch()
        snapshot = patch.object(self.module, "snapshot_commit", return_value="commit")
        original = self.module.snapshot_commit
        snapshot.start().real = original
        self.addCleanup(snapshot.stop)

    def test_change_matching_preserves_empty_direct_and_directory_inputs(self):
        tree = self.slot / "worktree"
        (tree / "src/nested").mkdir(parents=True)
        (tree / "src/direct.rs").write_text("direct input")
        (tree / "src/nested/child.rs").write_text("directory input")
        changes = {"src/direct.rs", "src/nested/child.rs", "unrelated.rs"}
        empty = str(self.slot / "debug/external")
        direct = str(self.slot / "debug/direct")
        directory = str(self.slot / "debug/directory")
        current = {
            "worktree": str(tree), "slot": str(self.slot),
            "changed_paths": sorted(changes),
            "content_changed_paths": sorted(changes),
            "target_inputs": {
                direct: ["src/direct.rs"], directory: ["src/nested"],
            },
            "reported_artifacts": [
                {"executable": path, "fresh": True}
                for path in [empty, direct, directory]
            ],
        }
        self.assertEqual(self.module.matched_input_changes(current, [], changes), set())
        self.assertEqual(self.module.matched_input_changes(
            current, ["src/direct.rs", "src/nested"], changes),
            {"src/direct.rs", "src/nested/child.rs"})
        self.assertEqual(self.module.find_stale_artifacts(current, {}, {}),
                         ["debug/direct", "debug/directory"])
        for record in current["reported_artifacts"]:
            record["fresh"] = False
        previous = {"debug/direct": "before", "debug/directory": "before"}
        self.assertEqual(self.module.find_stale_artifacts(current, previous, previous),
                         ["debug/direct", "debug/directory"])
        rebuilt = {"debug/direct": "after", "debug/directory": "after"}
        self.assertEqual(self.module.find_stale_artifacts(current, previous, rebuilt), [])

    def sibling_guard_fixture(self):
        integration = str(self.slot / "debug/integration")
        prefork = str(self.slot / "debug/prefork")
        inputs = ["tests/data/first.json", "tests/data/second.json"]
        current = {
            "worktree": str(self.slot), "slot": str(self.slot),
            "changed_paths": inputs, "content_changed_paths": inputs,
            "target_inputs": {integration: inputs, prefork: inputs},
            "reported_artifacts": [
                {"executable": integration, "fresh": False},
                {"executable": prefork, "fresh": False},
            ],
        }
        previous = {"debug/integration": "same", "debug/prefork": "before"}
        artifacts = {"debug/integration": "same", "debug/prefork": "after"}
        return current, previous, artifacts

    def test_changed_sibling_covering_all_inputs_accepts_unchanged_executable(self):
        current, previous, artifacts = self.sibling_guard_fixture()
        self.assertEqual(self.module.find_stale_artifacts(current, previous, artifacts), [])

    def test_unchanged_executable_without_sibling_is_stale(self):
        current, previous, artifacts = self.sibling_guard_fixture()
        current["reported_artifacts"].pop()
        self.assertEqual(self.module.find_stale_artifacts(current, previous, artifacts),
                         ["debug/integration"])

    def test_sibling_covering_only_some_inputs_does_not_certify_executable(self):
        current, previous, artifacts = self.sibling_guard_fixture()
        sibling = current["reported_artifacts"][1]["executable"]
        current["target_inputs"][sibling] = ["tests/data/first.json"]
        self.assertEqual(self.module.find_stale_artifacts(current, previous, artifacts),
                         ["debug/integration"])

    def test_fresh_sibling_does_not_certify_executable(self):
        current, previous, artifacts = self.sibling_guard_fixture()
        current["reported_artifacts"][1]["fresh"] = True
        self.assertEqual(self.module.find_stale_artifacts(current, previous, artifacts),
                         ["debug/integration", "debug/prefork"])

    def test_launch_argv_sets_the_target_folder_and_no_compiler_wrapper(self):
        with patch.object(self.module, "TARGET_ROOT", Path("/home/p/.cache/wow-ui-sim-targets")):
            argv = self.module.build_argv(3, ["worker"])
        self.assertEqual(argv, ["/usr/bin/env", "CARGO_INCREMENTAL=0", "RUSTC_WRAPPER=",
                                "CARGO_TARGET_DIR=/home/p/.cache/wow-ui-sim-targets/slot-3", "worker"])

    def run_unit(self, unit, code):
        target = self.slot / "slot-0"
        with patch.object(self.module, "TARGET_ROOT", self.slot):
            self.module.units.launch(target / "receipts", unit, [sys.executable, "-c", code])
            state = target / "receipts" / f"{unit}.unit.json"
            deadline = time.monotonic() + 30
            while "end_ns" not in json.loads(state.read_text()):
                self.assertLess(time.monotonic(), deadline, "supervised unit did not finish")
                time.sleep(0.05)
            with contextlib.redirect_stdout(io.StringIO()) as stdout:
                self.module.print_status(unit)
        return dict(line.split("=", 1) for line in stdout.getvalue().splitlines())

    def test_launched_unit_records_exit_status_and_cpu(self):
        failed = self.run_unit("fails", "import sys; sys.exit(3)")
        self.assertEqual((failed["SubState"], failed["Result"]), ("exited", "exit-code"))
        self.assertGreaterEqual(float(failed["WallTimeSec"]), 0)
        busy = self.run_unit("busy", "sum(range(3_000_000))")
        self.assertEqual((busy["SubState"], busy["Result"]), ("exited", "success"))
        self.assertGreater(int(busy["CPUUsageNSec"]), 0)

    def test_unit_name_is_used_once(self):
        self.run_unit("once", "pass")
        with self.assertRaises(FileExistsError):
            self.module.units.launch(self.slot / "slot-0/receipts", "once", [sys.executable, "-c", "pass"])

    def test_stop_ends_the_whole_build_and_releases_the_slot(self):
        target = self.slot / "slot-0"
        receipts = target / "receipts"
        receipts.mkdir(parents=True)
        (target / ".owner").write_text("lane")
        pid_file = self.slot / "compiler-pid"
        source = self.slot / "source"
        source.mkdir()
        subprocess.run(["git", "init", "-q", str(source)], check=True)
        subprocess.run(["git", "-C", str(source), "-c", "user.name=T", "-c", "user.email=t@example.com",
                        "commit", "-q", "--allow-empty", "-m", "empty"], check=True)
        (source / "Cargo.toml").write_text('[package]\nname="probe"\nversion="0.1.0"\n')
        request = receipts / "stopped.request.json"
        request.write_text(json.dumps({
            "slot": str(target), "worktree": str(source), "owner": "lane", "unit": "stopped",
            "receipt": str(receipts / "stopped.json"),
            "cargo": ["sh", "-c", f"sleep 60 & echo $! > {pid_file}.tmp; mv {pid_file}.tmp {pid_file}; wait"]}))
        self.module.units.launch(receipts, "stopped", [sys.executable, str(SCRIPT), "--execute", str(request)])
        deadline = time.monotonic() + 30
        while not pid_file.exists():
            self.assertLess(time.monotonic(), deadline, (receipts / "stopped.unit.log").read_text())
            time.sleep(0.02)
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                contextlib.redirect_stdout(io.StringIO()) as stdout:
            self.module.main(["--stop", "stopped"])
        self.assertIn("SubState=exited\nResult=exit-code\n", stdout.getvalue())
        self.assertFalse(process_alive(int(pid_file.read_text())))
        self.assertFalse((target / ".owner").exists())

    def test_stop_leaves_a_later_process_with_the_same_number_alone(self):
        receipts = self.slot / "slot-0/receipts"
        receipts.mkdir(parents=True)
        later = subprocess.Popen(["sleep", "60"], start_new_session=True)
        self.addCleanup(later.wait)
        self.addCleanup(later.kill)
        state = receipts / "old.unit.json"
        state.write_text(json.dumps({"start_ns": 1, "pid": later.pid}))
        (receipts / "old.unit.lock").touch()
        self.assertFalse(self.module.units.stop(state))
        self.assertIsNone(later.poll())

    def test_dead_supervisor_reports_failed(self):
        receipts = self.slot / "slot-0/receipts"
        receipts.mkdir(parents=True)
        (receipts / "gone.unit.json").write_text(json.dumps({"start_ns": 1, "pid": 2 ** 22 + 1}))
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                contextlib.redirect_stdout(io.StringIO()) as stdout:
            self.module.print_status("gone")
        self.assertIn("SubState=failed\nResult=killed\n", stdout.getvalue())

    def test_lane_jobs_cap_caller_job_counts(self):
        self.assertEqual(
            self.module.with_lane_jobs(
                ["cargo", "test", "-j", "5", "--lib", "--message-format=json", "--", "-j", "9"]),
            ["cargo", "test", "-j", "3", "--lib", "--message-format=json", "--", "-j", "9"])
        self.assertEqual(
            self.module.with_lane_jobs(["cargo", "build", "--jobs=32", "-j2", "--bin", "wow-sim"]),
            ["cargo", "build", "-j", "2", "--bin", "wow-sim"])
        self.assertEqual(
            self.module.with_lane_jobs(["cargo", "build", "--jobs", "8", "--bin", "wow-sim"]),
            ["cargo", "build", "-j", "3", "--bin", "wow-sim"])
        self.assertEqual(
            self.module.with_lane_jobs(["cargo", "test", "--no-run"]),
            ["cargo", "test", "-j", "3", "--no-run"])

    def test_lane_jobs_keep_lower_caller_request(self):
        kept = [
            (["cargo", "test", "-j", "1", "--lib", "--tests", "--no-run",
              "--features", "optional-tests"], "1"),
            (["cargo", "test", "-j", "1", "--no-default-features", "--features",
              "sound,gui,casc,client-mists,optional-tests", "--no-run"], "1"),
            (["cargo", "test", "--jobs=2", "--features=optional-tests", "--no-run"], "1"),
            (["cargo", "test", "--jobs=2", "--features=optional-tests", "--test=integration"], "2"),
            (["cargo", "test", "-j1", "-F", "sound optional-tests", "--no-run"], "1"),
        ]
        kept += [
            (["cargo", "test", "-j", "1", "--lib", "--tests", "--no-run"], "1"),
            (["cargo", "test", "-j", "1", "--no-default-features", "--features",
              "sound,gui,casc,client-mists", "--no-run"], "1"),
            (["cargo", "test", "-j", "2", "--features", "optional-tests-extra", "--no-run"], "2"),
            (["cargo", "build", "-j1", "--bin", "wow-sim"], "1"),
        ]
        for argv, jobs in kept:
            with self.subTest(argv=argv):
                result = self.module.with_lane_jobs(argv)
                self.assertEqual(result[2:4], ["-j", jobs])

    def test_own_jobs_replace_every_lane_limit(self):
        self.assertEqual(
            self.module.with_lane_jobs(["cargo", "test", "-j1", "--all-targets", "--features", "optional-tests"], 4),
            ["cargo", "test", "-j", "4", "--all-targets", "--features", "optional-tests"])

    def test_retail_optional_jobs_respect_cargo_boundary(self):
        cases = [
            (["test", "-j3", "--lib", "--tests", "--features", "tools,optional-tests"], "1"),
            (["test", "--lib", "--features=tools,optional-tests", "--test", "integration"], "1"),
            (["test", "--lib", "--jobs=2", "-F", "tools optional-tests"], "1"),
            (["test", "--lib", "--features", "tools", "--features", "optional-tests"], "1"),
            (["test", "--all-features", "--lib"], "1"),
            (["test", "--all-targets", "--features", "optional-tests"], "1"),
            (["test", "--no-default-features", "-F", "optional-tests"], "3"),
            (["test", "--bin=wow-sim", "-F", "optional-tests"], "3"),
            (["test", "--bin", "wow-sim", "-F", "optional-tests"], "3"),
            (["test", "--no-default-features", "--lib", "--features", "optional-tests"], "3"),
            (["test", "--test", "integration", "-F", "optional-tests"], "3"),
            (["test", "--lib", "--features", "optional-tests-extra"], "3"),
            (["check", "--lib", "-F", "optional-tests"], "3"),
            (["build", "--lib", "-F", "optional-tests"], "3"),
            (["test", "--lib"], "3"),
        ]
        tail = ["--", "--lib", "--features", "optional-tests", "--no-default-features", "-j8"]
        for args, jobs in cases:
            with self.subTest(args=args):
                result = self.module.with_lane_jobs(["cargo", *args, *tail])
                self.assertEqual(result[2:4], ["-j", jobs])
                self.assertEqual(result[-len(tail):], tail)

    def test_unrestricted_retail_optional_test_serializes_before_cargo_boundary(self):
        args = ["--features", "optional-tests", "--no-run", "--message-format=json",
                "--", "--test", "integration"]
        self.assertEqual(self.module.with_lane_jobs(["cargo", "test", "-j", "3", *args]),
                         ["cargo", "test", "-j", "1", *args])

    def test_retail_request_records_single_job_without_explicit_job_count(self):
        target = self.slot / "slot-3"
        target.mkdir()
        (target / ".owner").write_text("lane")
        args = ["--lib", "--test", "integration", "--features", "tools,optional-tests",
                "--message-format=json", "--", "--exact", "probe", "--jobs=8"]
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
             patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
             patch.object(self.module.capacity, "check"), \
             patch.object(self.module.units, "launch"):
            self.module.main(["--slot", "3", "--worktree", str(self.slot), "--unit", "probe",
                              "--owner", "lane", "--capacity-id", "lane", "--",
                              "/usr/bin/cargo", "test", *args])
        request = json.loads((target / "receipts/probe.request.json").read_text())
        self.assertEqual(request["cargo"], ["/usr/bin/cargo", "test", "-j", "1", *args])

    def test_slot_cap_default_bounds_slot_size(self):
        with patch.object(self.module, "prune_slot") as prune:
            self.module.main(["--slot", "3", "--prune-dry-run"])
        self.assertEqual(prune.call_args.args[2], 28 * 1024 ** 3)
        self.assertEqual(self.module.execute_build.__defaults__[0], 28)

    def test_slot_cap_override_is_forwarded_to_pruning(self):
        with patch.object(self.module, "prune_slot") as prune:
            self.module.main(["--slot", "3", "--prune-dry-run",
                              "--slot-cap-gib", "40"])
        self.assertEqual(prune.call_args.args[2], 40 * 1024 ** 3)

    def test_inventory_leaves_out_a_file_that_disappears_after_the_listing(self):
        kept, gone = self.slot / "kept", self.slot / "gone"
        kept.write_bytes(b"x")
        gone.write_bytes(b"x")
        real_walk = os.walk

        def listed_then_removed(folder):
            for row in real_walk(folder):
                gone.unlink(missing_ok=True)
                yield row

        with patch.object(self.module.os, "walk", listed_then_removed):
            entries = self.module.disk_inventory(self.slot)
        self.assertEqual(list(entries), [kept])

    def test_prune_goes_on_after_a_listed_file_disappears(self):
        (self.slot / ".owner").write_text("owner")
        deps = self.slot / "debug/deps"
        deps.mkdir(parents=True)
        gone, old = (deps / f"{name}-0123456789abcdef" for name in ("gone", "old"))
        for path in (gone, old):
            path.write_bytes(b"x" * 8192)
            os.utime(path, (1, 1))

        def removed_before_the_delete(_slot):
            gone.unlink()
            return set()

        with patch.object(self.module, "live_artifact_paths", removed_before_the_delete):
            self.module.prune_locked_slot(self.slot, "owner", 1, 2, False, None)
        self.assertFalse(old.exists())

    def incremental_request(self, owner="owner", cap_bytes=64 * 1024 ** 3):
        tree = self.slot / "tree"
        tree.mkdir(exist_ok=True)
        (self.slot / ".owner").write_text(owner)
        return {"slot": str(self.slot), "worktree": str(tree), "owner": owner,
                "cargo": ["cargo", "check", "--bin", "wow-sim"],
                "incremental": True, "incremental_cap_bytes": cap_bytes}

    def write_cache_unit(self, name, session="s-new", mtime_ns=2_000_000_000):
        unit = self.slot / "debug/incremental" / name
        current = unit / session
        current.mkdir(parents=True, exist_ok=True)
        (current / "work-products.bin").write_bytes(b"x" * 8192)
        (unit / f"{session}.lock").write_bytes(b"")
        paths = [current / "work-products.bin", unit / f"{session}.lock", current, unit]
        for path in paths:
            os.utime(path, ns=(mtime_ns, mtime_ns))
        return unit

    def allocated(self, path):
        total, seen = 0, set()
        for root, children, files in os.walk(path):
            for item in [Path(root), *(Path(root) / name for name in children + files)]:
                info = item.lstat()
                identity = (info.st_dev, info.st_ino)
                if identity not in seen:
                    total += info.st_blocks * 512
                    seen.add(identity)
        return total

    def complete_fixture(self, request, begun, records=(), returncode=0):
        receipt = self.slot / "receipt.json"
        receipt.write_text(json.dumps({
            "result": "failed" if returncode else "success", "returncode": returncode,
            "reported_artifacts": list(records)}))
        report = self.module.complete_incremental(request, begun, receipt)
        return report, json.loads(receipt.read_text())

    def prime_cache_fixture(self, request, name="demo-aaaaaaaaaaaaaaaa"):
        begun = self.module.begin_incremental(request)
        unit = self.write_cache_unit(name)
        report, receipt = self.complete_fixture(request, begun)
        return unit, report, receipt

    def test_incremental_opt_in_sets_env_and_default_stays_disabled(self):
        self.assertIn("CARGO_INCREMENTAL=0", self.module.build_argv(0, ["worker"]))
        self.assertIn("CARGO_INCREMENTAL=1", self.module.build_argv(0, ["worker"], incremental=True))

    def test_incremental_launch_request_forwards_flag_and_cap(self):
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module.units, "launch") as launch, \
                contextlib.redirect_stdout(io.StringIO()):
            self.module.main(["--slot", "3", "--worktree", str(self.slot),
                              "--unit", "incremental", "--owner", "owner",
                              "--capacity-id", "capacity", "--retain-lease",
                              "--incremental", "--incremental-cap-gib", "1.5",
                              "--", "cargo", "check", "--message-format=json"])
        request = json.loads((self.slot / "slot-3/receipts/incremental.request.json").read_text())
        self.assertTrue(request["incremental"])
        self.assertEqual(request["incremental_cap_bytes"], int(1.5 * 1024 ** 3))
        argv = launch.call_args.args[2]
        self.assertIn("CARGO_INCREMENTAL=1", argv)

    def launch_compiler_fixture(self, *options):
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module.units, "launch") as launch, \
                contextlib.redirect_stdout(io.StringIO()):
            self.module.main(["--slot", "3", "--worktree", str(self.slot),
                              "--unit", "compiler", "--owner", "owner",
                              "--capacity-id", "capacity", *options,
                              "--", "cargo", "check", "--message-format=json"])
        return launch.call_args.args[2]

    def test_launch_uses_fastbuild_and_stock_goes_back(self):
        flags = self.launch_compiler_fixture("--retain-lease")
        self.assertIn(f"RUSTC={self.module.FASTBUILD_RUSTC}", flags)
        flags = self.launch_compiler_fixture("--retain-lease", "--stock")
        self.assertFalse([flag for flag in flags if flag.startswith("RUSTC=")])

    def test_missing_fastbuild_compiler_stops_before_the_claim(self):
        self.module.FASTBUILD_RUSTC.unlink()
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr), self.assertRaises(SystemExit):
            self.launch_compiler_fixture()
        self.assertIn("--stock", stderr.getvalue())
        self.assertFalse((self.slot / "slot-3/.owner").exists())

    def test_incremental_cap_evicts_oldest_and_reports_bytes(self):
        request = self.incremental_request()
        begun = self.module.begin_incremental(request)
        old = self.write_cache_unit("demo-aaaaaaaaaaaaaaaa", mtime_ns=1_000_000_000)
        new = self.write_cache_unit("demo-bbbbbbbbbbbbbbbb", mtime_ns=2_000_000_000)
        self.complete_fixture(request, begun)
        root = self.slot / "debug/incremental"
        request["incremental_cap_bytes"] = self.allocated(root) - self.allocated(old)
        begun = self.module.begin_incremental(request)
        report = begun["report"]
        self.assertFalse(old.exists())
        self.assertTrue(new.exists())
        self.assertLessEqual(self.allocated(root), request["incremental_cap_bytes"])
        self.assertEqual(report["remaining_bytes"], self.allocated(root))
        self.assertIn("cap", {row["reason"] for row in report["removed"]})
        self.write_cache_unit(new.name, "s-rebuilt", mtime_ns=3_000_000_000)
        self.complete_fixture(request, begun)
        self.assertTrue(new.exists())
        request["incremental_cap_bytes"] = 1
        report = self.module.begin_incremental(request)["report"]
        self.assertFalse(root.exists())
        self.assertEqual(report["remaining_bytes"], 0)

    def test_incremental_superseded_session_cleanup(self):
        request = self.incremental_request()
        begun = self.module.begin_incremental(request)
        unit = self.write_cache_unit("demo-aaaaaaaaaaaaaaaa", "s-old", 1_000_000_000)
        self.write_cache_unit(unit.name, "s-new", 2_000_000_000)
        report, receipt = self.complete_fixture(request, begun)
        self.assertFalse((unit / "s-old").exists())
        self.assertFalse((unit / "s-old.lock").exists())
        self.assertTrue((unit / "s-new.lock").exists())
        self.assertGreater(report["freed_bytes"], 0)
        self.assertEqual(receipt["incremental_cleanup"]["after"], report)

    def write_demo_package(self, tree):
        (tree / "src").mkdir()
        (tree / "tests").mkdir()
        (tree / "Cargo.toml").write_text('[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n[workspace]\n')
        (tree / "src/lib.rs").write_text("pub fn two() -> i32 { 2 }\n#[test] fn unit() {}\n")
        (tree / "src/main.rs").write_text("fn main() { demo::two(); }\n#[test] fn unit() {}\n")
        (tree / "tests/other.rs").write_text("")  # Cargo builds the plain program only for a test file

    def build_demo_package(self, request):
        """Return Cargo's exit code, the finished rustc sessions after the clean-up and the removed paths."""
        env = dict(os.environ, CARGO_INCREMENTAL="1", CARGO_TARGET_DIR=str(self.slot))
        begun = self.module.begin_incremental(request)
        built = subprocess.run(["cargo", "test", "--no-run", "--offline", "--message-format=json"],
                               cwd=request["worktree"], env=env, capture_output=True, text=True)
        report, _ = self.complete_fixture(request, begun, returncode=built.returncode)
        sessions = {path.relative_to(self.slot) for unit in self.module.incremental_units(self.slot)
                    for path in unit.iterdir() if path.is_dir() and not path.name.endswith("-working")}
        return built.returncode, sessions, begun["report"]["removed"] + report["removed"]

    def test_incremental_build_without_change_keeps_all_units_of_one_crate_name(self):
        request = self.incremental_request()
        self.write_demo_package(Path(request["worktree"]))
        code, sessions, removed = self.build_demo_package(request)
        self.assertEqual((code, len(sessions), removed), (0, 5, []))  # library, program, their unit tests, other
        self.assertEqual(self.build_demo_package(request), (0, sessions, []))

    def test_incremental_compile_error_keeps_the_last_good_sessions(self):
        request = self.incremental_request()
        library = Path(request["worktree"]) / "src/lib.rs"
        self.write_demo_package(library.parents[1])
        _, sessions, _ = self.build_demo_package(request)
        good = library.read_text()
        library.write_text(good.replace("{ 2 }", '{ "two" }'))
        code, kept, _ = self.build_demo_package(request)
        self.assertEqual((code, kept), (101, sessions))
        library.write_text(good.replace("{ 2 }", "{ 3 }"))
        code, repaired, _ = self.build_demo_package(request)
        self.assertEqual((code, len(repaired)), (0, 5))

    def test_incremental_cleanup_keeps_the_finished_session_of_a_killed_rustc(self):
        request = self.incremental_request()
        unit, _, _ = self.prime_cache_fixture(request)
        finished = {path.name for path in unit.iterdir()}
        begun = self.module.begin_incremental(request)
        self.write_cache_unit(unit.name, "s-new-working", time.time_ns())
        self.complete_fixture(request, begun, returncode=101)
        self.assertEqual({path.name for path in unit.iterdir()}, finished)

    def test_incremental_killed_build_wipes_partial_cache(self):
        request = self.incremental_request()
        begun = self.module.begin_incremental(request)
        unit = self.write_cache_unit("demo-aaaaaaaaaaaaaaaa")
        report, receipt = self.complete_fixture(request, begun, returncode=-9)
        self.assertFalse(unit.parent.exists())
        self.assertFalse((self.slot / self.module.INCREMENTAL_STATE).exists())
        self.assertEqual(report["remaining_bytes"], 0)
        self.assertEqual(receipt["result"], "failed")

    def test_incremental_interrupted_build_wipes_previous_cache(self):
        request = self.incremental_request()
        unit, _, _ = self.prime_cache_fixture(request)
        self.module.begin_incremental(request)  # The worker stops before completion.
        restarted = self.module.begin_incremental(request)
        self.assertFalse(unit.parent.exists())
        self.assertEqual(restarted["report"]["remaining_bytes"], 0)

    def test_incremental_rejects_nonpositive_cap(self):
        request = self.incremental_request(cap_bytes=0)
        with self.assertRaisesRegex(ValueError, "incremental cap must be positive"):
            self.module.begin_incremental(request)

    def test_incremental_owner_change_wipes_previous_context(self):
        request = self.incremental_request(owner="owner-a")
        unit, _, _ = self.prime_cache_fixture(request)
        changed = self.incremental_request(owner="owner-b")
        begun = self.module.begin_incremental(changed)
        self.assertFalse(unit.exists())
        self.assertEqual(self.module.allocated_bytes(
            self.module.incremental_roots(self.slot)), 0)
        self.assertGreater(begun["report"]["freed_bytes"], 0)

    def test_incremental_worktree_and_profile_changes_wipe(self):
        for change in ("worktree", "profile"):
            with self.subTest(change=change):
                request = self.incremental_request()
                unit, _, _ = self.prime_cache_fixture(request)
                if change == "worktree":
                    tree = self.slot / "tree-b"
                    tree.mkdir()
                    request["worktree"] = str(tree)
                else:
                    request["cargo"] += ["--no-default-features", "--features",
                                         "sound,gui,casc,client-ptr"]
                begun = self.module.begin_incremental(request)
                self.assertFalse(unit.exists())
                self.assertGreater(begun["report"]["freed_bytes"], 0)

    def test_incremental_context_ignores_only_test_arguments(self):
        build = ["cargo", "test", "-p", "demo", "--lib"]
        cases = [(build + ["--", "xml::", "--test-threads=4"], True), (build, True),
                 (build[:-1] + ["--test", "integration", "--", "loader::"], False),
                 (build + ["--features", "tools", "--", "loader::"], False)]
        for cargo, kept in cases:
            with self.subTest(cargo=cargo):
                request = self.incremental_request()
                request["cargo"] = build + ["--", "loader::"]
                unit, _, _ = self.prime_cache_fixture(request)
                request["cargo"] = cargo
                self.module.begin_incremental(request)
                self.assertEqual(unit.exists(), kept)

    def test_incremental_cleanup_owner_lock_blocks_new_claims(self):
        request = self.incremental_request()
        with self.module.hold_pruning_locks(self.slot, request["owner"], False):
            with (self.slot / ".owner.lock").open("a+b") as stream:
                with self.assertRaises(BlockingIOError):
                    self.module.fcntl.flock(
                        stream, self.module.fcntl.LOCK_EX | self.module.fcntl.LOCK_NB)

    def test_auto_claim_skips_slot_during_pruning(self):
        prior = self.slot / "slot-0"
        prior.mkdir()
        (prior / ".owner").write_text("pruning-owner")
        claims = []

        def claim():
            claims.append(self.module.claim_auto_slot("next-owner"))

        worker = threading.Thread(target=claim)
        with patch.object(self.module, "TARGET_ROOT", self.slot):
            with self.module.hold_pruning_locks(prior, "pruning-owner", False):
                worker.start()
                worker.join(5)
                completed_while_pruning = not worker.is_alive()
            worker.join(5)
        self.assertTrue(completed_while_pruning)
        self.assertEqual(claims, [1])
        self.assertEqual((prior / ".owner").read_text(), "pruning-owner")
        self.assertEqual((self.slot / "slot-1/.owner").read_text(), "next-owner")

    def test_incremental_release_wipes_cache_and_state(self):
        request = self.incremental_request()
        unit, _, _ = self.prime_cache_fixture(request)
        released, report = self.module.release_lease_with_report(self.slot, "owner")
        self.assertTrue(released)
        self.assertFalse(unit.exists())
        self.assertFalse((self.slot / self.module.INCREMENTAL_STATE).exists())
        self.assertEqual(report["remaining_bytes"], 0)
        self.assertGreater(report["freed_bytes"], 0)

    def test_active_cargo_defers_default_release_without_changing_exit(self):
        request = self.incremental_request()
        unit, _, _ = self.prime_cache_fixture(request)
        request.update(incremental=False, unit="default-busy", release_lease=True,
                       receipt=str(self.slot / "receipts/default-busy.json"))
        request_path = self.slot / "request.json"
        request_path.write_text(json.dumps(request))
        state = self.slot / self.module.INCREMENTAL_STATE
        before = state.read_bytes()
        lock = self.slot / "debug/.cargo-lock"
        with lock.open("a+b") as stream, contextlib.redirect_stderr(io.StringIO()) as log:
            self.module.fcntl.flock(stream, self.module.fcntl.LOCK_SH)
            with self.assertRaisesRegex(ValueError, "lease retained: slot build lock busy"):
                self.module.release_lease_with_report(self.slot, "owner", strict=True)
            with patch.object(self.module, "execute_request", return_value=7):
                self.assertEqual(self.module.execute_build(request_path), 7)
            self.assertIn(str(lock), log.getvalue())
            self.assertEqual((self.slot / ".owner").read_text(), "owner")
            self.assertEqual(state.read_bytes(), before)
            self.assertTrue(unit.exists())
        self.assertTrue(self.module.release_lease(self.slot, "owner", strict=True))
        self.assertFalse(unit.parent.exists())

    def test_execute_build_release_accounts_freed_incremental_bytes(self):
        request = self.incremental_request()
        request.update(unit="release-receipt", release_lease=True, incremental=False,
                       receipt=str(self.slot / "receipts/release-receipt.json"))
        request_path = self.slot / "request.json"
        request_path.write_text(json.dumps(request))
        def fake_execute(request, cap_gib, recent_hours):
            self.write_cache_unit("demo-aaaaaaaaaaaaaaaa")
            Path(request["receipt"]).write_text(json.dumps({"result": "success"}))
            return 0
        with patch.object(self.module, "execute_request", side_effect=fake_execute):
            self.assertEqual(self.module.execute_build(request_path), 0)
        receipt = json.loads(Path(request["receipt"]).read_text())
        report = receipt["incremental_release"]
        self.assertGreater(report["freed_bytes"], 0)
        self.assertEqual(report["remaining_bytes"], 0)

    def test_slot_four_is_accepted_for_prune_dry_run(self):
        with patch.object(self.module, "prune_slot") as prune:
            self.module.main(["--slot", "4", "--prune-dry-run"])
        self.assertEqual(prune.call_args.args[0],
                         self.module.TARGET_ROOT / "slot-4")
        self.assertTrue(prune.call_args.kwargs["dry_run"])

    def test_retired_slots_are_rejected_before_launch(self):
        for slot in ("2",):
            with self.subTest(slot=slot), \
                    contextlib.redirect_stderr(io.StringIO()) as stderr, \
                    self.assertRaises(SystemExit) as exit_info:
                self.module.main(["--slot", slot, "--worktree", str(self.slot),
                                  "--unit", "retired-slot", "--", "cargo", "build"])
            self.assertEqual(exit_info.exception.code, 2)
            self.assertRegex(stderr.getvalue(),
                             rf"--slot: invalid choice: '?{slot}'?")

    def test_command_not_starting_with_cargo_is_rejected_before_launch(self):
        with contextlib.redirect_stderr(io.StringIO()) as stderr, \
                self.assertRaises(SystemExit) as exit_info:
            self.module.main(["--slot", "0", "--worktree", str(self.slot),
                              "--unit", "bare-test", "--owner", "lane-owner",
                              "--capacity-id", "cap", "--", "test", "--test", "x"])
        self.assertEqual(exit_info.exception.code, 2)
        self.assertIn("must start with cargo", stderr.getvalue())

    def test_cargo_test_needs_a_test_name(self):
        refused = [["cargo", "test"], ["/usr/bin/cargo", "test", "--test", "integration_00"], ["cargo", "+nightly", "test", "-p", "sim-gui"],
                   ["cargo", "t", "--lib", "--", "--test-threads", "4"], ["cargo", "test", "module::"],
                   ["cargo", "test", "module::case", "other::"], ["cargo", "test", "--", "--skip", "module::case"],
                   ["cargo", "--locked", "test"], ["cargo", "test", "--", "--no-run"]]
        allowed = [["cargo", "test", "--no-run"], ["cargo", "test", "--", "--list"], ["cargo", "test", "module::case"],
                   ["cargo", "test", "--test", "integration_00", "--", "--exact", "module::case"], ["cargo", "build"],
                   ["cargo", "check", "--tests"], ["cargo", "-Z", "unstable-options", "test", "--features=sound", "case"]]
        for cargo in refused:
            with self.subTest(cargo=cargo):
                self.assertIn("user rule", self.module.named_tests.refusal(cargo) or "")
        for cargo in allowed:
            with self.subTest(cargo=cargo):
                self.assertIsNone(self.module.named_tests.refusal(cargo))

    def test_unnamed_cargo_test_is_rejected_before_a_slot_is_claimed(self):
        for mode in (["--worktree", str(self.slot), "--unit", "all-tests", "--capacity-id", "cap"], ["--run"]):
            with self.subTest(mode=mode), contextlib.redirect_stderr(io.StringIO()) as stderr, \
                    patch.object(self.module, "claim_slot") as claim, self.assertRaises(SystemExit) as exit_info:
                self.module.main(["--slot", "0", "--owner", "lane-owner", *mode, "--", "cargo", "test", "--message-format=json"])
            self.assertEqual(exit_info.exception.code, 2)
            self.assertIn("user rule", stderr.getvalue())
            claim.assert_not_called()

    def test_cargo_without_json_messages_is_rejected_before_launch(self):
        for cargo in [["cargo", "check"],
                      ["cargo", "test", "--test", "x", "case", "--", "--message-format=json"]]:
            with contextlib.redirect_stderr(io.StringIO()) as stderr, \
                    self.assertRaises(SystemExit) as exit_info:
                self.module.main(["--slot", "0", "--worktree", str(self.slot),
                                  "--unit", "plain-test", "--owner", "lane-owner",
                                  "--capacity-id", "cap", "--", *cargo])
            self.assertEqual(exit_info.exception.code, 2)
            self.assertIn("--message-format=json", stderr.getvalue())

    def test_matching_owner_is_accepted(self):
        (self.slot / ".owner").write_text("lane-owner")
        self.module.check_owner(self.slot, "lane-owner")

    def test_missing_or_different_owner_is_rejected(self):
        with self.assertRaises(FileNotFoundError):
            self.module.check_owner(self.slot, "lane-owner")
        (self.slot / ".owner").write_text("other-owner")
        with self.assertRaisesRegex(ValueError, "owner mismatch"):
            self.module.check_owner(self.slot, "lane-owner")

    def test_owner_comparison_is_exact(self):
        (self.slot / ".owner").write_text("lane-owner\n")
        with self.assertRaisesRegex(ValueError, "owner mismatch"):
            self.module.check_owner(self.slot, "lane-owner")

    def launch_auto(self, slot_arg, owner, unit):
        args = ["--worktree", str(self.slot), "--unit", unit, "--owner", owner,
                "--capacity-id", owner]
        if slot_arg is not None:
            args = ["--slot", slot_arg, *args]
        args += ["--", "/usr/bin/cargo", "test", "--no-run", "--message-format=json"]
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module.units, "launch") as launch, \
                contextlib.redirect_stdout(io.StringIO()) as stdout:
            self.module.main(args)
        return stdout.getvalue(), launch

    def test_auto_pick_skips_owned_slots_and_claims_first_free(self):
        for slot in (0, 1):
            target = self.slot / f"slot-{slot}"
            target.mkdir(parents=True)
            (target / ".owner").write_text("occupied")
        output, launch = self.launch_auto("auto", "lane-auto", "auto-unit")
        self.assertEqual((self.slot / "slot-0/.owner").read_text(), "occupied")
        self.assertEqual((self.slot / "slot-1/.owner").read_text(), "occupied")
        self.assertEqual((self.slot / "slot-3/.owner").read_text(), "lane-auto")
        self.assertFalse((self.slot / "slot-4/.owner").exists())
        self.assertEqual(output.splitlines(), ["slot=3", "auto-unit"])
        self.assertEqual(launch.call_args.args[0], self.slot / "slot-3/receipts")
        request = json.loads((self.slot / "slot-3/receipts/auto-unit.request.json").read_text())
        self.assertTrue(request["release_lease"])
        output, launch = self.launch_auto(None, "lane-omit", "omit-unit")
        self.assertEqual((self.slot / "slot-4/.owner").read_text(), "lane-omit")
        self.assertEqual(output.splitlines(), ["slot=4", "omit-unit"])
        self.assertEqual(launch.call_args.args[0], self.slot / "slot-4/receipts")

    def test_explicit_free_slot_is_claimed_and_foreign_owner_is_rejected(self):
        output, launch = self.launch_auto("3", "lane-claim", "claim-unit")
        self.assertEqual((self.slot / "slot-3/.owner").read_text(), "lane-claim")
        self.assertEqual(output.splitlines(), ["slot=3", "claim-unit"])
        self.assertEqual(launch.call_args.args[0], self.slot / "slot-3/receipts")
        target = self.slot / "slot-1"
        target.mkdir(parents=True)
        (target / ".owner").write_text("foreign")
        with self.assertRaisesRegex(ValueError, "owner mismatch"), \
                patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module.units, "launch") as launch:
            self.module.main(["--slot", "1", "--worktree", str(self.slot),
                              "--unit", "foreign-unit", "--owner", "lane-claim",
                              "--capacity-id", "cap", "--", "/usr/bin/cargo", "test",
                              "--no-run", "--message-format=json"])
        self.assertEqual((target / ".owner").read_text(), "foreign")
        launch.assert_not_called()

    def test_exclusive_claim_race_allows_only_one_owner(self):
        target = self.slot / "slot-0"
        barrier = threading.Barrier(2)
        results = []

        def claim(index):
            barrier.wait()
            try:
                self.module.claim_slot(target, f"racer-{index}")
                results.append(("ok", index))
            except ValueError as error:
                results.append(("error", index, str(error)))

        threads = [threading.Thread(target=claim, args=(index,)) for index in (0, 1)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        winners = [index for outcome, index, *rest in results if outcome == "ok"]
        self.assertEqual(len(winners), 1, results)
        self.assertEqual(len(results), 2, results)
        self.assertEqual((target / ".owner").read_text(), f"racer-{winners[0]}")

    def test_release_lease_only_moves_matching_owner(self):
        (self.slot / ".owner").write_text("owner")
        self.assertFalse(self.module.release_lease(self.slot, "other"))
        self.assertEqual((self.slot / ".owner").read_text(), "owner")
        self.assertFalse((self.slot / ".owner.released.other").exists())
        self.assertTrue(self.module.release_lease(self.slot, "owner"))
        self.assertFalse((self.slot / ".owner").exists())
        self.assertEqual((self.slot / ".owner.released.owner").read_text(), "owner")
        target = self.slot / "slot-3"
        target.mkdir()
        (target / ".owner").write_text("foreign")
        with patch.object(self.module, "TARGET_ROOT", self.slot):
            with self.assertRaisesRegex(ValueError, "owner mismatch"):
                self.module.main(["--release", "--slot", "3", "--owner", "owner"])
            self.assertEqual((target / ".owner").read_text(), "foreign")
            self.module.main(["--release", "--slot", "3", "--owner", "foreign"])
        self.assertFalse((target / ".owner").exists())
        self.assertEqual((target / ".owner.released.foreign").read_text(), "foreign")

    def test_invalid_owner_names_are_rejected_before_claim_or_release(self):
        target = self.slot / "slot-invalid"
        for owner in ("lane/slot", "..", "lane/..", "", "   ", "\t\n"):
            with self.subTest(owner=owner), self.assertRaisesRegex(ValueError, "owner"):
                self.module.claim_slot(target, owner)
            self.assertFalse(target.exists())
        (self.slot / ".owner").write_text("lane/slot")
        with self.assertRaisesRegex(ValueError, "owner"):
            self.module.release_lease(self.slot, "lane/slot", strict=True)
        self.assertEqual((self.slot / ".owner").read_text(), "lane/slot")

    def test_concurrent_release_and_reclaim_keeps_new_owner(self):
        slot = self.slot
        self.module.claim_slot(slot, "owner-a")
        started = threading.Event()
        outcomes = []

        def release_stale():
            started.set()
            outcomes.append(self.module.release_lease(slot, "owner-a"))

        stale = threading.Thread(target=release_stale)
        owner_file = slot / ".owner"
        released = slot / ".owner.released.owner-a"
        with self.module.slot_owner_lock(slot):
            stale.start()
            self.assertTrue(started.wait(5))
            owner_file.rename(released)
            self.module.create_owner_file(slot, "owner-b")
            unit = self.write_cache_unit("demo-aaaaaaaaaaaaaaaa")
        stale.join(5)
        self.assertFalse(stale.is_alive())
        self.assertEqual(outcomes, [False])
        self.assertEqual(owner_file.read_text(), "owner-b")
        self.assertTrue(unit.exists())

    def test_pre_worker_launch_failure_releases_new_claim(self):
        worktree = self.slot / "worktree"
        worktree.mkdir()
        target = self.slot / "slot-3"
        argv = [sys.executable, "-c", "import sys; sys.exit(7)"]
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module, "build_argv", return_value=argv):
            with self.assertRaisesRegex(ValueError, "failed before worker entry"):
                self.module.main(["--slot", "3", "--worktree", str(worktree),
                                  "--unit", "pre-worker-fail", "--owner", "lane-owner",
                                  "--capacity-id", "cap", "--",
                                  "/usr/bin/cargo", "test", "--no-run",
                                  "--message-format=json"])
        self.assertFalse((target / ".owner").exists())
        self.assertEqual((target / ".owner.released.lane-owner").read_text(), "lane-owner")
        state = json.loads((target / "receipts/pre-worker-fail.unit.json").read_text())
        self.assertEqual(state["returncode"], 7)

    def test_pre_worker_launch_failure_honors_retention(self):
        worktree = self.slot / "worktree"
        worktree.mkdir()
        target = self.slot / "slot-3"
        argv = [sys.executable, "-c", "import sys; sys.exit(7)"]
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module, "build_argv", return_value=argv):
            with self.assertRaisesRegex(ValueError, "failed before worker entry"):
                self.module.main(["--slot", "3", "--worktree", str(worktree),
                                  "--unit", "pre-worker-retain", "--owner", "lane-owner",
                                  "--capacity-id", "cap", "--retain-lease", "--",
                                  "/usr/bin/cargo", "test", "--no-run",
                                  "--message-format=json"])
        self.assertEqual((target / ".owner").read_text(), "lane-owner")
        self.assertFalse((target / ".owner.released.lane-owner").exists())

    def test_supervisor_loss_with_paused_child_keeps_lease(self):
        worktree = self.slot / "worktree"
        worktree.mkdir()
        target = self.slot / "slot-3"
        state_file = target / "receipts/supervisor-lost.unit.json"
        marker = target / "receipts/supervisor-lost.started"
        child_ready = self.slot / "child.ready"
        child_go = self.slot / "child.go"
        child_code = (
            "import fcntl, os, sys, time\n"
            "from pathlib import Path\n"
            "slot = Path(sys.argv[1])\n"
            "owner = sys.argv[2]\n"
            "ready = Path(sys.argv[3])\n"
            "go = Path(sys.argv[4])\n"
            "marker = Path(sys.argv[5])\n"
            "ready.write_text(str(os.getpid()))\n"
            "while not go.exists():\n"
            "    time.sleep(0.01)\n"
            "marker.write_text('')\n"
            "with open(slot / '.owner.lock', 'a+b') as stream:\n"
            "    fcntl.flock(stream, fcntl.LOCK_EX)\n"
            "    claim = slot / '.owner'\n"
            "    if claim.read_text() == owner:\n"
            "        claim.rename(slot / f'.owner.released.{owner}')\n"
        )
        child_argv = [sys.executable, "-c", child_code, str(target), "lane-owner",
                      str(child_ready), str(child_go), str(marker)]
        errors = []

        def launch():
            try:
                with patch.object(self.module, "TARGET_ROOT", self.slot), \
                        patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                        patch.object(self.module.capacity, "check"), \
                        patch.object(self.module, "build_argv", return_value=child_argv):
                    self.module.main(["--slot", "3", "--worktree", str(worktree),
                                      "--unit", "supervisor-lost", "--owner", "lane-owner",
                                      "--capacity-id", "cap", "--",
                                      "/usr/bin/cargo", "test", "--no-run",
                                      "--message-format=json"])
            except BaseException as error:
                errors.append(error)

        launcher = threading.Thread(target=launch)
        child_pid = supervisor_pid = None
        launcher.start()
        try:
            deadline = time.monotonic() + 15
            while time.monotonic() < deadline:
                if errors:
                    self.fail(f"launcher failed before supervisor publication: {errors[0]}")
                try:
                    state = json.loads(state_file.read_text())
                except (FileNotFoundError, json.JSONDecodeError):
                    state = {}
                if child_ready.exists() and "pid" in state:
                    child_pid = int(child_ready.read_text())
                    supervisor_pid = state["pid"]
                    break
                time.sleep(0.01)
            else:
                self.fail("supervisor or paused child did not start")
            self.assertFalse(marker.exists())
            os.kill(supervisor_pid, signal.SIGKILL)
            launcher.join(10)
            self.assertFalse(launcher.is_alive())
            self.assertEqual(len(errors), 1)
            self.assertIsInstance(errors[0], self.module.units.SupervisorLost)
            self.assertRegex(str(errors[0]), r"lost")
            self.assertEqual((target / ".owner").read_text(), "lane-owner")
            self.assertFalse((target / ".owner.released.lane-owner").exists())
            with self.assertRaisesRegex(ValueError, "owner mismatch"):
                self.module.claim_slot(target, "lane-owner-b")
            self.assertTrue(process_alive(child_pid))
            self.assertFalse(marker.exists())
            child_go.write_text("")
            deadline = time.monotonic() + 10
            while (target / ".owner").exists() and time.monotonic() < deadline:
                time.sleep(0.01)
            self.assertFalse((target / ".owner").exists())
            self.assertEqual((target / ".owner.released.lane-owner").read_text(),
                             "lane-owner")
            self.assertTrue(marker.exists())
            self.assertTrue(self.module.claim_slot(target, "lane-owner-b"))
            self.assertEqual((target / ".owner").read_text(), "lane-owner-b")
        finally:
            child_go.write_text("")
            launcher.join(5)
            if child_pid is not None and process_alive(child_pid):
                try:
                    os.kill(child_pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass

    def test_pre_execute_check_failure_releases_claim(self):
        worktree = self.slot / "worktree"
        worktree.mkdir()
        target = self.slot / "slot-3"
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check"), \
                patch.object(self.module, "snapshot_commit",
                             side_effect=ValueError("snapshot refused")), \
                patch.object(self.module.units, "launch") as launch:
            with self.assertRaisesRegex(ValueError, "snapshot refused"):
                self.module.main(["--slot", "3", "--worktree", str(worktree),
                                  "--unit", "mount-fail", "--owner", "lane-owner",
                                  "--capacity-id", "cap", "--",
                                  "/usr/bin/cargo", "test", "--no-run",
                                  "--message-format=json"])
        launch.assert_not_called()
        self.assertFalse((target / ".owner").exists())
        self.assertEqual((target / ".owner.released.lane-owner").read_text(), "lane-owner")

    def test_capacity_refusal_claims_no_slot(self):
        worktree = self.slot / "worktree"
        worktree.mkdir()
        target = self.slot / "slot-3"
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self.module, "SOURCE_ROOT", self.slot / "mounts"), \
                patch.object(self.module.capacity, "check",
                             side_effect=ValueError("capacity refused")), \
                patch.object(self.module.units, "launch") as launch:
            with self.assertRaisesRegex(ValueError, "capacity refused"):
                self.module.main(["--slot", "3", "--worktree", str(worktree),
                                  "--unit", "capacity-fail", "--owner", "lane-owner",
                                  "--capacity-id", "cap", "--retain-lease", "--",
                                  "/usr/bin/cargo", "test", "--no-run",
                                  "--message-format=json"])
        launch.assert_not_called()
        self.assertFalse((target / ".owner").exists())
        self.assertFalse((target / ".owner.released.lane-owner").exists())

    def test_run_claims_executes_and_releases_even_on_failure(self):
        target = self.slot / "slot-3"
        with patch.object(self.module, "TARGET_ROOT", self.slot):
            code = self.module.main(["--run", "--slot", "3", "--owner", "lane-run",
                                     "--", sys.executable, "-c", "import sys; sys.exit(5)"])
        self.assertEqual(code, 5)
        self.assertFalse((target / ".owner").exists())
        self.assertEqual((target / ".owner.released.lane-run").read_text(), "lane-run")
        (target / ".owner").write_text("foreign")
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                self.assertRaisesRegex(ValueError, "owner mismatch"):
            self.module.main(["--run", "--slot", "3", "--owner", "lane-run",
                              "--", sys.executable, "-c", "pass"])
        self.assertEqual((target / ".owner").read_text(), "foreign")

    def test_run_with_retained_lease_preserves_cache_for_next_build(self):
        target = self.slot / "slot-3"
        target.mkdir()
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                patch.object(self, "slot", target), contextlib.redirect_stdout(io.StringIO()):
            request = self.incremental_request("lane-run")
            unit, _, _ = self.prime_cache_fixture(request)
            code = self.module.main(["--run", "--retain-lease", "--slot", "3",
                                     "--owner", "lane-run", "--", sys.executable,
                                     "-c", "raise SystemExit(5)"])
            self.assertEqual(code, 5)
            self.assertEqual((target / ".owner").read_text(), "lane-run")
            self.module.begin_incremental(request)
            self.assertTrue(unit.exists())
            self.module.main(["--release", "--slot", "3", "--owner", "lane-run"])
            self.assertFalse(unit.parent.exists())

    def test_status_reports_finished_wall_time(self):
        receipts = self.slot / "slot-0/receipts"
        receipts.mkdir(parents=True)
        (receipts / "lane-build.unit.json").write_text(json.dumps(
            {"start_ns": 1_000_000_000, "pid": 1, "end_ns": 2_075_731_000, "returncode": 0,
             "cpu_ns": 434560000}))
        records = [
            {"reason": "compiler-message", "message": {"level": "warning"}},
            {"reason": "compiler-message", "message": {"level": "warning"}},
            {"reason": "compiler-message", "message": {"level": "error"}},
            {"reason": "build-finished", "success": True},
        ]
        stdout_file = receipts / "lane-build.cargo.jsonl"
        stdout_file.write_text("".join(json.dumps(record) + "\n" for record in records))
        with patch.object(self.module, "TARGET_ROOT", self.slot), \
                contextlib.redirect_stdout(io.StringIO()) as stdout:
            self.module.print_status("lane-build")
        self.assertEqual(stdout.getvalue(),
                         "SubState=exited\nResult=success\nCPUUsageNSec=434560000\n"
                         "WallTimeSec=1.075731\n"
                         f"CargoOutput={stdout_file}\n"
                         "BuildFinished=true\nSuccess=true\nWarnings=2\n")

    def test_status_reports_missing_output_as_unavailable(self):
        receipts = self.slot / "slot-0/receipts"
        receipts.mkdir(parents=True)
        (receipts / "lane-build.unit.json").write_text(json.dumps({"start_ns": 1, "pid": os.getpid()}))
        with open(receipts / "lane-build.unit.lock", "w") as lock, \
                patch.object(self.module, "TARGET_ROOT", self.slot), \
                contextlib.redirect_stdout(io.StringIO()) as stdout:
            fcntl.flock(lock, fcntl.LOCK_EX)
            self.module.print_status("lane-build")
        self.assertIn("SubState=running\n", stdout.getvalue())
        self.assertIn("CargoOutput=none\n"
                      "BuildFinished=unavailable\nSuccess=unavailable\nWarnings=unavailable\n",
                      stdout.getvalue())

    def test_build_command_persists_complete_stdout_and_stderr(self):
        receipts = self.slot / "receipts"
        stdout_file = receipts / "lane-build.cargo.jsonl"
        stderr_file = receipts / "lane-build.cargo.stderr"
        script = (
            "import json,sys\n"
            "print(json.dumps({'reason':'compiler-message',\n"
            "  'message':{'level':'warning','message':'unused'}}))\n"
            "print(json.dumps({'reason':'compiler-artifact','target':{'name':'probe'}}))\n"
            "print(json.dumps({'reason':'build-finished','success':True}))\n"
            "sys.stderr.write('warning: unused variable\\n')\n"
            "sys.stderr.flush()\n")
        returncode, records = self.module.run_build_command(
            [sys.executable, "-c", script], stdout_file, stderr_file)
        self.assertEqual(returncode, 0)
        self.assertEqual([record["reason"] for record in records], ["compiler-artifact"])
        summary = self.module.cargo_output_summary(stdout_file)
        self.assertEqual(summary, {"build_finished": True, "success": True,
                                  "warning_count": 1})
        self.assertEqual(stderr_file.read_text(), "warning: unused variable\n")
        self.assertEqual(len(stdout_file.read_text().splitlines()), 3)


class StaleGuardDecisionTests(unittest.TestCase):
    def setUp(self):
        SlotBuildTests.setUp(self)
        self.tree = self.slot / "worktree"
        self.tree.mkdir()
        self.manifest = str(self.tree / "Cargo.toml")
        self.wow_sim = str(self.slot / "debug/wow-sim")
        self.integration = str(self.slot / "debug/deps/integration-2677a8ed69ae370c")
        self.lib = str(self.slot / "debug/libwow_ui_sim_dylib.so")
        self.lib_deps = str(self.slot / "debug/deps/libwow_ui_sim_dylib.so")

    def artifact(self, path, kind, name, fresh, executable=True):
        return {"package_id": f"path+file://{self.tree}#wow-ui-sim@0.1.0",
                "manifest_path": self.manifest,
                "target": {"kind": [kind], "name": name},
                "filenames": [path],
                "executable": path if executable else None,
                "fresh": fresh}

    def current(self, records, changes=("src/lib.rs",), cargo=None):
        return {"worktree": str(self.tree), "slot": str(self.slot),
                "cargo": cargo or ["cargo", "test", "-p", "wow-ui-sim",
                                   "--lib", "--test", "integration"],
                "changed_paths": list(changes),
                "content_changed_paths": list(changes),
                "target_inputs": {path: ["src/lib.rs"] for path in
                                  (self.wow_sim, self.integration)},
                "reported_artifacts": records}

    def test_unrequested_bin_is_ignored_by_stale_and_certification_guards(self):
        wow_sim = self.artifact(self.wow_sim, "bin", "wow-sim", True)
        integration = self.artifact(self.integration, "test", "integration", False)
        previous = {"debug/wow-sim": "before",
                    "debug/deps/integration-2677a8ed69ae370c": "same"}
        artifacts = {"debug/wow-sim": "after",
                     "debug/deps/integration-2677a8ed69ae370c": "same"}
        certificates = {"debug/deps/integration-2677a8ed69ae370c":
                        {"sha256": "same"}}
        self.assertEqual(self.module.find_stale_artifacts(
            self.current([wow_sim, integration]), previous, artifacts, certificates), [])
        # Cargo emits fresh bin records for integration-test builds without dep-info.
        _, errors = self.module.certify_artifacts(
            self.current([wow_sim]), None, {}, {}, {"files": {}, "aliases": {}})
        self.assertEqual(errors, [])

    def test_glob_selects_each_matching_test_target(self):
        cargo = ["cargo", "test", "--test", "integration_*"]
        requested = {name for name in ("integration_00", "integration_07", "run_tests_cli")
                     if self.module.target_is_requested(
                         cargo, self.artifact(self.integration, "test", name, True))}
        self.assertEqual(requested, {"integration_00", "integration_07"})

    def test_selected_bin_target_is_still_guarded(self):
        wow_sim = self.artifact(self.wow_sim, "bin", "wow-sim", True)
        current = self.current(
            [wow_sim], cargo=["cargo", "test", "--bin", "wow-sim"])
        previous = {"debug/wow-sim": "before"}
        artifacts = {"debug/wow-sim": "after"}
        self.assertEqual(self.module.find_stale_artifacts(
            current, previous, artifacts, {"debug/wow-sim": {"sha256": "after"}}),
            ["debug/wow-sim"])

    def test_rebuilt_unchanged_hash_with_prior_certificate_is_not_stale(self):
        integration = self.artifact(self.integration, "test", "integration", False)
        previous = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        artifacts = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        certificates = {"debug/deps/integration-2677a8ed69ae370c":
                        {"sha256": "same"}}
        self.assertEqual(self.module.find_stale_artifacts(
            self.current([integration]), previous, artifacts, certificates), [])

    def test_rebuilt_unchanged_hash_without_prior_certificate_is_stale(self):
        integration = self.artifact(self.integration, "test", "integration", False)
        previous = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        artifacts = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        self.assertEqual(self.module.find_stale_artifacts(
            self.current([integration]), previous, artifacts, {}),
            ["debug/deps/integration-2677a8ed69ae370c"])

    def test_prior_certificate_for_other_bytes_is_stale(self):
        integration = self.artifact(self.integration, "test", "integration", False)
        previous = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        artifacts = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        certificates = {"debug/deps/integration-2677a8ed69ae370c":
                        {"sha256": "other"}}
        self.assertEqual(self.module.find_stale_artifacts(
            self.current([integration]), previous, artifacts, certificates),
            ["debug/deps/integration-2677a8ed69ae370c"])

    def test_reused_artifact_with_changed_inputs_is_stale(self):
        integration = self.artifact(self.integration, "test", "integration", True)
        previous = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        artifacts = {"debug/deps/integration-2677a8ed69ae370c": "same"}
        certificates = {"debug/deps/integration-2677a8ed69ae370c":
                        {"sha256": "same"}}
        self.assertEqual(self.module.find_stale_artifacts(
            self.current([integration]), previous, artifacts, certificates),
            ["debug/deps/integration-2677a8ed69ae370c"])

    def test_receipt_records_dylib_hash_for_both_load_paths(self):
        record = self.artifact(self.lib, "dylib", "wow_ui_sim_dylib", False,
                               executable=False)
        current = self.current([record], changes=())
        current["artifacts"] = {"debug/libwow_ui_sim_dylib.so": "deadbeef",
                                "debug/deps/libwow_ui_sim_dylib.so": "deadbeef"}
        receipt = self.module.summarize_receipt(current)
        self.assertEqual(receipt["dylib_sha256"], {
            "debug/libwow_ui_sim_dylib.so": "deadbeef",
            "debug/deps/libwow_ui_sim_dylib.so": "deadbeef"})


class MountedDepInfoTests(unittest.TestCase):
    def setUp(self):
        SlotBuildTests.setUp(self)
        self.tree = self.slot / "worktree"
        self.tree.mkdir()
        self.target = self.slot / "targets/slot-2"
        self.target.mkdir(parents=True)
        self.source_root = self.slot / "source-mounts"
        self.mount = self.source_root / "slot-2"
        source_patch = patch.object(self.module, "SOURCE_ROOT", self.source_root)
        source_patch.start()
        self.addCleanup(source_patch.stop)
        self.current = {
            "worktree": str(self.tree), "slot": str(self.target),
            "package_roots": {"probe": [str(self.mount)]},
            "changed_paths": [], "content_changed_paths": [], "reported_artifacts": [],
        }

    def add_dep_info(self, name, content):
        binary = self.target / name
        binary.parent.mkdir(parents=True, exist_ok=True)
        binary.write_bytes(b"unchanged executable")
        binary.chmod(0o755)
        binary.with_suffix(".d").write_text(content)
        self.current["reported_artifacts"].append({
            "executable": str(binary), "fresh": True, "package_id": "probe",
            "manifest_path": str(self.mount / "Cargo.toml"),
        })
        return str(binary)

    def load_real_fixtures(self):
        fixtures = Path(__file__).parent / "fixtures/slot-build-dep-info"
        names = ["debug/wow-sim", "debug/wow-cli",
                 "debug/deps/integration-7df7921f32c569e7"]
        for name in names:
            content = (fixtures / (Path(name).name + ".d")).read_text()
            content = content.replace("/home/osso/.cache/wow-ui-sim-targets/slot-0",
                                      str(self.target))
            content = content.replace("/home/osso/.cache/wow-ui-sim-srcmount/slot-0",
                                      str(self.mount))
            self.add_dep_info(name, content)

    def read_inputs(self, changed):
        self.current["changed_paths"] = changed
        self.current["content_changed_paths"] = changed
        snapshot = self.module.read_dep_info_snapshot(self.target, self.tree)
        inputs, errors = self.module.read_target_inputs(self.current, snapshot, snapshot)
        self.current.update(target_inputs=inputs, dep_info_errors=errors)
        return inputs, errors

    def test_real_mounted_lib_diff_judges_both_application_targets(self):
        self.load_real_fixtures()
        inputs, errors = self.read_inputs(["src/lib.rs"])
        self.assertEqual(errors, [])
        self.assertIn("src/lib.rs", inputs[str(self.target / "debug/wow-sim")])
        hashes = {name: "same" for name in ["debug/wow-sim", "debug/wow-cli",
                  "debug/deps/integration-7df7921f32c569e7"]}
        self.assertEqual(self.module.find_stale_artifacts(self.current, hashes, hashes),
                         ["debug/wow-cli", "debug/wow-sim"])

    def test_real_mounted_test_diff_judges_only_integration_target(self):
        self.load_real_fixtures()
        inputs, errors = self.read_inputs(["tests/fast_handler_late_bind.rs"])
        self.assertEqual(errors, [])
        self.assertEqual(self.module.find_stale_artifacts(self.current, {}, {}),
                         ["debug/deps/integration-7df7921f32c569e7"])

    def test_mounted_and_worktree_escaped_inputs_are_repo_relative(self):
        binary = self.target / "debug/escaped"
        content = (f"{binary}: {self.mount}/src/space\\ name$$.rs \\\n"
                   f" {self.tree}/src/worktree\\ name$$.rs \\\n"
                   " src/relative\\ name$$.rs /registry/external.rs "
                   "/toolchain/lib.rs /home/osso/.cargo/git/checkouts/lib.rs "
                   f"{self.mount}-other/src/outside.rs\n")
        executable = self.add_dep_info("debug/escaped", content)
        inputs, errors = self.read_inputs(["src/space name$.rs"])
        self.assertEqual(errors, [])
        self.assertEqual(set(inputs[executable]), {
            "src/space name$.rs", "src/worktree name$.rs", "src/relative name$.rs",
            "build.rs", "Cargo.toml", "Cargo.lock",
        })
        self.assertEqual(self.module.find_stale_artifacts(self.current, {}, {}),
                         ["debug/escaped"])

    def test_mounted_inputs_use_recorded_worktree_and_require_original_ancestors(self):
        (self.tree / "crates/probe").mkdir(parents=True)
        (self.tree / "src").mkdir()
        source = self.tree / "src/lib.rs"
        source.write_text("current input")
        (self.tree / "Cargo.lock").write_text(
            'version = 3\n[[package]]\nname = "probe"\nversion = "0.1.0"\n')
        self.mount.mkdir(parents=True)
        for name in ("crates", "src"):
            (self.mount / name).symlink_to(self.slot / "removed" / name)
        mounted_input = self.mount / "crates/probe/../../src/lib.rs"
        binary = self.target / "debug/probe"
        self.add_dep_info("debug/probe", f"{binary}: {mounted_input}\n")
        self.current["reported_artifacts"][0].update(
            fresh=False, package_id=f"path+file://{self.mount}#probe@0.1.0")
        artifacts = {"debug/probe": hashlib.sha256(binary.read_bytes()).hexdigest()}
        snapshot = self.module.read_dep_info_snapshot(self.target, self.tree)
        before = self.module.read_input_hashes(
            self.tree, ["src/lib.rs", "build.rs", "Cargo.toml", "Cargo.lock"])

        certificates, errors = self.module.certify_artifacts(
            self.current, None, before, artifacts, snapshot)

        self.assertEqual(errors, [])
        self.assertEqual(certificates["debug/probe"]["inputs"]["src/lib.rs"],
                         hashlib.sha256(source.read_bytes()).hexdigest())

        (self.tree / "crates/probe").rmdir()
        certificates, errors = self.module.certify_artifacts(
            self.current, None, before, artifacts, snapshot)
        self.assertEqual(certificates, {})
        self.assertEqual(errors, [f"missing compiler input content for {binary}: "
                                  f"{mounted_input} (dep-info: {binary.with_suffix('.d')})"])

    def test_real_utility_dep_info_maps_ct_bins_slot_mount(self):
        fixture = Path(__file__).parent / "fixtures/slot-build-dep-info/ct-bins-utility.d"
        content = fixture.read_text().replace(
            "/home/osso/.cache/wow-ui-sim-targets/slot-2", str(self.target))
        content = content.replace("/home/osso/.cache/wow-ui-sim-srcmount",
                                  str(self.source_root))
        for name in ["bench_spellbook", "bench_steady_state", "bench_talents",
                     "panel-visual-metrics"]:
            self.add_dep_info("debug/" + name, content.replace("bench_spellbook", name))
        inputs, errors = self.read_inputs(["src/lib.rs"])
        self.assertEqual(errors, [])
        for record in self.current["reported_artifacts"]:
            self.assertIn("src/lib.rs", inputs[record["executable"]])
        self.assertEqual(len(self.module.find_stale_artifacts(self.current, {}, {})), 4)

    def load_slot1_integration_bins(self):
        fixture = Path(__file__).parent / "fixtures/slot-build-dep-info/slot-1-integration-bins.json"
        entries = json.loads(fixture.read_text())
        for entry in entries:
            serialized = json.dumps(entry).replace(
                "/home/osso/.cache/wow-ui-sim-targets/slot-1", str(self.target))
            serialized = serialized.replace(
                "/home/osso/.cache/wow-ui-sim-srcmount/slot-1", str(self.mount))
            entry = json.loads(serialized)
            dep_info = Path(entry["dep_info_path"])
            dep_info.parent.mkdir(parents=True, exist_ok=True)
            dep_info.write_text(entry["dep_info"])
            hashed_binary = dep_info.with_suffix("")
            hashed_binary.write_bytes(b"rebuilt utility")
            hashed_binary.chmod(0o755)
            Path(entry["record"]["executable"]).hardlink_to(hashed_binary)
            self.current["reported_artifacts"].append(entry["record"])

    def test_real_slot1_integration_bins_use_hashed_dep_info(self):
        self.load_slot1_integration_bins()
        inputs, errors = self.read_inputs(["src/bin/bench_spellbook.rs"])
        self.assertEqual(errors, [])
        executable = str(self.target / "debug/bench_spellbook")
        self.assertIn("src/bin/bench_spellbook.rs", inputs[executable])
        self.assertEqual(self.module.find_stale_artifacts(self.current, {}, {}),
                         ["debug/bench_spellbook"])
        hashes = {"debug/bench_spellbook": "rebuilt"}
        self.assertEqual(self.module.find_stale_artifacts(self.current, {}, hashes), [])

    def test_hashed_dep_info_takes_precedence_over_uplifted_dep_info(self):
        self.load_slot1_integration_bins()
        for record in self.current["reported_artifacts"]:
            Path(record["executable"]).with_suffix(".d").write_text("invalid uplift")
        _, errors = self.read_inputs(["src/bin/bench_spellbook.rs"])
        self.assertEqual(errors, [])

    def test_cargo_unit_dep_info_takes_precedence_over_uplifted_dep_info(self):
        binary = self.target / "debug/probe"
        self.add_dep_info("debug/probe", f"{binary}: {self.mount}/src/removed.rs\n")
        unit = binary.parent / "build/probe/0123456789abcdef/out/probe"
        unit.parent.mkdir(parents=True)
        unit.hardlink_to(binary)
        unit.with_suffix(".d").write_text(f"{unit}: {self.mount}/src/current.rs\n")
        other = unit.with_name("probe-other")
        other.write_bytes(binary.read_bytes())
        other.chmod(0o755)
        other.with_suffix(".d").write_text(f"{other}: {self.mount}/src/unrelated.rs\n")

        inputs, errors = self.read_inputs([])
        self.assertEqual(errors, [])
        self.assertEqual(set(inputs[str(binary)]), {
            "src/current.rs", "build.rs", "Cargo.toml", "Cargo.lock",
        })

        unit.with_suffix(".d").write_text("unreadable as dep-info")
        _, errors = self.read_inputs([])
        self.assertIn(f"unreadable dep-info {unit.with_suffix('.d')}", errors[0])

    def test_reported_hashed_filename_selects_dep_info_without_hardlink(self):
        self.load_slot1_integration_bins()
        record = self.current["reported_artifacts"][-1]
        binary = Path(record["executable"])
        hashed = next((binary.parent / "deps").glob("bench_spellbook-*"))
        if hashed.suffix == ".d":
            hashed = hashed.with_suffix("")
        record["filenames"].append(str(hashed))
        binary.unlink()
        binary.write_bytes(b"copied uplift")
        binary.chmod(0o755)
        _, errors = self.read_inputs(["src/bin/bench_spellbook.rs"])
        self.assertEqual(errors, [])

    def test_unrelated_repo_package_without_dep_info_fails_closed(self):
        self.add_dep_info("debug/known", "known: src/lib.rs\n")
        self.current["reported_artifacts"].append({
            "executable": str(self.target / "debug/unrelated"), "fresh": False,
            "package_id": "unrelated", "manifest_path": str(self.mount / "other/Cargo.toml"),
        })
        self.current["package_roots"]["unrelated"] = [str(self.mount / "other")]
        _, errors = self.read_inputs(["src/lib.rs"])
        self.assertIn("missing dep-info", "; ".join(errors))

    def test_make_continuation_separates_adjacent_input_words(self):
        binary = self.target / "debug/continued"
        content = (f"{binary}: {self.mount}/src/first.rs\\\n"
                   f"{self.mount}/src/second.rs\n")
        executable = self.add_dep_info("debug/continued", content)
        inputs, errors = self.read_inputs(["src/second.rs"])
        self.assertEqual(errors, [])
        self.assertIn("src/first.rs", inputs[executable])
        self.assertIn("src/second.rs", inputs[executable])
        self.assertEqual(self.module.find_stale_artifacts(self.current, {}, {}),
                         ["debug/continued"])

    def test_zero_repo_inputs_fail_closed_before_package_inputs_are_added(self):
        for changed in [["src/lib.rs"], ["Cargo.toml"]]:
            with self.subTest(changed=changed):
                self.current["reported_artifacts"] = []
                binary = self.target / "debug/external"
                self.add_dep_info("debug/external", f"{binary}: /registry/input.rs\n")
                inputs, errors = self.read_inputs(changed)
                self.assertTrue(errors, "external-only dep-info must fail closed")
                self.assertIn("zero repo-relative inputs", "; ".join(errors))
                with self.assertRaisesRegex(ValueError, "zero repo-relative inputs"):
                    self.module.finish_build(self.target, self.target / "receipt.json",
                                             self.current, None, {}, 0)

    def test_unmappable_dep_info_rejects_even_identical_content(self):
        binary = self.target / "debug/external"
        self.add_dep_info("debug/external", f"{binary}: /registry/input.rs\n")
        self.current["changed_paths"] = ["src/lib.rs"]
        snapshot = self.module.read_dep_info_snapshot(self.target, self.tree)
        inputs, errors = self.module.read_target_inputs(self.current, snapshot, snapshot)
        self.assertIn("zero repo-relative inputs", "; ".join(errors))
        self.current.update(target_inputs=inputs, dep_info_errors=errors)
        receipt = self.target / "receipt.json"
        with self.assertRaisesRegex(ValueError, "zero repo-relative inputs"):
            self.module.finish_build(self.target, receipt, self.current, None, {}, 0)

    def test_complete_dep_info_allows_diff_outside_compiler_inputs(self):
        binary = self.target / "debug/unrelated"
        self.add_dep_info("debug/unrelated", f"{binary}: {self.mount}/src/other.rs\n")
        for changed in ["src/unused.rs", "docs/spec.md", "runtime/not-embedded.lua"]:
            with self.subTest(changed=changed):
                _, errors = self.read_inputs([changed])
                self.assertEqual(errors, [])
                self.module.finish_build(self.target, self.target / "receipt.json",
                                         self.current, None, {}, 0)

    def load_slot0_ptr_build(self):
        fixture = Path(__file__).parent / "fixtures/slot-build-dep-info/slot-0-ptr-i4b2-five-build.json"
        value = json.loads(fixture.read_text())
        serialized = json.dumps(value).replace(value["worktree"], str(self.tree))
        serialized = serialized.replace(value["slot"], str(self.target))
        serialized = serialized.replace("/home/osso/.cache/wow-ui-sim-srcmount/slot-0",
                                        str(self.mount))
        value = json.loads(serialized)
        for name, content in value.pop("dep_info").items():
            path = self.target / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        for name, aliases in value.pop("aliases").items():
            binary = self.target / name
            binary.write_bytes(b"rebuilt")
            binary.chmod(0o755)
            for alias in aliases:
                (self.target / alias).hardlink_to(binary)
        self.current = value
        return value["previous"], value["artifacts"]

    def test_real_slot0_library_diff_accepts_rebuilt_library_on_own_inputs(self):
        previous, artifacts = self.load_slot0_ptr_build()
        inputs, errors = self.read_inputs(self.current["content_changed_paths"])
        self.assertEqual(errors, [])
        library = self.current["reported_artifacts"][0]
        library_inputs = inputs[library["filenames"][0]]
        self.assertIn("src/c_api/ptr_i4_game_rules.rs", library_inputs)
        self.assertIn("src/lua_api/globals/game_rules.rs", library_inputs)
        for record in self.current["reported_artifacts"][1:]:
            self.assertNotIn("src/c_api/ptr_i4_game_rules.rs", inputs[record["executable"]])
        self.module.finish_build(self.target, self.target / "receipt.json",
                                 self.current, previous, artifacts, 0)
        self.assertEqual(json.loads((self.target / "receipt.json").read_text())["result"],
                         "success")

    def test_real_slot0_executable_own_diff_rejects_each_unchanged_hash(self):
        previous, artifacts = self.load_slot0_ptr_build()
        for name, source in [("debug/wow-sim", "src/bin/wow_sim/main.rs"),
                             ("debug/deps/integration-0702448e9a6092df", "tests/integration.rs")]:
            with self.subTest(name=name):
                self.read_inputs([source])
                unchanged = dict(artifacts, **{name: previous["artifacts"][name]})
                self.assertEqual(self.module.find_stale_artifacts(
                    self.current, previous["artifacts"], unchanged), [name])

    def test_real_slot0_embedded_lua_is_a_compiler_input(self):
        previous, artifacts = self.load_slot0_ptr_build()
        changed = ["src/lua_api/env_init/runtime_surface_bootstrap.lua"]
        inputs, errors = self.read_inputs(changed)
        self.assertEqual(errors, [])
        library = self.current["reported_artifacts"][0]
        self.assertIn(changed[0], inputs[library["filenames"][0]])
        library["fresh"] = True
        self.assertEqual(self.module.find_stale_artifacts(
            self.current, previous["artifacts"], previous["artifacts"]),
            ["debug/deps/integration-0702448e9a6092df",
             "debug/deps/libwow_ui_sim-45d2a5ba882881e5.rlib"])

    def test_real_slot0_fresh_library_requires_previous_dep_info(self):
        self.load_slot0_ptr_build()
        library = self.current["reported_artifacts"][0]
        self.assertEqual(library["target"]["name"], "wow_ui_sim")
        library["fresh"] = True
        before = self.module.read_dep_info_snapshot(self.target, self.tree)
        del before["files"][str(self.target / "debug/deps/wow_ui_sim-45d2a5ba882881e5.d")]
        after = self.module.read_dep_info_snapshot(self.target, self.tree)
        _, errors = self.module.read_target_inputs(self.current, before, after)
        self.assertTrue(errors, "fresh library cannot certify missing previous inputs")

    def test_transitive_path_library_is_judged_without_executable_mapping(self):
        binary = self.target / "debug/probe"
        self.add_dep_info("debug/probe", f"{binary}: {self.mount}/src/main.rs\n")
        self.current["package_roots"]["probe"].append(str(self.mount / "dep"))
        self.current["package_roots"]["dep"] = [
            str(self.mount / "dep"), str(self.mount / "leaf")]

        self.current["package_roots"]["leaf"] = [str(self.mount / "leaf")]
        for name, source in [("dep", "dep/src/lib.rs"), ("leaf", "leaf/data/config.lua")]:
            artifact = self.target / f"debug/deps/lib{name}-123.rlib"
            artifact.parent.mkdir(parents=True, exist_ok=True)
            artifact.with_name(f"{name}-123.d").write_text(
                f"{artifact}: {self.mount}/{source}\n")
            self.current["reported_artifacts"].append({
                "package_id": name, "manifest_path": str(self.mount / name / "Cargo.toml"),
                "target": {"name": name, "kind": ["lib"]},
                "filenames": [str(artifact)], "executable": None, "fresh": False,
            })
        inputs, errors = self.read_inputs(["leaf/data/config.lua"])
        self.assertEqual(errors, [])
        self.assertNotIn("leaf/data/config.lua", inputs[str(binary)])
        self.assertIn("leaf/data/config.lua", inputs[str(self.target / "debug/deps/libleaf-123.rlib")])
        hashes = {"debug/probe": "same"}
        self.assertEqual(self.module.find_stale_artifacts(self.current, hashes, hashes), [])
        self.current["reported_artifacts"][-1]["fresh"] = True
        self.assertEqual(self.module.find_stale_artifacts(self.current, hashes, hashes),
                         ["debug/deps/libleaf-123.rlib"])

    def test_fix11_real_sim_toc_fresh_library_rejects_its_own_change(self):
        previous, artifacts = self.load_slot0_ptr_build()
        artifact = self.target / "debug/deps/libsim_toc-c9659c1ae6dcefe3.rlib"
        artifact.with_name("sim_toc-c9659c1ae6dcefe3.d").write_text(
            f"{artifact}: crates/sim-toc/src/lib.rs\n")
        self.current["reported_artifacts"].append({
            "package_id": f"path+file://{self.mount}/crates/sim-toc#0.1.0",
            "manifest_path": str(self.mount / "crates/sim-toc/Cargo.toml"),
            "target": {"name": "sim_toc", "kind": ["lib"]},
            "filenames": [str(artifact)], "executable": None, "fresh": True,
        })
        self.read_inputs(["crates/sim-toc/src/lib.rs"])
        with self.assertRaisesRegex(ValueError, "stale artifacts"):
            self.module.finish_build(self.target, self.target / "receipt.json",
                                     self.current, previous, previous["artifacts"], 0)
        self.assertEqual(json.loads((self.target / "receipt.json").read_text())["result"],
                         "stale-artifacts")

    def test_fix11_dev_only_library_does_not_require_normal_bin_rebuild(self):
        (self.tree / "src").mkdir()
        (self.tree / "src/main.rs").write_text("fn main() {}")
        (self.tree / "dep/src").mkdir(parents=True)
        (self.tree / "dep/src/lib.rs").write_text("pub fn helper() {}")
        (self.tree / "Cargo.toml").write_text(
            '[package]\nname="app"\nversion="0.1.0"\nedition="2021"\n'
            '[dev-dependencies]\ndep={path="dep"}\n')
        (self.tree / "dep/Cargo.toml").write_text(
            '[package]\nname="dep"\nversion="0.1.0"\nedition="2021"\n')
        roots = self.module.read_package_roots(self.tree)
        app_id = next(key for key in roots if "#app@" in key)
        binary = self.target / "debug/app"
        self.add_dep_info("debug/app", f"{binary}: {self.mount}/src/main.rs\n")
        self.current["reported_artifacts"][0]["package_id"] = app_id
        self.current["package_roots"] = {
            key: [path.replace(str(self.tree), str(self.mount)) for path in paths]
            for key, paths in roots.items()}
        artifact = self.target / "debug/deps/libdep-123.rlib"
        artifact.parent.mkdir(parents=True, exist_ok=True)
        artifact.with_name("dep-123.d").write_text(
            f"{artifact}: {self.mount}/dep/src/lib.rs\n")
        self.current["reported_artifacts"].append({
            "package_id": f"path+file://{self.mount}/dep#0.1.0",
            "manifest_path": str(self.mount / "dep/Cargo.toml"),
            "target": {"name": "dep", "kind": ["lib"]},
            "filenames": [str(artifact)], "executable": None, "fresh": False,
        })
        self.read_inputs(["dep/src/lib.rs"])
        hashes = {"debug/app": "same"}
        try:
            self.module.finish_build(self.target, self.target / "receipt.json",
                                     self.current, {"artifacts": hashes}, hashes, 0)
        except ValueError as error:
            self.fail(f"dev-only library must not require a normal bin rebuild: {error}")
        self.assertEqual(json.loads((self.target / "receipt.json").read_text())["result"],
                         "success")

    def test_fix11_explicit_external_records_are_excluded(self):
        for source in ["registry+https://index.crates.io/dep#0.1.0",
                       "git+https://example.org/dep#123"]:
            with self.subTest(source=source):
                self.current["reported_artifacts"] = [{
                    "package_id": source, "manifest_path": "/external/dep/Cargo.toml",
                    "target": {"name": "dep", "src_path": "/external/dep/src/lib.rs"},
                    "filenames": [str(self.target / "debug/deps/libdep-123.rlib")],
                    "executable": None, "fresh": True,
                }]
                _, errors = self.read_inputs(["src/lib.rs"])
                self.assertEqual(errors, [])
                self.module.finish_build(self.target, self.target / "receipt.json",
                                         self.current, None, {}, 0)

    def test_fix11_repo_owned_libraries_fail_closed_for_zero_or_missing_inputs(self):
        utility = self.source_root / "ct-bins-slot-2"
        for root in [self.tree, self.mount, utility]:
            for ownership_field in ["manifest_path", "src_path"]:
                for bad_inputs in [None, "/registry/external.rs"]:
                    with self.subTest(root=root, field=ownership_field, inputs=bad_inputs):
                        artifact = self.target / "debug/deps/libdep-123.rlib"
                        dep_info = artifact.with_name("dep-123.d")
                        artifact.parent.mkdir(parents=True, exist_ok=True)
                        dep_info.unlink(missing_ok=True)
                        if bad_inputs:
                            dep_info.write_text(f"{artifact}: {bad_inputs}\n")
                        record = {
                            "package_id": f"path+file://{root}#dep@0.1.0",
                            "target": {"name": "dep", "kind": ["lib"]},
                            "filenames": [str(artifact)], "executable": None, "fresh": False,
                        }
                        if ownership_field == "manifest_path":
                            record["manifest_path"] = str(root / "Cargo.toml")
                        else:
                            record["target"]["src_path"] = str(root / "src/lib.rs")
                        self.current["reported_artifacts"] = [record]
                        self.read_inputs([])
                        with self.assertRaisesRegex(ValueError, "dep-info|zero repo-relative"):
                            self.module.finish_build(self.target, self.target / "receipt.json",
                                                     self.current, None, {}, 0)

    def test_fix11_unread_source_change_is_informational(self):
        binary = self.target / "debug/app"
        self.add_dep_info("debug/app", f"{binary}: {self.mount}/src/main.rs\n")
        self.read_inputs(["src/unused.rs", "docs/spec.md", "tools/helper.py"])
        self.module.finish_build(self.target, self.target / "receipt.json",
                                 self.current, None, {}, 0)
        receipt = json.loads((self.target / "receipt.json").read_text())
        self.assertEqual(receipt["result"], "success")
        self.assertIn("src/unused.rs", receipt["unread_package_paths"])

    def test_real_slot0_missing_library_dep_info_fails_closed(self):
        self.load_slot0_ptr_build()
        (self.target / "debug/deps/wow_ui_sim-45d2a5ba882881e5.d").unlink()
        _, errors = self.read_inputs(self.current["content_changed_paths"])
        self.assertTrue(errors)


class DirectoryInputDigestTests(unittest.TestCase):
    setUp = SlotBuildTests.setUp

    def digest(self, path):
        return self.module.read_input_hashes(self.slot, [str(path)])[str(path)]

    def test_tree_digest_is_relative_and_independent_of_creation_order(self):
        left, right = self.slot / "left", self.slot / "right"
        for root, names in [(left, ["a", "b"]), (right, ["b", "a"])]:
            (root / "nested").mkdir(parents=True)
            for name in names:
                (root / "nested" / name).write_text(name)
        self.assertEqual(self.digest(left), self.digest(right))
        (right / "nested/a").rename(right / "nested/c")
        self.assertNotEqual(self.digest(left), self.digest(right))

    def test_tree_digest_follows_file_and_directory_symlinks(self):
        root, target = self.slot / "tree", self.slot / "target"
        root.mkdir()
        target.mkdir()
        value = target / "value"
        value.write_text("original")
        for name, referent in [("file", value), ("directory", target)]:
            with self.subTest(name=name):
                link = root / name
                link.symlink_to(referent)
                before = self.digest(root)
                value.write_text("changed")
                self.assertNotEqual(before, self.digest(root))
                value.write_text("original")
                link.unlink()

    def test_directory_symlink_parent_traversal_preserves_real_input(self):
        (self.slot / "actual/nested").mkdir(parents=True)
        (self.slot / "actual/input").mkdir()
        (self.slot / "actual/input/value").write_text("actual")
        (self.slot / "input").mkdir()
        (self.slot / "input/value").write_text("decoy")
        link = self.slot / "link"
        link.symlink_to(self.slot / "actual/nested")
        spelling = link / "../input"
        self.assertEqual(self.digest(spelling), self.digest(self.slot / "actual/input"))
        self.assertNotEqual(self.digest(spelling), self.digest(self.slot / "input"))
        link.unlink()
        self.assertIsNone(self.digest(spelling))

    def test_directory_digest_cannot_equal_file_content_digest(self):
        root = self.slot / "tree"
        root.mkdir()
        directory_digest = self.digest(root)
        root.rmdir()
        root.write_bytes(b"directory\0")
        self.assertNotEqual(directory_digest, self.digest(root))

    def test_cyclic_directory_symlink_fails_closed(self):
        root = self.slot / "tree"
        root.mkdir()
        (root / "loop").symlink_to(root)
        with self.assertRaisesRegex(ValueError, "cyclic directory input"):
            self.digest(root)


class SourceFreshnessTests(unittest.TestCase):
    def setUp(self):
        SlotBuildTests.setUp(self)
        self.tree = self.slot / "tree"
        self.tree.mkdir()
        self.git("init", "-q")
        self.git("config", "user.email", "test@example.com")
        self.git("config", "user.name", "Test")
        (self.tree / "src").mkdir()
        (self.tree / "src/main.rs").write_text('fn main() { println!("A"); }')
        (self.tree / "Cargo.toml").write_text('[package]\nname="probe"\nversion="0.1.0"\n')
        (self.tree / "Cargo.lock").write_text('version = 3\n[[package]]\nname = "probe"\nversion = "0.1.0"\n')
        self.git("add", ".")
        self.git("commit", "-qm", "A")

    def git(self, *args):
        return subprocess.check_output(["git", "-C", str(self.tree), *args])

    def prepare(self, previous=None):
        self.assertTrue(callable(getattr(self.module, "prepare_source", None)),
                        "launcher does not invalidate older source mtimes")
        return self.module.prepare_source(self.tree, previous)

    def run_library_step(self, profile, fresh=False, mutation="", executable=False):
        """Run a separate worker against persistent outputs, without Cargo."""
        import sys
        (self.slot / ".owner").write_text("test-owner")
        filename = f"probe-{profile}" if executable else f"libprobe-{profile}.rmeta"
        binary = self.slot / "debug/deps" / filename
        emitter = (
            'import json,sys; from pathlib import Path\n'
            'binary,source=map(Path,sys.argv[1:3])\n'
            'fresh=json.loads(sys.argv[3])\n'
            'if not fresh:\n'
            '    binary.parent.mkdir(parents=True,exist_ok=True)\n'
            '    binary.write_bytes(source.read_bytes())\n'
            '    binary.with_suffix(".d").write_text(str(binary)+": src/main.rs\\n")\n'
            'exec(sys.argv[4])\n'
            f'print(json.dumps({{"reason":"compiler-artifact","package_id":{f"path+file://{self.tree}#probe@0.1.0"!r},"filenames":[str(binary)],\n'
            '    "executable":str(binary) if json.loads(sys.argv[5]) else None,"fresh":fresh}))\n'
        )
        request = self.slot / "library-request.json"
        receipt = self.slot / "library-receipt.json"
        request.write_text(json.dumps({
            "slot": str(self.slot), "worktree": str(self.tree), "owner": "test-owner",
            "unit": "library-step", "receipt": str(receipt),
            "cargo": [sys.executable, "-c", emitter, str(binary),
                      str(self.tree / "src/main.rs"), json.dumps(fresh), mutation,
                      json.dumps(executable)]}))
        result = subprocess.run(
            [sys.executable, "-B", str(SCRIPT), "--execute", str(request)],
            capture_output=True)
        return result, json.loads(receipt.read_text())

    def prime_dirty_test_executable(self):
        tests = self.tree / "tests"
        tests.mkdir()
        for name in ["first.rs", "second.rs"]:
            (tests / name).write_text("original test")
        self.git("add", "tests")
        self.git("commit", "-qm", "test inputs")
        for name in ["first.rs", "second.rs"]:
            (tests / name).write_text("uncommitted test")
        (tests / "shared.rs").write_text("untracked shared input")
        (self.tree / "src/main.rs").write_text("uncommitted library comment")
        mutation = ('binary.write_bytes(b"unchanged test executable"); '
                    'binary.with_suffix(".d").write_text(str(binary) + '
                    '": tests/first.rs tests/second.rs tests/shared.rs\\n")')
        result, receipt = self.run_library_step("retail", mutation=mutation, executable=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        return mutation, receipt

    def test_execute_releases_lease_on_success_and_failure(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse((self.slot / ".owner").exists())
        self.assertEqual((self.slot / ".owner.released.test-owner").read_text(), "test-owner")
        result, _ = self.run_library_step("retail", mutation="raise SystemExit(7)")
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse((self.slot / ".owner").exists())
        self.assertEqual((self.slot / ".owner.released.test-owner").read_text(), "test-owner")

    def test_dirty_manifest_then_source_edit_accepts_fresh_build_script(self):
        build_source = self.tree / "build.rs"
        build_source.write_text("fn main() {}\n")
        self.git("add", "build.rs")
        self.git("commit", "-qm", "Add build script")
        manifest = self.tree / "Cargo.toml"
        with manifest.open("a") as stream:
            stream.write("# persistent dirty manifest\n")
        script_name = "debug/build/probe-0123456789abcdef/build-script-build"
        script = self.slot / script_name
        script.parent.mkdir(parents=True)
        script.write_bytes(b"compiled build script")
        script.with_suffix(".d").write_text(f"{script}: {build_source}\n")
        record = {"reason": "compiler-artifact",
                  "package_id": f"path+file://{self.tree}#probe@0.1.0", "manifest_path": str(manifest),
                  "target": {"name": "build-script-build", "kind": ["custom-build"]},
                  "filenames": [str(script)], "fresh": False}
        result, first = self.run_library_step("retail", mutation=f"print({json.dumps(record)!r})")
        self.assertEqual(result.returncode, 0, result.stderr)
        manifest_mtime = manifest.stat().st_mtime_ns

        (self.tree / "src/main.rs").write_text('fn main() { println!("B"); }')
        record["fresh"] = True
        result, second = self.run_library_step("retail", mutation=f"print({json.dumps(record)!r})")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(second["result"], "success")
        self.assertEqual(second["dirty_paths"], ["Cargo.toml", "src/main.rs"])
        self.assertEqual(second["changed_paths"], ["src/main.rs"])
        self.assertEqual(manifest.stat().st_mtime_ns, manifest_mtime)
        self.assertEqual(second["artifacts"][script_name], first["artifacts"][script_name])

    def test_dirty_prime_then_library_edit_accepts_identical_test_executable(self):
        mutation, first = self.prime_dirty_test_executable()
        (self.tree / "src/main.rs").write_text("changed library comment only")
        result, receipt = self.run_library_step("retail", mutation=mutation, executable=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        self.assertEqual(receipt["artifacts"], first["artifacts"])
        self.assertEqual(receipt["content_changed_paths"], ["src/main.rs"])

    def test_dirty_prime_then_test_edit_accepts_identical_rebuilt_test_executable(self):
        mutation, first = self.prime_dirty_test_executable()
        (self.tree / "tests/first.rs").write_text("genuinely changed test")
        result, receipt = self.run_library_step("retail", mutation=mutation, executable=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        self.assertEqual(receipt["artifacts"], first["artifacts"])
        self.assertIn("tests/first.rs", receipt["content_changed_paths"])

    def test_dirty_prime_then_test_edit_rejects_reused_test_executable(self):
        _, first = self.prime_dirty_test_executable()
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        (self.tree / "tests/first.rs").write_text("genuinely changed test")
        result, receipt = self.run_library_step("retail", fresh=True, executable=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertEqual(receipt["artifacts"], first["artifacts"])
        self.assertIn("tests/first.rs", receipt["content_changed_paths"])
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)

    def build_directory_library(self, executable=False):
        directory = self.tree / "tests/nested"
        directory.mkdir(parents=True)
        (directory / "case.rs").write_text("original case")
        self.git("add", ".")
        self.git("commit", "-qm", "directory build input")
        mutation = ('binary.write_bytes(source.read_bytes() + '
                    '(source.parent.parent / "tests/nested/case.rs").read_bytes()); '
                    'binary.with_suffix(".d").write_text('
                    'str(binary)+": src/main.rs tests\\n")')
        result, receipt = self.run_library_step("retail", mutation=mutation,
                                                executable=executable)
        self.assertEqual(result.returncode, 0, result.stderr)
        return receipt

    def test_directory_input_unchanged_tree_reuses_certificate(self):
        first = self.build_directory_library()
        # Content, not timestamps, determines freshness.
        os.utime(self.tree / "tests/nested/case.rs", (1, 1))
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["artifact_certificates_sha256"],
                         first["artifact_certificates_sha256"])
        output = self.slot / "debug/deps/libprobe-retail.rmeta"
        self.assertTrue(output.read_bytes().endswith(b"original case"))

    def test_receipt_records_cargo_output_paths(self):
        result, receipt = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        stdout_file = self.slot / "library-step.cargo.jsonl"
        stderr_file = self.slot / "library-step.cargo.stderr"
        self.assertEqual(receipt["cargo_stdout_file"], str(stdout_file))
        self.assertEqual(receipt["cargo_stderr_file"], str(stderr_file))
        self.assertIn('"reason": "compiler-artifact"', stdout_file.read_text())
        self.assertEqual(stderr_file.read_text(), "")

    def test_receipt_records_build_script_out_dirs_for_pruning(self):
        out = self.slot / "debug/build/quote-run456/out"
        mutation = ('print(json.dumps({"reason":"build-script-executed",'
                    f'"package_id":"quote","out_dir":{str(out)!r}}}))')
        result, receipt = self.run_library_step("retail", mutation=mutation)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["build_script_out_dirs"], [str(out)])
        self.assertLessEqual(abs(receipt["finished_ns"] - time.time_ns()), 60 * 10**9)
        self.assertTrue(all(record["reason"] == "compiler-artifact"
                            for record in receipt["reported_artifacts"]))

    def test_receipt_summarizes_certificates_kept_in_verified_identity(self):
        receipt = self.build_directory_library()
        verified = json.loads((self.slot / ".verified-source-identity.json").read_text())
        self.assertNotIn("artifact_certificates", receipt)
        certificates = verified["artifact_certificates"]
        self.assertGreater(len(certificates), 0)
        self.assertEqual(receipt["artifact_certificate_count"], len(certificates))
        self.assertEqual(receipt["artifact_certificates_sha256"], hashlib.sha256(
            json.dumps(certificates, sort_keys=True).encode()).hexdigest())

    def test_stat_cache_reuses_unchanged_bytes_and_rereads_rewrites(self):
        self.module.RACY_NS = 0
        path = self.slot / "input.rs"
        path.write_text("first")
        reads = []
        read = lambda: reads.append(path.read_text()) or reads[-1]
        self.assertEqual(self.module.stat_cached("text", path, read), "first")
        self.assertEqual(self.module.stat_cached("text", path, read), "first")
        self.assertEqual(reads, ["first"])
        time.sleep(0.02)
        path.write_text("other")
        self.assertEqual(self.module.stat_cached("text", path, read), "other")
        self.assertEqual(reads, ["first", "other"])

    def test_stat_cache_rereads_values_read_inside_racy_window(self):
        path = self.slot / "input.rs"
        path.write_text("just written")
        self.module.file_sha256(path)
        cache = self.slot / ".stat-cache.json"
        self.module.save_stat_cache(cache)
        self.assertEqual(json.loads(cache.read_text()), {})

    def test_persisted_stat_cache_cannot_hide_same_size_source_edit(self):
        self.build_directory_library()
        # The first build touches changed sources; once they age past the racy
        # window, an unrelated build stores their digests.
        time.sleep(self.module.RACY_NS / 1e9 + 0.1)
        result, _ = self.run_library_step("forever")
        self.assertEqual(result.returncode, 0, result.stderr)
        directory = self.tree / "tests/nested"
        cached = json.loads((self.slot / ".stat-cache.json").read_text())
        self.assertIn(hashlib.sha256(b"original case").hexdigest(),
                      [value for _, value in cached.values()])
        self.assert_cached_change_rejected(
            lambda: (directory / "case.rs").write_text("Original case"))

    def assert_directory_change_rejected(self, change):
        self.build_directory_library()
        self.assert_cached_change_rejected(lambda: change(self.tree / "tests/nested"))

    def assert_cached_change_rejected(self, change):
        output = self.slot / "debug/deps/libprobe-retail.rmeta"
        change()
        # Advance the slot-wide source baseline with an unrelated profile.
        result, _ = self.run_library_step("forever")
        self.assertEqual(result.returncode, 0, result.stderr)
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(receipt["changed_paths"], [])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertFalse(output.exists())
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)

    def test_directory_input_changed_nested_file_rejects_reuse(self):
        self.assert_directory_change_rejected(
            lambda directory: (directory / "case.rs").write_text("changed case"))

    def test_directory_input_added_file_rejects_reuse(self):
        self.assert_directory_change_rejected(
            lambda directory: (directory / "added.rs").write_text("added case"))

    def test_directory_input_removed_file_rejects_reuse(self):
        self.assert_directory_change_rejected(
            lambda directory: (directory / "case.rs").unlink())

    def test_directory_nested_edit_accepts_identical_rebuilt_executable(self):
        first = self.build_directory_library(executable=True)
        output = Path(first["reported_artifacts"][0]["executable"])
        original = output.read_bytes()
        (self.tree / "tests/nested/case.rs").write_text("changed case")
        mutation = (f'binary.write_bytes({original!r}); '
                    'binary.with_suffix(".d").write_text('
                    'str(binary)+": src/main.rs tests\\n")')
        result, receipt = self.run_library_step("retail", mutation=mutation, executable=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        self.assertEqual(output.read_bytes(), original)
        self.assertNotIn("tests/nested/case.rs", receipt["unread_package_paths"])

    def test_directory_mtime_only_refresh_rejects_fresh_record(self):
        self.build_directory_library()
        output = str(self.slot / "debug/deps/libprobe-retail.rmeta")
        current = {"worktree": str(self.tree), "slot": str(self.slot),
                   "changed_paths": ["tests/nested/case.rs"],
                   "content_changed_paths": [],
                   "reported_artifacts": [{"filenames": [output], "fresh": True}],
                   "target_inputs": {output: ["tests"]}}
        self.assertEqual(self.module.find_stale_artifacts(current, {}, {}),
                         ["debug/deps/libprobe-retail.rmeta"])

    def test_profile_switch_cannot_certify_an_older_library(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        source = self.tree / "src/main.rs"
        source.write_text('struct PetBattlePet { display_id: u32 }')
        self.git("commit", "-qam", "new model")
        os.utime(source, (1, 1))
        result, _ = self.run_library_step("forever")
        self.assertEqual(result.returncode, 0, result.stderr)
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(receipt["changed_paths"], [])
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)

    def test_rebuilt_library_with_fewer_inputs_allows_immediate_fresh_reuse(self):
        old = self.tree / "src/old.rs"
        old.write_text("pub fn old() {}")
        self.git("add", ".")
        self.git("commit", "-qm", "add old module")
        result, _ = self.run_library_step(
            "retail", mutation='binary.with_suffix(".d").write_text('
            'str(binary)+": src/main.rs src/old.rs\\n")')
        self.assertEqual(result.returncode, 0, result.stderr)
        old.unlink()
        self.git("commit", "-qam", "remove old module")
        result, receipt = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        output = str(self.slot / "debug/deps/libprobe-retail.rmeta")
        self.assertIn("src/old.rs", receipt["target_inputs"][output])
        rebuilt = (self.slot / "debug/deps/libprobe-retail.rmeta").read_bytes()
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        self.assertEqual(Path(output).read_bytes(), rebuilt)

    def build_generated_library(self, generated, prefix=""):
        mutation = (prefix + f'generated=Path({str(generated)!r}); '
                    'binary.write_bytes(source.read_bytes()+generated.read_bytes()); '
                    'binary.with_suffix(".d").write_text('
                    'str(binary)+": src/main.rs "+str(generated)+"\\n")')
        result, receipt = self.run_library_step("retail", mutation=mutation)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")

    def test_fresh_library_rejects_changed_generated_compiler_input(self):
        generated = self.slot / "debug/build/test-harness-hash/out/integration_tests.rs"
        generated.parent.mkdir(parents=True)
        generated.write_text("pub const VALUE: u32 = 1;")
        self.build_generated_library(generated)
        output = self.slot / "debug/deps/libprobe-retail.rmeta"
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        generated.write_text("pub const VALUE: u32 = 2;")
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertFalse(output.exists())
        self.assertEqual(receipt["changed_paths"], [])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)

    def assert_resolved_generated_input_is_guarded(self, spelling, generated):
        self.build_generated_library(spelling)
        output = self.slot / "debug/deps/libprobe-retail.rmeta"
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        generated.write_text("pub const VALUE: u32 = 2;")
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertFalse(output.exists())
        self.assertEqual(receipt["changed_paths"], [])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)
        self.build_generated_library(spelling)
        # Changing only dep-info spelling must preserve the resolved certificate key.
        mutation = ('binary.with_suffix(".d").write_text('
                    f'str(binary)+": src/main.rs {generated}\\n")')
        result, receipt = self.run_library_step("retail", fresh=True, mutation=mutation)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        generated.unlink()
        for fresh in [True, False]:
            with self.subTest(fresh=fresh):
                mutation = ('binary.with_suffix(".d").write_text('
                            f'str(binary)+": src/main.rs {spelling}\\n")')
                result, receipt = self.run_library_step("retail", fresh=fresh, mutation=mutation)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(receipt["result"], "stale-artifacts")

    def test_symlink_parent_input_into_source_rejects_stale_reuse(self):
        nested = self.tree / "nested"
        nested.mkdir()
        actual = self.tree / "extra.rs"
        actual.write_text("actual v1")
        self.git("add", ".")
        self.git("commit", "-qm", "add actual input")
        bridge = self.slot / "bridge"
        bridge.symlink_to(nested, target_is_directory=True)
        spelling = bridge / ".." / "extra.rs"
        decoy = self.slot / "extra.rs"
        decoy.write_text("decoy unchanged")
        self.assertEqual(spelling.read_bytes(), actual.read_bytes())
        self.build_generated_library(spelling)
        output = self.slot / "debug/deps/libprobe-retail.rmeta"
        original = output.read_bytes()
        self.assertTrue(original.endswith(b"actual v1"))
        actual.write_text("actual v2")
        self.git("commit", "-qam", "change actual input")
        other, _ = self.run_library_step("forever")
        self.assertEqual(other.returncode, 0, other.stderr)
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertFalse(output.exists())
        self.assertEqual(receipt["changed_paths"], [])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        certificate = full_identity(self.slot)["artifact_certificates"][str(output.relative_to(self.slot))]
        self.assertIn("extra.rs", certificate["inputs"])
        self.assertNotIn(str(decoy), certificate["inputs"])
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)

    def test_removed_input_ancestor_rejects_fresh_reuse(self):
        actual = self.slot / "present.rs"
        actual.write_text("compiler input v1")
        ancestor = self.slot / "ancestor"
        ancestor.mkdir()
        spelling = ancestor / ".." / "present.rs"
        self.assertEqual(spelling.read_bytes(), actual.read_bytes())
        self.build_generated_library(spelling)
        output = self.slot / "debug/deps/libprobe-retail.rmeta"
        original = output.read_bytes()
        self.assertTrue(original.endswith(b"compiler input v1"))
        verified = (self.slot / ".verified-source-identity.json").read_bytes()
        ancestor.rmdir()
        self.assertFalse(spelling.exists())
        with self.assertRaises(FileNotFoundError):
            spelling.read_bytes()
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(output.read_bytes(), original)
        self.assertEqual(receipt["changed_paths"], [])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertTrue(receipt["dep_info_errors"])
        self.assertEqual((self.slot / ".verified-source-identity.json").read_bytes(), verified)

    def test_target_triple_generated_input_is_guarded(self):
        generated = self.slot / "x86_64-unknown-linux-gnu/debug/build/probe-hash/out/generated.rs"
        generated.parent.mkdir(parents=True)
        generated.write_text("pub const VALUE: u32 = 1;")
        self.assert_resolved_generated_input_is_guarded(generated, generated)

    def test_external_alias_to_slot_generated_input_is_guarded(self):
        generated = self.slot / "debug/build/probe-hash/out/generated.rs"
        generated.parent.mkdir(parents=True)
        generated.write_text("pub const VALUE: u32 = 1;")
        with tempfile.TemporaryDirectory() as directory:
            alias = Path(directory) / "generated.rs"
            alias.symlink_to(generated)
            self.assert_resolved_generated_input_is_guarded(alias, generated)

    def test_slot_generated_input_outside_build_out_layout_is_guarded(self):
        generated = self.slot / "custom/nested/generated.rs"
        generated.parent.mkdir(parents=True)
        generated.write_text("pub const VALUE: u32 = 1;")
        self.assert_resolved_generated_input_is_guarded(generated, generated)

    def test_slot_alias_to_external_input_remains_external(self):
        with tempfile.TemporaryDirectory() as directory:
            external = Path(directory) / "slot-3/debug/build/probe-hash/out/generated.rs"
            external.parent.mkdir(parents=True)
            external.write_text("external v1")
            alias = self.slot / "debug/build/probe-hash/out/generated.rs"
            alias.parent.mkdir(parents=True)
            alias.symlink_to(external)
            self.build_generated_library(alias)
            external.unlink()
            result, receipt = self.run_library_step("retail", fresh=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(receipt["result"], "success")

    def test_library_requires_generated_compiler_input_to_exist(self):
        generated = self.slot / "release/build/test-harness-hash/out/prefork_full_ui_cases.rs"
        generated.parent.mkdir(parents=True)
        generated.write_text("pub fn generated() {}")
        self.build_generated_library(generated)
        generated.unlink()
        for fresh in [True, False]:
            with self.subTest(fresh=fresh):
                mutation = ('binary.with_suffix(".d").write_text('
                            f'str(binary)+": src/main.rs {generated}\\n")')
                result, receipt = self.run_library_step("retail", fresh=fresh, mutation=mutation)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(receipt["result"], "stale-artifacts")

    def test_newly_generated_compiler_input_can_be_certified_and_reused(self):
        generated = self.slot / "debug/build/test-harness-hash/out/integration_tests.rs"
        generated.parent.mkdir(parents=True)
        self.build_generated_library(
            generated, prefix=f'Path({str(generated)!r}).write_text("pub fn generated() {{}}"); ')
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")

    def test_absolute_compiler_input_outside_slot_and_sources_remains_external(self):
        with tempfile.TemporaryDirectory() as directory:
            external = Path(directory) / "registry.rs"
            external.write_text("external v1")
            self.build_generated_library(external)
            external.unlink()
            result, receipt = self.run_library_step("retail", fresh=True)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(receipt["result"], "success")

    def test_fresh_library_without_content_certificate_fails_closed(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        verified = self.slot / ".verified-source-identity.json"
        previous = json.loads(verified.read_text())
        previous.pop("artifact_certificates", None)
        verified.write_text(json.dumps(previous))
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")

    def test_fresh_library_requires_its_certified_output_bytes(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        result, receipt = self.run_library_step(
            "retail", fresh=True, mutation='binary.write_bytes(b"foreign output")')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")

    def test_library_cannot_certify_source_changed_during_child(self):
        result, receipt = self.run_library_step(
            "retail", mutation='source.write_text("changed after compile")')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertFalse((self.slot / ".verified-source-identity.json").exists())

    def test_fresh_library_certificate_survives_unrelated_profile_build(self):
        for profile, fresh in [("retail", False), ("forever", False), ("retail", True)]:
            result, receipt = self.run_library_step(profile, fresh=fresh)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(receipt["result"], "success")
        self.assertEqual(len(full_identity(self.slot)["artifact_certificates"]), 2)

    def test_rebuilt_library_recovers_after_profile_reuse_rejection(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        (self.tree / "src/main.rs").write_text("new model")
        self.git("commit", "-qam", "new model")
        result, _ = self.run_library_step("forever")
        self.assertEqual(result.returncode, 0, result.stderr)
        result, _ = self.run_library_step("retail", fresh=True)
        self.assertNotEqual(result.returncode, 0)
        for fresh in [False, True]:
            result, receipt = self.run_library_step("retail", fresh=fresh)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(receipt["result"], "success")

    def test_library_certificate_compares_content_across_worktrees(self):
        result, first = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        other = self.slot / "other-tree"
        self.git("worktree", "add", "--detach", str(other), "HEAD")
        self.tree = other
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["changed_paths"], [])
        self.assertEqual(receipt["artifact_certificates_sha256"],
                         first["artifact_certificates_sha256"])

    def test_fresh_library_rejects_dep_info_input_set_replacement(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        other = self.tree / "src/other.rs"
        other.write_text((self.tree / "src/main.rs").read_text())
        self.git("add", ".")
        self.git("commit", "-qm", "other source")
        result, _ = self.run_library_step("forever")
        self.assertEqual(result.returncode, 0, result.stderr)
        (self.slot / "debug/deps/libprobe-retail.d").write_text(
            f"{self.slot}/debug/deps/libprobe-retail.rmeta: {other}\\n")
        result, receipt = self.run_library_step("retail", fresh=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["changed_paths"], [])
        self.assertEqual(receipt["result"], "stale-artifacts")

    def test_missing_uplifted_input_names_dep_file_in_rejection_and_receipt(self):
        binary = self.slot / "debug/wow-sim"
        dep = binary.with_suffix(".d")
        missing = self.tree / "src/web_ticket.rs"
        dep.parent.mkdir()
        original = f"{binary}: {missing}\n"
        dep.write_text(original)
        mutation = f'binary = binary.replace({str(binary)!r})'
        result, receipt = self.run_library_step("retail", mutation=mutation, executable=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        message = f"{missing} (dep-info: {dep})"
        self.assertIn(message, result.stderr.decode())
        self.assertIn(message, "\n".join(receipt["dep_info_errors"]))
        self.assertEqual(dep.read_text(), original)
        self.assertTrue(binary.exists())

    def test_library_rejects_missing_compiler_input_even_if_previously_absent(self):
        result, _ = self.run_library_step("retail")
        self.assertEqual(result.returncode, 0, result.stderr)
        missing = self.tree / "src/missing.rs"
        dep_info = self.slot / "debug/deps/libprobe-retail.d"
        dep_info.write_text(f"{dep_info.with_suffix('.rmeta')}: {missing}\\n")
        # Retain the missing input in current dep-info, just as in the before snapshot.
        mutation = f'binary.with_suffix(".d").write_text({dep_info.read_text()!r})'
        result, receipt = self.run_library_step("retail", mutation=mutation)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")

    def test_older_changed_file_is_touched_without_changing_bytes(self):
        previous = self.prepare()
        source = self.tree / "src/main.rs"
        source.write_text('fn main() { println!("B"); }')
        self.git("commit", "-qam", "B")
        os.utime(source, (1, 1))
        content = source.read_bytes()
        before = time.time_ns()
        current = self.prepare(previous)
        self.assertGreaterEqual(source.stat().st_mtime_ns, before)
        self.assertEqual(source.read_bytes(), content)
        self.assertEqual(current["changed_paths"], ["src/main.rs"])
        self.assertNotEqual(current["identity"], previous["identity"])

    def test_unchanged_content_gets_the_time_when_it_came_into_the_slot(self):
        previous = self.prepare()
        source = self.tree / "src/main.rs"
        came_in = source.stat().st_mtime_ns
        for checkout_time in (1, time.time() + 3600):
            os.utime(source, (checkout_time, checkout_time))
            self.assertEqual(self.prepare(previous)["changed_paths"], [])
            self.assertEqual(source.stat().st_mtime_ns, came_in)

    def test_worktree_switch_dates_only_other_content_and_new_files(self):
        (self.tree / "src/same.rs").write_text("same")
        (self.tree / "src/gone.rs").write_text("only in the first tree")
        self.git("add", ".")
        self.git("commit", "-qm", "three files")
        first = self.prepare()
        other = self.slot / "other-tree"
        self.git("worktree", "add", "-q", str(other), "HEAD")
        (other / "src/main.rs").write_text('fn main() { println!("B"); }')
        (other / "src/new.rs").write_text("only in the second tree")
        (other / "src/gone.rs").unlink()
        for name in ("main.rs", "new.rs", "same.rs", ""):
            os.utime(other / "src" / name, (1, 1))
        came_in = lambda tree, name: (tree / "src" / name).stat().st_mtime_ns  # noqa: E731
        before = time.time_ns()
        second = self.module.prepare_source(other, first)
        self.assertEqual(second["changed_paths"], ["src/gone.rs", "src/main.rs", "src/new.rs"])
        self.assertEqual(came_in(other, "same.rs"), came_in(self.tree, "same.rs"))
        for name in ("main.rs", "new.rs", ""):  # "" is the folder: a file is gone from it
            self.assertTrue(before <= came_in(other, name) <= time.time_ns(), name)
        before = time.time_ns()
        back = self.prepare(second)
        self.assertEqual(back["changed_paths"], ["src/gone.rs", "src/main.rs", "src/new.rs"])
        for name in ("main.rs", "gone.rs", ""):
            self.assertTrue(before <= came_in(self.tree, name) <= time.time_ns(), name)

    def test_all_sources_get_a_new_time_without_a_usable_record(self):
        good = self.prepare()
        for bad in ({}, {"source_times": {}}, dict(good, result="building"),
                    dict(good, result="stale-artifacts")):
            before = time.time_ns()
            current = self.module.prepare_source(self.tree, good, bad)
            self.assertEqual(current["changed_paths"] == [], False)
            self.assertGreaterEqual((self.tree / "src/main.rs").stat().st_mtime_ns, before)
        state = self.slot / "state.json"
        self.assertIsNone(self.module.read_slot_state(state))
        for content in (b"", b'{"source_times": {', b"\xff\xfe", b"[]"):
            state.write_bytes(content)
            self.assertIsNone(self.module.read_slot_state(state))

    def test_recorded_time_in_the_future_becomes_the_present_time(self):
        previous = self.prepare()
        for entry in previous["source_times"].values():
            entry[1] = time.time_ns() + 3_600_000_000_000
        self.prepare(previous)
        self.assertLessEqual((self.tree / "src/main.rs").stat().st_mtime_ns, time.time_ns())

    def test_launcher_gives_its_memory_back_while_cargo_runs(self):
        self.run_library_step("retail")
        state = full_identity(self.slot)
        kept = {f"debug/deps/old-{n}": {"sha256": str(n), "inputs": {f"{n}-{k}": f"{n}{k}" for k in range(20)}}
                for n in range(60_000)}
        state["artifact_certificates"].update(kept)
        for name in (".source-identity.json", ".verified-source-identity.json"):
            self.module.write_json(self.slot / name, state)
        seen = self.slot / "launcher-rss"
        result, _ = self.run_library_step("retail", mutation=(
            f"import os; Path({str(seen)!r}).write_text(Path(f'/proc/{{os.getppid()}}/statm').read_text())"))
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertLess(int(seen.read_text().split()[1]) * os.sysconf("SC_PAGE_SIZE"), 80 << 20)
        after = full_identity(self.slot)["artifact_certificates"]
        self.assertEqual({name: after.get(name) for name in kept}, kept)

    def test_file_changed_and_restored_during_the_build_gets_a_new_time(self):
        source = self.tree / "src/main.rs"
        (self.tree / "src/same.rs").write_text("same")
        self.run_library_step("retail", mutation=(
            f"p=Path({str(source)!r}); old=p.read_bytes(); p.write_text('other'); p.write_bytes(old)"))
        record = full_identity(self.slot)
        self.assertNotIn("src/main.rs", record["source_times"])
        self.assertIn("src/same.rs", record["source_times"])
        self.assertEqual(self.prepare(record)["changed_paths"], ["src/main.rs"])

    def test_two_worktrees_rebuild_stale_fresh_path_artifact(self):
        target = self.slot / "shared-target"
        repo = self.slot / "cargo-source"
        for directory in ["dep/src", "app/src"]:
            (repo / directory).mkdir(parents=True)
        (repo / "Cargo.toml").write_text(
            '[workspace]\nmembers=["dep","app"]\nresolver="2"\n')
        (repo / "dep/Cargo.toml").write_text(
            '[package]\nname="sim_dep"\nversion="0.1.0"\nedition="2021"\n')
        (repo / "dep/src/lib.rs").write_text("pub struct Scripts;\n")
        (repo / "app/Cargo.toml").write_text(
            '[package]\nname="app"\nversion="0.1.0"\nedition="2021"\n'
            '[dependencies]\nsim_dep={path="../dep"}\n')
        (repo / "app/src/lib.rs").write_text(
            "pub fn use_it(_: &sim_dep::Scripts) {}\n")
        self.git("-C", str(repo), "init", "-q")
        self.git("-C", str(repo), "config", "user.email", "test@example.com")
        self.git("-C", str(repo), "config", "user.name", "Test")
        self.git("-C", str(repo), "add", ".")
        self.git("-C", str(repo), "commit", "-qm", "before field")
        environment = dict(os.environ, CARGO_TARGET_DIR=str(target))

        def build(tree):
            result = subprocess.run(
                ["cargo", "build", "--offline", "--message-format=json"],
                cwd=tree, env=environment, capture_output=True, text=True)
            records = [json.loads(line) for line in result.stdout.splitlines()
                       if line.startswith("{")]
            dep = [record for record in records
                   if record.get("target", {}).get("name") == "sim_dep"]
            return result, dep

        result, dep = build(repo)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(dep[0]["fresh"], False)
        (repo / "dep/src/lib.rs").write_text(
            "pub struct Scripts { pub on_tooltip_cleared: u8 }\n")
        (repo / "app/src/lib.rs").write_text(
            "pub fn use_it(s: &sim_dep::Scripts) -> u8 { s.on_tooltip_cleared }\n")
        self.git("-C", str(repo), "commit", "-qam", "add field")
        other = self.slot / "cargo-other"
        self.git("-C", str(repo), "worktree", "add", "-q", str(other), "HEAD")
        for name in ["dep/src/lib.rs", "app/src/lib.rs"]:
            os.utime(other / name, (1, 1))
        os.utime(other / "app/src/lib.rs", None)
        identity, _ = self.module.source_identity(other)
        previous = {"worktree": str(repo), "identity": identity, "result": "success"}
        self.module.prepare_source(other, previous)
        result, dep = build(other)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(dep[0]["fresh"], False)

    def test_dirty_untracked_and_reverted_paths_are_invalidated(self):
        previous = self.prepare()
        (self.tree / "src/main.rs").write_text("dirty A")
        (self.tree / "src/new.rs").write_text("untracked A")
        dirty = self.prepare(previous)
        self.git("checkout", "--", "src/main.rs")
        (self.tree / "src/new.rs").write_text("untracked B")
        for name in ["src/main.rs", "src/new.rs"]:
            os.utime(self.tree / name, (1, 1))
        current = self.prepare(dirty)
        self.assertNotEqual(current["identity"], dirty["identity"])
        self.assertEqual(current["changed_paths"], ["src/main.rs", "src/new.rs"])
        self.assertTrue(all((self.tree / p).stat().st_mtime_ns > 1_000_000_000
                            for p in current["changed_paths"]))

    def test_unknown_identity_refreshes_all_tracked_crate_inputs(self):
        source = self.tree / "src/main.rs"
        os.utime(source, (1, 1))
        current = self.prepare({"artifacts": {"debug/probe": "old"}})
        self.assertIn("src/main.rs", current["changed_paths"])
        self.assertGreater(source.stat().st_mtime_ns, 1_000_000_000)

    def test_unknown_refresh_includes_workspace_and_path_dependency_inputs(self):
        inputs = ["iced-wgpu-patched/src/lib.rs", "iced-dynamic/src/lib.rs",
                  "xtask/src/main.rs", "examples/probe.rs", "assets/icon.bin"]
        for name in inputs:
            path = self.tree / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("input")
        self.git("add", ".")
        self.git("commit", "-qm", "additional inputs")
        for name in inputs:
            os.utime(self.tree / name, (1, 1))
        current = self.prepare()
        for name in inputs:
            self.assertIn(name, current["changed_paths"])
            self.assertGreater((self.tree / name).stat().st_mtime_ns, 1_000_000_000)
            self.assertEqual((self.tree / name).read_text(), "input")

    def test_metadata_failure_refreshes_every_tracked_file(self):
        (self.tree / "Cargo.toml").write_text("invalid manifest")
        (self.tree / "outside-input.bin").write_bytes(b"input")
        self.git("add", ".")
        self.git("commit", "-qm", "unavailable metadata")
        os.utime(self.tree / "outside-input.bin", (1, 1))
        current = self.prepare()
        self.assertIn("outside-input.bin", current["changed_paths"])
        self.assertGreater((self.tree / "outside-input.bin").stat().st_mtime_ns,
                           1_000_000_000)

    def test_interrupted_build_invalidates_inputs_even_at_same_identity(self):
        previous = self.prepare()
        previous["result"] = "building"
        source = self.tree / "src/main.rs"
        os.utime(source, (1, 1))
        current = self.prepare(previous)
        self.assertIn("src/main.rs", current["changed_paths"])
        self.assertGreater(source.stat().st_mtime_ns, 1_000_000_000)

    def add_reported_executable(self, current, fresh=False):
        current.update(worktree=str(self.tree), slot=str(self.slot),
                       package_roots={"probe": [str(self.tree)]},
                       target_inputs={str(self.slot / "debug/probe"): ["src/main.rs"]},
                       reported_artifacts=[{"package_id": "probe", "fresh": fresh,
                                            "executable": str(self.slot / "debug/probe")}])

    def test_identical_artifacts_after_rust_change_fail_with_receipt(self):
        previous = self.prepare()
        previous["artifacts"] = {"debug/probe": "abc"}
        (self.tree / "src/main.rs").write_text("changed")
        current = self.prepare(previous)
        receipt = self.slot / "receipt.json"
        self.add_reported_executable(current)
        with self.assertRaisesRegex(ValueError, "stale artifacts"):
            self.module.finish_build(self.slot, receipt, current, previous,
                                     {"debug/probe": "abc"}, 0)
        self.assertEqual(json.loads(receipt.read_text())["result"], "stale-artifacts")

    def test_worker_releases_attempt_certificates_before_cargo(self):
        import weakref

        class Attempt(dict):
            pass

        (self.slot / ".owner").write_text("test-owner")
        state = self.slot / ".source-identity.json"
        state.write_text(json.dumps({"result": "failed", "artifact_certificates": {"old": {}}}))
        request = self.slot / "request.json"
        request.write_text(json.dumps({
            "slot": str(self.slot), "worktree": str(self.tree), "owner": "test-owner",
            "unit": "retry", "receipt": str(self.slot / "retry.json"), "cargo": ["cargo"]}))
        loads = json.loads
        attempts = []

        def track_attempt(data, **kwargs):
            value = loads(data, **kwargs)
            if isinstance(value, dict) and value.get("result") == "failed":
                value = Attempt(value)
                attempts.append(weakref.ref(value))
            return value

        def run_cargo(*args):
            self.assertEqual(len(attempts), 1)
            self.assertIsNone(attempts[0]())
            return 7, []

        with patch.object(json, "loads", track_attempt), patch.object(
                self.module, "run_build_command", run_cargo):
            self.assertEqual(self.module.execute_build(request), 7)
        self.assertIn("src/main.rs", full_identity(self.slot)["changed_paths"])

    def test_worker_prunes_after_growth_without_refusing_protected_overage(self):
        (self.slot / ".owner").write_text("test-owner")
        stale = self.slot / "debug/deps/libold-abc123.rlib"
        stale.parent.mkdir(parents=True)
        fresh = stale.with_name("libnew-def456.rlib")
        request = self.slot / "request.json"
        receipt = self.slot / "receipts/probe.json"
        receipt.parent.mkdir()
        request.write_text(json.dumps({
            "slot": str(self.slot), "worktree": str(self.tree), "owner": "test-owner",
            "unit": "probe", "receipt": str(receipt), "cargo": ["cargo", "test"]}))

        def compile_fixture(*args):
            stale.write_bytes(b"x" * 1024**2)
            os.utime(stale, (1, 1))
            fresh.write_bytes(b"y" * 1024**2)
            return 7, []

        output = io.StringIO()
        with patch.object(self.module, "run_build_command", compile_fixture), \
                contextlib.redirect_stderr(output):
            self.assertEqual(self.module.execute_build(request, cap_gib=0.0001), 7)
        self.assertFalse(stale.exists())
        self.assertTrue(fresh.exists())
        self.assertEqual(json.loads(receipt.read_text())["owner"], "test-owner")
        self.assertGreater(json.loads(output.getvalue().splitlines()[-1])["over_cap_bytes"], 0)

    def test_worker_rebuilds_older_tree_in_same_persistent_target(self):
        import sys
        binary = self.slot / "debug/probe"
        binary.parent.mkdir()
        (self.slot / ".owner").write_text("test-owner")
        compiler = (
            'import json,sys; from pathlib import Path; '
            'source,binary=map(Path,sys.argv[1:3]); '
            'old=binary.exists() and source.stat().st_mtime_ns <= binary.stat().st_mtime_ns; '
            'None if old else binary.write_bytes(source.read_bytes()); '
            'binary.chmod(0o755); '
            'binary.with_suffix(".d").write_text(str(binary) + ": " + str(source) + "\\n"); '
            f'print(json.dumps({{"reason":"compiler-artifact","package_id":{f"path+file://{self.tree}#probe@0.1.0"!r},"executable":str(binary),"fresh":False}}))'
        )
        request = self.slot / "request.json"
        request.write_text(json.dumps({
            "slot": str(self.slot), "worktree": str(self.tree), "owner": "test-owner",
            "unit": "pair", "receipt": str(self.slot / "pair.json"),
            "cargo": [sys.executable, "-c", compiler, str(self.tree / "src/main.rs"),
                      str(binary), "--message-format=json"]}))
        self.assertEqual(self.module.execute_build(request), 0)
        first = json.loads((self.slot / "pair.json").read_text())
        source = self.tree / "src/main.rs"
        source.write_text('fn main() { println!("B"); }')
        self.git("commit", "-qam", "older B")
        os.utime(source, (1, 1))
        (self.slot / ".owner").write_text("test-owner")
        self.assertEqual(self.module.execute_build(request), 0)
        second = json.loads((self.slot / "pair.json").read_text())
        self.assertNotEqual(first["artifacts"], second["artifacts"])
        self.assertEqual(binary.read_bytes(), source.read_bytes())

    def test_worker_records_real_artifact_bytes_and_propagates_failure(self):
        import hashlib
        import sys
        binary = self.slot / "debug/probe"
        binary.parent.mkdir()
        binary.write_bytes(b"A binary")
        binary.with_suffix(".d").write_text(f"{binary}: {self.tree / 'src/main.rs'}\n")
        (self.slot / ".owner").write_text("test-owner")
        emitter = ('import json,sys,os; from pathlib import Path; '
                   'Path(sys.argv[1]).chmod(0o755); os.utime(sys.argv[1], None); '
                   'print(json.dumps({"reason":"compiler-artifact",'
                   f'"package_id":{f"path+file://{self.tree}#probe@0.1.0"!r},'
                   '"executable":sys.argv[1],"fresh":False})); sys.exit(int(sys.argv[2]))')
        request = self.slot / "request.json"
        for code in [0, 7]:
            request.write_text(json.dumps({
                "slot": str(self.slot), "worktree": str(self.tree),
                "owner": "test-owner", "unit": "test-unit",
                "cargo": [sys.executable, "-c", emitter, str(binary), str(code)],
                "receipt": str(self.slot / "receipt.json")}))
            (self.slot / ".owner").write_text("test-owner")
            self.assertEqual(self.module.execute_build(request), code)
            receipt = json.loads((self.slot / "receipt.json").read_text())
            self.assertEqual(receipt["artifacts"], {
                "debug/probe": hashlib.sha256(b"A binary").hexdigest()})
            self.assertEqual(receipt["returncode"], code)

    def test_capturing_wrappers_record_hashes_and_reject_identical_binary(self):
        import hashlib
        import sys
        binary = self.slot / "debug/probe"
        binary.parent.mkdir()
        (self.slot / ".owner").write_text("test-owner")
        # This process redirects its own streams, like cargo-exec.py; no Cargo
        # messages are visible to the worker. Its argv must remain untouched.
        wrapper = self.slot / "wrapper.py"
        wrapper.write_text(
            'import os,sys; from pathlib import Path\n'
            'assert len(sys.argv) == 2, sys.argv\n'
            'os.dup2(os.open(sys.argv[1], os.O_WRONLY|os.O_CREAT, 0o600), 1)\n'
            f'p=Path({str(binary)!r}); p.write_bytes(b"binary"); p.chmod(0o755)\n'
            'print("captured cargo output")\n')
        request = self.slot / "request.json"
        receipt = self.slot / "receipt.json"
        request.write_text(json.dumps({
            "slot": str(self.slot), "worktree": str(self.tree), "owner": "test-owner",
            "unit": "wrapped", "receipt": str(receipt),
            "cargo": [sys.executable, str(wrapper), str(self.slot / "compile.stdout")]}))
        with self.assertRaisesRegex(ValueError, "no Cargo compiler-artifact"):
            self.module.execute_build(request)
        self.assertEqual(json.loads(receipt.read_text())["artifacts"], {
            "debug/probe": hashlib.sha256(b"binary").hexdigest()})
        self.assertEqual((self.slot / "compile.stdout").read_text(),
                         "captured cargo output\n")
        (self.tree / "src/main.rs").write_text("changed Rust")
        (self.slot / ".owner").write_text("test-owner")
        with self.assertRaisesRegex(ValueError, "stale artifacts"):
            self.module.execute_build(request)

    def run_mixed_output_pair(self, changed_input, changed_outputs, fresh=False,
                              reported_names=None, dep_inputs=None, second_dep_inputs=None,
                              before_second=None):
        import sys
        emitter = (
            'import json,sys; from pathlib import Path\n'
            'slot=Path(sys.argv[1])\n'
            'for name,content in json.loads(sys.argv[2]).items():\n'
            '    path=slot/name\n'
            '    path.parent.mkdir(parents=True, exist_ok=True)\n'
            '    path.write_text(content)\n'
            '    if path.suffix != ".rmeta": path.chmod(0o755)\n'
            'for name,inputs in json.loads(sys.argv[6]).items():\n'
            '    path=(slot/name).with_suffix(".d")\n'
            '    if inputs is None:\n'
            '        path.unlink(missing_ok=True)\n'
            '    else:\n'
            '        path.parent.mkdir(parents=True,exist_ok=True)\n'
            '        path.write_text(str(slot/name) + ": " + " ".join(inputs) + "\\n")\n'
            'for name in json.loads(sys.argv[5]):\n'
            '    print(json.dumps({"reason":"compiler-artifact", "package_id":sys.argv[3],\n'
            '        "executable":str(slot/name) if not name.endswith(".rmeta") else None,\n'
            '        "filenames":[str(slot/name)],\n'
            '        "fresh":name in json.loads(sys.argv[4])}))\n'
        )
        request = self.slot / "request.json"
        receipt = self.slot / "receipt.json"
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
            cwd=self.tree))
        package_id = metadata["packages"][0]["id"]
        outputs = {"debug/probe": "A binary", "debug/other": "A other",
                   "debug/deps/probe.rmeta": "A metadata"}
        dep_inputs = {**{name: [str(self.tree / "src/main.rs")] for name in outputs},
                      **(dep_inputs or {})}
        for phase in ["A", "B"]:
            (self.slot / ".owner").write_text("test-owner")
            if phase == "B":
                if changed_input:
                    comment = "//" if changed_input.endswith(".rs") else "#"
                    with (self.tree / changed_input).open("a") as stream:
                        stream.write(f"\n{comment} changed build input\n")
                outputs = changed_outputs
                if before_second:
                    before_second()
            request.write_text(json.dumps({
                "slot": str(self.slot), "worktree": str(self.tree),
                "owner": "test-owner", "unit": "mixed-output", "receipt": str(receipt),
                "cargo": [sys.executable, "-c", emitter, str(self.slot),
                          json.dumps(outputs), package_id,
                          json.dumps((list(dep_inputs) if fresh is True else fresh or [])
                                     if phase == "B" else []),
                          json.dumps(reported_names if phase == "B" and reported_names
                                     is not None else list(outputs)),
                          json.dumps(second_dep_inputs if phase == "B" and
                                     second_dep_inputs is not None else dep_inputs)]}))
            result = subprocess.run(
                [sys.executable, str(self.module.__file__), "--execute", str(request)],
                capture_output=True)
            if phase == "A":
                self.assertEqual(result.returncode, 0, result.stderr)
                first = json.loads(receipt.read_text())
        return result, first, json.loads(receipt.read_text())

    def run_filter_change_after_commit(self, fresh):
        """Build, commit a source edit, then build with another test filter."""
        emitter = (
            'import json,sys; from pathlib import Path\n'
            'slot,source=map(Path,sys.argv[1:3])\n'
            'plan=json.loads((slot/"plan.json").read_text())\n'
            'binary=slot/"debug/probe"\n'
            'session=slot/"debug/incremental/probe-aaaaaaaaaaaaaaaa/s-new"\n'
            'session.mkdir(parents=True,exist_ok=True)\n'
            '(session/"work-products.bin").write_text(plan["bytes"])\n'
            'if not plan["fresh"]:\n'
            '    binary.write_text(plan["bytes"])\n'
            '    binary.with_suffix(".d").write_text(f"{binary}: {source}\\n")\n'
            'print(json.dumps({"reason":"compiler-artifact","package_id":sys.argv[3],\n'
            '    "target":{"name":"probe","kind":["bin"]},"executable":str(binary),\n'
            '    "filenames":[str(binary)],"fresh":plan["fresh"]}))\n'
        )
        source = self.tree / "src/main.rs"
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
            cwd=self.tree))
        request, receipt = self.slot / "request.json", self.slot / "receipt.json"
        (self.slot / ".owner").write_text("test-owner")

        def build(test_filter, content, is_fresh):
            (self.slot / "plan.json").write_text(
                json.dumps({"bytes": content, "fresh": is_fresh}))
            request.write_text(json.dumps({
                "slot": str(self.slot), "worktree": str(self.tree),
                "owner": "test-owner", "unit": "filter-change", "receipt": str(receipt),
                "release_lease": False, "incremental": True,
                "cargo": [sys.executable, "-c", emitter, str(self.slot), str(source),
                          metadata["packages"][0]["id"], "--", test_filter]}))
            result = subprocess.run(
                [sys.executable, str(self.module.__file__), "--execute", str(request)],
                capture_output=True)
            return result, json.loads(receipt.read_text())

        first, _ = build("loader::", "A binary", False)
        self.assertEqual(first.returncode, 0, first.stderr)
        source.write_text(source.read_text() + "\n// next commit\n")
        self.git("commit", "-qam", "next commit")
        return build("xml::", "B binary", fresh)

    def test_filter_change_after_commit_keeps_cache_and_certifies_rebuild(self):
        result, receipt = self.run_filter_change_after_commit(fresh=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(receipt["result"], "success")
        self.assertGreater(
            receipt["incremental_cleanup"]["before"]["remaining_bytes"], 0)

    def test_filter_change_after_commit_still_rejects_stale_artifact(self):
        result, receipt = self.run_filter_change_after_commit(fresh=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertFalse((self.slot / "debug/incremental").exists())

    def test_same_package_test_edit_does_not_judge_fresh_bin(self):
        (self.tree / "tests").mkdir()
        (self.tree / "tests/x.rs").write_text("#[test] fn x() {}")
        self.git("add", ".")
        self.git("commit", "-qm", "test target")
        result, first, second = self.run_mixed_output_pair(
            "tests/x.rs", {"debug/other": "B test"}, fresh=["debug/probe"],
            reported_names=["debug/probe", "debug/other"],
            dep_inputs={"debug/probe": [str(self.tree / "src/main.rs")],
                        "debug/other": [str(self.tree / "tests/x.rs")]})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(first["artifacts"]["debug/probe"],
                         second["artifacts"]["debug/probe"])

    def test_reported_affected_target_requires_a_current_hash(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/deps/probe.rmeta": "B metadata"},
            reported_names=["debug/probe"],
            before_second=lambda: (self.slot / "debug/probe").unlink())
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_missing_dep_info_fails_closed(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"},
            reported_names=["debug/probe"],
            second_dep_inputs={"debug/probe": None})
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"dep-info", result.stderr)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_missing_previous_dep_info_accepts_rebuilt_child_with_new_dep_info(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"},
            reported_names=["debug/probe"],
            before_second=lambda: (self.slot / "debug/probe.d").unlink())
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(second["result"], "success")
        self.assertNotEqual(first["artifacts"]["debug/probe"],
                            second["artifacts"]["debug/probe"])

    def test_missing_previous_dep_info_still_rejects_fresh_child(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"}, fresh=True,
            reported_names=["debug/probe"],
            before_second=lambda: (self.slot / "debug/probe.d").unlink())
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def run_failed_build_retry(self, remove_dep_info=False, commit_source=False):
        import sys
        binary = self.slot / "debug/probe"
        source = self.tree / "src/main.rs"
        request = self.slot / "request.json"
        receipt = self.slot / "receipt.json"
        emitter = (
            'import json,sys; from pathlib import Path\n'
            'binary,source=map(Path,sys.argv[1:3])\n'
            'phase=sys.argv[3]\n'
            'if phase == "A":\n'
            '    binary.parent.mkdir(parents=True)\n'
            '    binary.write_bytes(b"A binary")\n'
            '    binary.chmod(0o755)\n'
            '    binary.with_suffix(".d").write_text(f"{binary}: {source}\\n")\n'
            'if phase == "failed": sys.exit(7)\n'
            f'print(json.dumps({{"reason":"compiler-artifact", "package_id":{f"path+file://{self.tree}#probe@0.1.0"!r},\n'
            '    "executable":str(binary), "fresh":phase in ("missing", "retry")}))\n'
        )
        results, receipts = [], []
        for phase in ("A", "failed", "missing" if remove_dep_info else "retry"):
            (self.slot / ".owner").write_text("test-owner")
            if phase == "failed":
                source.write_text('fn main() { println!("B"); }')
                if commit_source:
                    self.git("commit", "-qam", "B")
            if phase == "missing":
                binary.with_suffix(".d").unlink()
            request.write_text(json.dumps({
                "slot": str(self.slot), "worktree": str(self.tree),
                "owner": "test-owner", "unit": phase, "receipt": str(receipt),
                "cargo": [sys.executable, "-B", "-c", emitter,
                          str(binary), str(source), phase]}))
            results.append(subprocess.run(
                [sys.executable, "-B", str(self.module.__file__), "--execute", str(request)],
                capture_output=True))
            receipts.append(json.loads(receipt.read_text()))
            verified = json.loads((self.slot / ".verified-source-identity.json").read_text())
            self.assertEqual(self.module.summarize_receipt(verified), receipts[0])
        self.assertEqual(results[0].returncode, 0, results[0].stderr)
        self.assertEqual(results[1].returncode, 7, results[1].stderr)
        self.assertEqual(receipts[0]["artifacts"], receipts[2]["artifacts"])
        self.assertNotEqual(receipts[0]["identity"], receipts[2]["identity"])
        return results[2], receipts

    def test_failed_build_retry_rejects_unchanged_binary(self):
        result, receipts = self.run_failed_build_retry(commit_source=True)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn(b"stale artifacts", result.stderr)
        self.assertIn("src/main.rs", receipts[2]["content_changed_paths"])
        verified = json.loads((self.slot / ".verified-source-identity.json").read_text())
        self.assertEqual(self.module.summarize_receipt(verified), receipts[0])
        attempted = json.loads((self.slot / ".source-identity.json").read_text())
        self.assertEqual(self.module.summarize_receipt(attempted), receipts[2])

    def test_failed_build_retry_rejects_missing_current_dep_info(self):
        result, receipts = self.run_failed_build_retry(remove_dep_info=True)
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assertIn(b"missing dep-info", result.stderr)
        self.assertIn("src/main.rs", receipts[2]["content_changed_paths"])

    def test_rejected_build_retry_does_not_advance_verified_content(self):
        result, first, stale = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "A binary"}, fresh=True,
            reported_names=["debug/probe"])
        self.assertNotEqual(result.returncode, 0)
        import sys
        (self.slot / ".owner").write_text("test-owner")
        result = subprocess.run(
            [sys.executable, "-B", str(self.module.__file__), "--execute",
             str(self.slot / "request.json")], capture_output=True)
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"stale artifacts", result.stderr)
        verified = json.loads((self.slot / ".verified-source-identity.json").read_text())
        self.assertEqual(self.module.summarize_receipt(verified), first)
        self.assertNotEqual(verified["identity"], stale["identity"])

    def test_stale_receipt_recovers_with_identical_rebuilt_bytes(self):
        def mark_interrupted_attempt():
            state = self.slot / ".source-identity.json"
            previous = json.loads(state.read_text())
            previous["result"] = "building"
            state.write_text(json.dumps(previous))

        result, first, stale = self.run_mixed_output_pair(
            None, {"debug/probe": "A binary"}, fresh=True,
            reported_names=["debug/probe"], before_second=mark_interrupted_attempt)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(stale["result"], "stale-artifacts")
        self.assertEqual(stale["identity"], first["identity"])
        self.assertEqual(stale["content_changed_paths"], [])
        self.assertIn("src/main.rs", stale["changed_paths"])
        import sys
        request = self.slot / "request.json"
        command = json.loads(request.read_text())
        command["cargo"][6] = "[]"  # Rebuild rather than report fresh=true.
        request.write_text(json.dumps(command))
        for attempt in range(2):
            with self.subTest(attempt=attempt):
                (self.slot / ".owner").write_text("test-owner")
                result = subprocess.run(
                    [sys.executable, "-B", str(self.module.__file__), "--execute",
                     str(self.slot / "request.json")], capture_output=True)
                saved = json.loads((self.slot / "receipt.json").read_text())
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(saved["result"], "success")
                self.assertEqual(saved["identity"], stale["identity"])
                self.assertEqual(saved["artifacts"]["debug/probe"],
                                 stale["artifacts"]["debug/probe"])

    def test_stale_receipt_with_new_content_still_requires_changed_bytes(self):
        previous = self.prepare()
        previous.update(result="stale-artifacts", artifacts={"debug/probe": "same"})
        (self.tree / "src/main.rs").write_text("new content after stale result")
        current = self.prepare(previous)
        self.add_reported_executable(current)
        with self.assertRaisesRegex(ValueError, "stale artifacts"):
            self.module.finish_build(self.slot, self.slot / "receipt.json", current,
                                     previous, {"debug/probe": "same"}, 0)

    def test_unreadable_previous_dep_info_fails_even_when_child_replaces_it(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"},
            reported_names=["debug/probe"],
            before_second=lambda: (self.slot / "debug/probe.d").write_bytes(bytes([255])))
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"unreadable dep-info", result.stderr)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_previous_dep_info_cannot_be_erased_by_child(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"}, fresh=True,
            reported_names=["debug/probe"],
            second_dep_inputs={"debug/probe": [str(self.tree / "unrelated.rs")]})
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_new_dep_info_is_unioned_with_previous_inputs(self):
        (self.tree / "unrelated.rs").write_text("pub fn unrelated() {}")
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"}, fresh=True,
            reported_names=["debug/probe"],
            dep_inputs={"debug/probe": [str(self.tree / "unrelated.rs")]},
            second_dep_inputs={"debug/probe": [str(self.tree / "src/main.rs")]})
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_deps_dep_info_handles_relative_escaped_paths_and_continuations(self):
        source = self.tree / "src/space #$.rs"
        source.write_text("pub fn input() {}")
        binary = self.slot / "debug/deps/probe-012345"
        binary.parent.mkdir(parents=True)
        binary.write_bytes(b"binary")
        dep_info = binary.with_suffix(".d")
        dep_info.write_text(
            f"{binary}: src/main.rs \\\n src/space\\ #$$.rs\n\n"
            "src/main.rs:\n\n# env-dep:EXAMPLE=value\n")
        current = {"worktree": str(self.tree), "slot": str(self.slot),
                   "package_roots": {"probe": [str(self.tree)]},
                   "changed_paths": ["src/space #$.rs"],
                   "content_changed_paths": ["src/space #$.rs"],
                   "reported_artifacts": [{"package_id": "probe", "fresh": True,
                                           "executable": str(binary)}]}
        snapshot = self.module.read_dep_info_snapshot(self.slot, self.tree)
        current["target_inputs"], errors = self.module.read_target_inputs(
            current, snapshot, snapshot)
        self.assertEqual(errors, [])
        self.assertIn("src/space #$.rs", current["target_inputs"][str(binary)])
        self.assertEqual(self.module.find_stale_artifacts(current, {}, {}),
                         ["debug/deps/probe-012345"])

    def test_fresh_report_rejects_even_changed_executable_bytes(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary", "debug/other": "B other"},
            fresh=True)
        self.assertNotEqual(first["artifacts"]["debug/probe"],
                            second["artifacts"]["debug/probe"])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_unreported_same_package_executable_is_not_judged(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/other": "B other"})
        self.assertEqual(first["artifacts"]["debug/probe"],
                         second["artifacts"]["debug/probe"])
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_library_record_does_not_require_unreported_executables(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/deps/probe.rmeta": "B metadata"})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(second["result"], "success")

    def test_no_reported_artifact_fails_for_changed_package_inputs(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary", "debug/other": "B other"},
            reported_names=[])
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(b"no Cargo compiler-artifact records", result.stderr)

    def test_changed_metadata_allows_identical_rebuilt_executable(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/deps/probe.rmeta": "B metadata"},
            reported_names=["debug/probe", "debug/deps/probe.rmeta"])
        self.assertEqual(second["changed_paths"], ["src/main.rs"])
        self.assertEqual(first["artifacts"]["debug/probe"],
                         second["artifacts"]["debug/probe"])
        self.assertNotEqual(first["artifacts"]["debug/deps/probe.rmeta"],
                            second["artifacts"]["debug/deps/probe.rmeta"])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(second["result"], "success")

    def test_changed_executable_certifies_sibling_with_same_inputs(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary"},
            reported_names=["debug/probe", "debug/other"])
        self.assertNotEqual(first["artifacts"]["debug/probe"],
                            second["artifacts"]["debug/probe"])
        self.assertEqual(first["artifacts"]["debug/other"],
                         second["artifacts"]["debug/other"])
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(second["result"], "success")

    def test_manifest_change_accepts_rebuilt_identical_executable(self):
        result, first, second = self.run_mixed_output_pair(
            "Cargo.toml", {"debug/deps/probe.rmeta": "B metadata"},
            reported_names=["debug/probe", "debug/deps/probe.rmeta"])
        self.assertEqual(second["changed_paths"], ["Cargo.toml"])
        self.assertEqual(first["artifacts"]["debug/probe"], second["artifacts"]["debug/probe"])
        self.assertEqual(result.returncode, 0)
        self.assertEqual(second["result"], "success")

    def test_manifest_change_rejects_reused_executable(self):
        result, first, second = self.run_mixed_output_pair(
            "Cargo.toml", {"debug/deps/probe.rmeta": "B metadata"},
            fresh=["debug/probe"],
            reported_names=["debug/probe", "debug/deps/probe.rmeta"])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_build_script_is_an_input_even_when_absent_from_dep_info(self):
        (self.tree / "build.rs").write_text("fn main() {}")
        self.git("add", ".")
        self.git("commit", "-qm", "build script")
        result, first, second = self.run_mixed_output_pair(
            "build.rs", {"debug/deps/probe.rmeta": "B metadata"},
            fresh=["debug/probe"], reported_names=["debug/probe"])
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(second["result"], "stale-artifacts")

    def test_lockfile_change_accepts_rebuilt_identical_executable(self):
        (self.tree / "Cargo.lock").write_text(
            'version = 4\n[[package]]\nname = "probe"\nversion = "0.1.0"\n')
        self.git("add", ".")
        self.git("commit", "-qm", "lockfile")
        result, first, second = self.run_mixed_output_pair(
            "Cargo.lock", {"debug/deps/probe.rmeta": "B metadata"},
            reported_names=["debug/probe"])
        self.assertEqual(second["changed_paths"], ["Cargo.lock"])
        self.assertEqual(result.returncode, 0)
        self.assertEqual(second["result"], "success")

    def test_changed_executables_allow_unchanged_library_metadata(self):
        result, first, second = self.run_mixed_output_pair(
            "src/main.rs", {"debug/probe": "B binary", "debug/other": "B other"})
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(first["artifacts"]["debug/deps/probe.rmeta"],
                         second["artifacts"]["debug/deps/probe.rmeta"])
        self.assertEqual(second["result"], "success")

    def run_test_only_pair(self, report_application):
        import hashlib
        import sys
        (self.tree / "app").mkdir()
        self.git("mv", "src", "app/src")
        self.git("mv", "Cargo.toml", "app/Cargo.toml")
        (self.tree / "Cargo.toml").write_text(
            '[workspace]\nmembers=["app", "tests"]\nresolver="2"\n')
        (self.tree / "tests").mkdir()
        source = self.tree / "tests/foo.rs"
        source.write_text("#[test] fn foo() {}")
        (self.tree / "tests/Cargo.toml").write_text(
            '[package]\nname="tests"\nversion="0.1.0"\n'
            '[[test]]\nname="foo"\npath="foo.rs"\n')
        with (self.tree / "Cargo.lock").open("a") as lock:
            lock.write('[[package]]\nname = "tests"\nversion = "0.1.0"\n')
        self.git("add", ".")
        self.git("commit", "-qm", "test A")
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
            cwd=self.tree))
        packages = {p["name"]: p["id"] for p in metadata["packages"]}
        emitter = (
            'import json,sys; from pathlib import Path\n'
            'slot,phase,report,app_id,test_id=sys.argv[1:]\n'
            'binary=Path(slot)/"debug/wow-sim"\n'
            'test_binary=Path(slot)/"debug/deps/foo-test"\n'
            'if phase == "A":\n'
            '    binary.parent.mkdir(parents=True,exist_ok=True)\n'
            '    binary.write_bytes(b"unchanged application executable")\n'
            '    binary.chmod(0o755)\n'
            'test_binary.parent.mkdir(parents=True,exist_ok=True)\n'
            'test_binary.write_bytes(("test executable " + phase).encode())\n'
            'test_binary.chmod(0o755)\n'
            f'binary.with_suffix(".d").write_text(str(binary) + ": " + '
            f'{str(self.tree / "app/src/main.rs")!r} + "\\n")\n'
            f'test_binary.with_suffix(".d").write_text(str(test_binary) + ": " + '
            f'{str(source)!r} + "\\n")\n'
            'if phase == "A" or report == "yes":\n'
            '    print(json.dumps({"reason":"compiler-artifact", "package_id":app_id,\n'
            '        "executable":str(binary), "fresh":phase == "B"}))\n'
            'print(json.dumps({"reason":"compiler-artifact", "package_id":test_id,\n'
            '    "executable":str(test_binary), "fresh":False}))\n'
        )
        request = self.slot / "request.json"
        receipt = self.slot / "receipt.json"
        binary = self.slot / "debug/wow-sim"
        for phase in ["A", "B"]:
            (self.slot / ".owner").write_text("test-owner")
            if phase == "B":
                before = binary.stat()
                digest = hashlib.sha256(binary.read_bytes()).hexdigest()
                source.write_text("#[test] fn foo() { assert_eq!(2, 2); }")
                self.git("commit", "-qam", "test B only")
            request.write_text(json.dumps({
                "slot": str(self.slot), "worktree": str(self.tree),
                "owner": "test-owner", "unit": "test-only", "receipt": str(receipt),
                "cargo": [sys.executable, "-c", emitter, str(self.slot), phase,
                          "yes" if report_application else "no", packages["probe"],
                          packages["tests"]]}))
            result = subprocess.run([sys.executable, "-B", str(self.module.__file__),
                                     "--execute", str(request)], capture_output=True)
            self.assertEqual(result.returncode, 0, result.stderr)
        saved = json.loads(receipt.read_text())
        self.assertEqual(saved["changed_paths"], ["tests/foo.rs"])
        self.assertEqual(saved["result"], "success")
        self.assertEqual(binary.stat().st_mtime_ns, before.st_mtime_ns)
        self.assertEqual(binary.stat().st_ctime_ns, before.st_ctime_ns)
        self.assertEqual(hashlib.sha256(binary.read_bytes()).hexdigest(), digest)

    def test_test_only_diff_ignores_unreported_application(self):
        self.run_test_only_pair(False)

    def test_test_only_diff_ignores_fresh_disjoint_application(self):
        self.run_test_only_pair(True)

    def test_worker_preserves_binary_streams_and_launcher_arguments(self):
        import sys
        (self.slot / ".owner").write_text("test-owner")
        verified = dict(self.prepare(), result="success", artifacts={})
        self.module.write_json(self.slot / ".verified-source-identity.json", verified)
        self.module.write_json(self.slot / ".source-identity.json", verified)
        request = self.slot / "request.json"
        request.write_text(json.dumps({
            "slot": str(self.slot), "worktree": str(self.tree), "owner": "test-owner",
            "unit": "streams", "receipt": str(self.slot / "receipt.json"),
            "cargo": [sys.executable, "-c",
                      'import os,sys; assert len(sys.argv)==1; '
                      'os.write(1,b"stdout\\xff\\x00"); os.write(2,b"stderr\\xfe\\x00")']}))
        result = subprocess.run([sys.executable, str(self.module.__file__),
                                 "--execute", str(request)], capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(result.stdout, b"stdout\xff\x00")
        pruning_line = result.stderr.split(b"\n", 1)[0]
        pruning = json.loads(pruning_line)
        self.assertEqual(pruning["slot"], str(self.slot))
        self.assertFalse(pruning["dry_run"])
        self.assertEqual(pruning["removed"], [])
        self.assertEqual((self.slot / "streams.cargo.jsonl").read_bytes(),
                         b"stdout\xff\x00")
        self.assertEqual((self.slot / "streams.cargo.stderr").read_bytes(),
                         b"stderr\xfe\x00")

    def test_hidden_stream_allows_diff_outside_package_roots(self):
        current = self.prepare()
        self.add_reported_executable(current)
        current.update(changed_paths=["README.md"], reported_artifacts=[],
                       package_roots={"probe": [str(self.tree / "app")]})
        receipt = self.slot / "receipt.json"
        self.module.finish_build(self.slot, receipt, current, None, {}, 0)
        self.assertEqual(json.loads(receipt.read_text())["result"], "success")

    def test_changed_artifacts_and_identity_are_recorded(self):
        previous = self.prepare()
        previous["artifacts"] = {"debug/probe": "abc"}
        (self.tree / "src/main.rs").write_text("changed")
        current = self.prepare(previous)
        receipt = self.slot / "receipt.json"
        self.add_reported_executable(current)
        self.module.finish_build(self.slot, receipt, current, previous,
                                 {"debug/probe": "def"}, 0)
        saved = json.loads(receipt.read_text())
        self.assertEqual(saved["artifacts"], {"debug/probe": "def"})
        self.assertEqual(saved["identity"], current["identity"])



class SharedSlotCargoTests(unittest.TestCase):
    """Real Cargo builds of worktrees that share one slot."""

    CARGO = ["cargo", "build", "--offline", "--message-format=json"]

    def setUp(self):
        SlotBuildTests.setUp(self)
        self.snapshot = self.module.snapshot_commit.real
        self.first = self.slot / "first"
        self.write(self.first, {
            "Cargo.toml": '[workspace]\nmembers=["same","app"]\nresolver="2"\n',
            "same/Cargo.toml": '[package]\nname="same"\nversion="0.1.0"\nedition="2021"\n',
            "same/src/lib.rs": 'pub const SAME: &str = "same";\n',
            "app/Cargo.toml": '[package]\nname="app"\nversion="0.1.0"\nedition="2021"\n'
                              '[features]\nother=[]\n[dependencies]\nsame={path="../same"}\n',
            "app/build.rs": 'fn main() { println!("cargo:rerun-if-changed=lists");\n'
                            'println!("cargo:rustc-env=COUNT={}", std::fs::read_dir("lists").unwrap().count()); }\n',
            "app/lists/one": "1", "app/lists/two": "2",
            "app/src/text.txt": "first",
            "app/src/main.rs": 'fn main() { println!("{} {} {} {}", same::SAME, include_str!("text.txt"),\n'
                               'env!("COUNT"), cfg!(feature = "other")); }\n'})
        self.git(self.first, "init", "-q")
        self.git(self.first, "config", "user.email", "test@example.com")
        self.git(self.first, "config", "user.name", "Test")
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.first,
                       check=True, capture_output=True)
        self.git(self.first, "add", ".")
        self.git(self.first, "commit", "-qm", "first")

    def write(self, tree, files):
        for name, content in files.items():
            (tree / name).parent.mkdir(parents=True, exist_ok=True)
            (tree / name).write_text(content)

    def git(self, tree, *args):
        subprocess.run(["git", "-C", str(tree), *args], check=True, capture_output=True)

    def worktree(self, name, files=(), gone=()):
        tree = self.slot / name
        self.git(self.first, "worktree", "add", "-q", "--detach", str(tree), "HEAD")
        self.write(tree, dict(files))
        for file in gone:
            (tree / file).unlink()
        for path in tree.rglob("*"):  # a checkout older than every output in the slot
            os.utime(path, (1, 1))
        return tree

    def start(self, tree, slot, cargo):
        """Start the launcher's worker with the files of the tree in the source folder of the slot."""
        slot.mkdir(exist_ok=True)
        (slot / ".owner").write_text("test-owner")
        request = slot / "request.json"
        request.write_text(json.dumps({
            "slot": str(slot), "worktree": str(self.slot / f"source-{slot.name}"), "owner": "test-owner",
            "repository": str(tree), "commit": self.snapshot(tree),
            "unit": "step", "receipt": str(slot / "receipt.json"), "cargo": cargo,
            "release_lease": False}))
        return subprocess.Popen(
            [sys.executable, "-B", str(SCRIPT), "--execute", str(request)],
            env=dict(os.environ, CARGO_TARGET_DIR=str(slot), RUSTC_WRAPPER=""),
            stdout=subprocess.PIPE, stderr=subprocess.PIPE)

    def build(self, tree, *features, works=True):
        """Return the compiled crates and the text of the program."""
        receipt = self.slot / "receipt.json"
        worker = self.start(tree, self.slot, [*self.CARGO, *features])
        _, errors = worker.communicate()
        self.assertEqual(worker.returncode == 0, works, errors.decode())
        compiled = {record["target"]["name"] for record in
                    json.loads(receipt.read_text())["reported_artifacts"] if not record["fresh"]}
        text = subprocess.check_output([self.slot / "debug/app"], text=True).split() if works else None
        return compiled, text

    def test_other_worktree_and_back_compile_only_what_differs(self):
        compiled, text = self.build(self.first)
        self.assertEqual((compiled, text), ({"same", "app", "build-script-build"},
                                            ["same", "first", "2", "false"]))
        second = self.worktree("second", {"app/src/text.txt": "second"})
        self.assertEqual(self.build(second), ({"app"}, ["same", "second", "2", "false"]))
        self.assertEqual(self.build(self.first), ({"app"}, ["same", "first", "2", "false"]))
        self.assertEqual(self.build(self.first), (set(), ["same", "first", "2", "false"]))

    def test_build_script_sees_new_and_deleted_files_of_the_other_worktree(self):
        self.build(self.first)
        fewer = self.worktree("fewer", gone=["app/lists/two"])
        more = self.worktree("more", {"app/lists/three": "3"})
        for tree, count in ((fewer, "1"), (self.first, "2"), (more, "3"), (self.first, "2")):
            compiled, text = self.build(tree)
            self.assertEqual(text[2], count)
            self.assertNotIn("same", compiled)

    def test_equal_content_is_newer_than_the_output_of_another_client(self):
        self.build(self.first)
        second = self.worktree("second", {"app/src/text.txt": "second"})
        self.build(second, "--features", "other")
        third = self.worktree("third", {"app/src/text.txt": "second"})
        self.assertEqual(self.build(third)[1], ["same", "second", "2", "false"])
        self.assertEqual(self.build(third, "--features", "other"),
                         (set(), ["same", "second", "2", "true"]))

    def test_two_slots_build_one_worktree_at_the_same_time(self):
        text = self.first / "app/src/text.txt"
        slots = [self.slot / "slot-a", self.slot / "slot-b"]
        # Slot B records "second" before slot A compiles "first": its time is older than that output.
        for slot, content in ((slots[1], "second"), (slots[0], "first")):
            text.write_text(content)
            _, errors = (worker := self.start(self.first, slot, self.CARGO)).communicate()
            self.assertEqual(worker.returncode, 0, errors.decode())
        text.write_text("second")
        late = ["sh", "-c", 'touch "$CARGO_TARGET_DIR/started"; sleep 2; exec "$@"', "sh", *self.CARGO]
        workers = [self.start(self.first, slots[0], late)]
        while not (slots[0] / "started").exists():
            time.sleep(0.02)
        workers.append(self.start(self.first, slots[1], self.CARGO))
        for slot, worker in zip(slots, workers):
            _, errors = worker.communicate()
            self.assertEqual(worker.returncode, 0, errors.decode())
            self.assertEqual(subprocess.check_output([slot / "debug/app"], text=True).split()[1], "second")

    def test_one_slot_builds_two_worktrees_one_after_the_other(self):
        log = self.slot / "log"
        cargo = ["sh", "-c", f'echo start >> {log}; sleep 1; "$@"; code=$?; echo end >> {log}; exit $code',
                 "sh", *self.CARGO]
        slot = self.slot / "shared"
        workers = []
        for number, tree in enumerate((self.first, self.worktree("second")), 1):
            workers.append(self.start(tree, slot, cargo))
            while number == 1 and not log.exists():
                time.sleep(0.02)
        for worker in workers:
            _, errors = worker.communicate()
            self.assertEqual(worker.returncode, 0, errors.decode())
        self.assertEqual(log.read_text().split(), ["start", "end"] * 2)

    def test_a_snapshot_has_changed_new_and_deleted_files_and_leaves_the_worktree_alone(self):
        tree = self.worktree("lane", {"app/src/text.txt": "changed", "app/lists/three": "3"}, gone=["app/lists/two"])
        status = lambda: subprocess.check_output(["git", "-C", str(tree), "status", "--porcelain"], text=True)
        before = status()
        commit = self.snapshot(tree)
        self.assertEqual(status(), before)
        source = self.slot / "source"
        self.module.check_out_source(tree, source, commit)
        self.assertEqual((source / "app/src/text.txt").read_text(), "changed")
        self.assertEqual(sorted(path.name for path in (source / "app/lists").iterdir()), ["one", "three"])
        (source / "left").write_text("from an earlier build")
        head = subprocess.check_output(["git", "-C", str(tree), "rev-parse", "HEAD"], text=True).strip()
        self.module.check_out_source(tree, source, head)
        self.assertFalse((source / "left").exists())
        self.assertEqual((source / "app/src/text.txt").read_text(), "first")

    def test_a_source_folder_of_another_repository_is_refused(self):
        other = self.slot / "other"
        other.mkdir()
        self.git(other, "init", "-q")
        with self.assertRaisesRegex(ValueError, "another repository"):
            self.module.check_out_source(self.first, other, "HEAD")

    def test_crate_compiled_by_a_failed_build_stays_and_is_accepted(self):
        self.build(self.first)
        broken = self.worktree("broken", {"same/src/lib.rs": 'pub const SAME: &str = "new";\n',
                                          "app/src/main.rs": "fn main() { missing(); }\n"})
        compiled, _ = self.build(broken, works=False)
        self.assertIn("same", compiled)
        self.write(broken, {"app/src/main.rs": 'fn main() { println!("{}", same::SAME); }\n'})
        self.assertEqual(self.build(broken), ({"app"}, ["new"]))
        self.assertEqual(self.build(self.first)[1], ["same", "first", "2", "false"])


class LockClosureTransitionTests(unittest.TestCase):
    setUp = SourceFreshnessTests.setUp
    git = SourceFreshnessTests.git
    # The changed leaf is two edges away from probe. Unrelated is outside
    # probe's closure; switching the root dependency exercises both cases.
    def lock_text(self, version, depends):
        return (f'version = 3\n\n[[package]]\nname = "probe"\nversion = "0.1.0"\n'
                f'dependencies = ["{depends}"]\n\n'
                '[[package]]\nname = "stable"\nversion = "1.0.0"\n\n'
                '[[package]]\nname = "middle"\nversion = "1.0.0"\n'
                'dependencies = ["leaf"]\n\n'
                f'[[package]]\nname = "leaf"\nversion = "{version}"\n'
                'source = "registry+https://github.com/rust-lang/crates.io-index"\n')

    def setup_transition(self, depends="stable", unit_folder=False):
        self.package_id = f"path+file://{self.tree}#probe@0.1.0"
        self.output = self.slot / "debug/deps/libprobe-123.rlib"
        self.fingerprint = self.slot / "debug/.fingerprint/probe-123/lib-probe"
        if unit_folder:  # the layout of Cargo 1.100
            unit = self.slot / "debug/build/probe/0123456789abcdef"
            self.output, self.fingerprint = unit / "out/libprobe-123.rlib", unit / "fingerprint/lib-probe"
        self.output.parent.mkdir(parents=True)
        self.output.write_bytes(b"compiled artifact")
        self.output.with_name("probe-123.d").write_text(
            f"{self.output}: {self.tree}/src/main.rs\n")
        self.fingerprint.parent.mkdir(parents=True)
        self.fingerprint.write_text("fingerprint")
        self.lock_old = self.lock_text("1.0.0", depends)
        (self.tree / "Cargo.lock").write_text(self.lock_old)
        self.git("add", ".")
        self.git("commit", "-qm", "old lock")
        self.old_revision = self.git("rev-parse", "HEAD").decode().strip()
        result, receipt = self.execute(False)
        self.assertIsNone(result, result)
        self.assertEqual(receipt["result"], "success")
        return receipt

    def execute(self, fresh, kind="lib", cargo=("fake-compiler",)):
        (self.slot / ".owner").write_text("test-owner")
        request = self.slot / "request.json"
        receipt = self.slot / "receipt.json"
        request.write_text(json.dumps({"slot": str(self.slot), "worktree": str(self.tree),
            "owner": "test-owner", "unit": "fixture", "receipt": str(receipt),
            "cargo": list(cargo)}))
        record = {"reason": "compiler-artifact", "package_id": self.package_id,
                  "manifest_path": str(self.tree / "Cargo.toml"),
                  "target": {"name": "probe", "kind": [kind]},
                  "filenames": [str(self.output)], "executable": None, "fresh": fresh}
        error = None
        with patch.object(self.module, "read_package_roots", return_value={
                self.package_id: [str(self.tree)]}), \
             patch.object(self.module, "run_build_command", return_value=(0, [record])):
            try:
                self.module.execute_build(request)
            except ValueError as exc:
                error = str(exc)
        return error, json.loads(receipt.read_text())

    def change_lock(self, depends="stable"):
        (self.tree / "Cargo.lock").write_text(self.lock_text("2.0.0", depends))
        self.git("add", "Cargo.lock")
        self.git("commit", "-qm", "change leaf")

    def make_legacy(self, mismatch=False, lock_closure=None):
        import hashlib
        path = self.slot / ".verified-source-identity.json"
        previous = json.loads(path.read_text())
        certificate = previous["artifact_certificates"][str(self.output.relative_to(self.slot))]
        # Strip any new lock-closure representation to model a persisted old receipt.
        certificate = {"inputs": dict(certificate["inputs"]), "sha256": certificate["sha256"]}
        certificate["inputs"]["Cargo.lock"] = hashlib.sha256(
            b"different lock" if mismatch else self.lock_old.encode()).hexdigest()
        if lock_closure:
            certificate["lock_closure"] = lock_closure
        previous["artifact_certificates"] = {str(self.output.relative_to(self.slot)): certificate}
        path.write_text(json.dumps(previous))

    def test_patched_package_without_build_script_is_certified_unless_its_files_change(self):
        package = self.tree / "patched"
        (package / "src").mkdir(parents=True)
        (package / "src/lib.rs").write_text("// patched\n")
        manifest = '[package]\nname="patched"\nversion="0.1.0"\n'
        (package / "Cargo.toml").write_text(manifest)
        (self.tree / "Cargo.lock").write_text(
            'version = 3\n[[package]]\nname = "patched"\nversion = "0.1.0"\n')
        self.git("add", ".")
        self.git("commit", "-qm", "patched package")
        self.package_id = f"path+file://{package}#0.1.0"
        output = self.slot / "debug/deps/libpatched-123.rlib"
        record = {"reason": "compiler-artifact", "package_id": self.package_id,
                  "manifest_path": str(package / "Cargo.toml"),
                  "target": {"name": "patched", "kind": ["lib"]},
                  "filenames": [str(output)], "executable": None, "fresh": False}

        def build(changed_file):
            def compile_package(*_):
                output.parent.mkdir(parents=True, exist_ok=True)
                output.write_bytes(b"compiled")
                output.with_name("patched-123.d").write_text(f"{output}: {package}/src/lib.rs\n")
                if changed_file:
                    (package / changed_file).write_text("# changed during the build\n")
                return 0, [record]

            (self.slot / ".owner").write_text("test-owner")
            request, receipt = self.slot / "request.json", self.slot / "receipt.json"
            request.write_text(json.dumps({"slot": str(self.slot), "worktree": str(self.tree),
                "owner": "test-owner", "unit": "fixture", "receipt": str(receipt), "cargo": ["fake-compiler"]}))
            # The roots of `cargo metadata --no-deps`: no entry for the package of `[patch]`.
            with patch.object(self.module, "read_package_roots", return_value={"app": [str(self.tree)]}), \
                 patch.object(self.module, "run_build_command", side_effect=compile_package):
                try:
                    self.module.execute_build(request)
                except ValueError as error:
                    return str(error)
            return None

        self.assertIsNone(build(None))
        for name in ("Cargo.toml", "build.rs", "Cargo.lock"):
            with self.subTest(changed=name):
                shutil.rmtree(self.slot / "debug", ignore_errors=True)
                for state in (".source-identity.json", ".verified-source-identity.json"):
                    (self.slot / state).unlink(missing_ok=True)
                self.assertIn(f"compiler inputs changed during build for {output}", build(name) or "accepted")
                (package / name).unlink()
                (package / "Cargo.toml").write_text(manifest)

    def test_uncertified_fresh_workspace_libraries_evict_then_rebuild(self):
        names = ("sim-xml", "sim-lua-bridge")
        records = []
        for name in names:
            root = self.tree / "crates" / name
            (root / "src").mkdir(parents=True)
            (root / "Cargo.toml").write_text(f'[package]\nname="{name}"\nversion="0.1.0"\n')
            (root / "src/lib.rs").write_text(f'// {name}\n')
            target = name.replace("-", "_")
            output = self.slot / f"debug/deps/lib{target}-abc123.rlib"
            output.parent.mkdir(parents=True, exist_ok=True)
            output.write_bytes(name.encode())
            output.with_name(f"{target}-abc123.d").write_text(f"{output}: {root}/src/lib.rs\n")
            fingerprint = self.slot / f"debug/.fingerprint/{name}-abc123/stamp"
            fingerprint.parent.mkdir(parents=True)
            fingerprint.write_text("fingerprint")
            records.append({"reason": "compiler-artifact", "package_id": f"path+file://{root}#0.1.0",
                            "manifest_path": str(root / "Cargo.toml"),
                            "target": {"name": target, "kind": ["lib"]},
                            "filenames": [str(output)], "executable": None, "fresh": True})
        (self.tree / "Cargo.lock").write_text('version = 3\n' + ''.join(
            f'\n[[package]]\nname="{name}"\nversion="0.1.0"\n' for name in names))
        self.git("add", ".")
        self.git("commit", "-qm", "workspace fixture")
        other = self.slot / "debug/deps/libother-456.rlib"
        other.write_bytes(b"keep")
        other_fingerprint = self.slot / "debug/.fingerprint/other-456/stamp"
        other_fingerprint.parent.mkdir(parents=True)
        other_fingerprint.write_text("keep")
        (self.slot / ".owner").write_text("test-owner")
        request = self.slot / "request.json"
        receipt_path = self.slot / "receipt.json"
        request.write_text(json.dumps({"slot": str(self.slot), "worktree": str(self.tree),
            "owner": "test-owner", "unit": "fixture", "receipt": str(receipt_path),
            "cargo": ["fake-compiler"]}))
        roots = {record["package_id"]: [str(Path(record["manifest_path"]).parent)] for record in records}

        def execute():
            (self.slot / ".owner").write_text("test-owner")
            with patch.object(self.module, "read_package_roots", return_value=roots), \
                 patch.object(self.module, "run_build_command", return_value=(0, records)):
                try:
                    self.module.execute_build(request)
                except ValueError as error:
                    return str(error), json.loads(receipt_path.read_text())
            return None, json.loads(receipt_path.read_text())

        error, receipt = execute()
        self.assertIsNotNone(error)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertEqual(len([e for e in receipt["dep_info_errors"] if "uncertified fresh artifact" in e]), 2)
        expected = {f"debug/deps/lib{name.replace('-', '_')}-abc123.rlib" for name in names}
        expected |= {f"debug/.fingerprint/{name}-abc123" for name in names}
        self.assertEqual(set(receipt["evicted_artifacts"]), expected)
        for record in records:
            self.assertFalse(Path(record["filenames"][0]).exists())
        self.assertTrue(other.exists())
        self.assertTrue(other_fingerprint.exists())

        for record in records:
            Path(record["filenames"][0]).write_bytes(b"rebuilt")
            record["fresh"] = False
        error, receipt = execute()
        self.assertIsNone(error, error)
        self.assertEqual(receipt["result"], "success")
        for record in records:
            self.assertIn(str(Path(record["filenames"][0]).relative_to(self.slot)),
                          full_identity(self.slot)["artifact_certificates"])
            record["fresh"] = True
        error, receipt = execute()
        self.assertIsNone(error, error)
        self.assertEqual(receipt["result"], "success")
        self.assertTrue(all(Path(record["filenames"][0]).exists() for record in records))
        self.assertTrue(other.exists())
        self.assertTrue(other_fingerprint.exists())

    def test_path_version_only_transition_accepts_and_evicts(self):
        self.setup_transition()
        self.package_id = f"path+file://{self.tree}/probe#0.1.0"
        # Create a certificate with the actual Cargo path-ID form.
        error, _ = self.execute(False)
        self.assertIsNone(error, error)
        self.change_lock()
        error, _ = self.execute(True)
        self.assertIsNone(error, error)
        (self.tree / "Cargo.lock").write_text(self.lock_text("2.0.0", "middle"))
        self.git("add", "Cargo.lock")
        self.git("commit", "-qm", "change closure")
        error, _ = self.execute(True)
        self.assertIsNotNone(error)
        self.assertFalse(self.output.exists())
        self.assertFalse(self.fingerprint.exists())

    def test_duplicate_name_version_resolves_source(self):
        lock = b'''version = 3
[[package]]
name = "probe"
version = "0.1.0"
dependencies = ["storage 0.2.0 (git+https://example.org/repo?rev=abc)"]
[[package]]
name = "storage"
version = "0.2.0"
source = "registry+https://example.org/index"
[[package]]
name = "storage"
version = "0.2.0"
source = "git+https://example.org/repo?rev=abc#abc"
'''
        digest = self.module.lock_closure_digest(lock, "path+file:///tmp/probe#probe@0.1.0")
        changed_other = lock.replace(b'example.org/index', b'other.org/index')
        self.assertEqual(digest, self.module.lock_closure_digest(changed_other, "path+file:///tmp/probe#probe@0.1.0"))

    def test_certification_rereads_lock_and_separates_packages(self):
        current = self.setup_transition("middle")
        record = current["reported_artifacts"][0]
        lock = self.tree / "Cargo.lock"
        original = lock.read_bytes()
        changed = self.lock_text("2.0.0", "middle").encode()
        middle = "path+file:///middle#1.0.0"
        cases = [(original, self.package_id), (original, self.package_id),
                 (original, middle), (changed, self.package_id),
                 (b"invalid [", self.package_id), (original, self.package_id)]
        paths = [self.output.with_name(f"libprobe-{i:016x}.rlib") for i in range(len(cases))]
        for path in paths:
            path.write_bytes(self.output.read_bytes())
            path.with_suffix(".d").write_text(f"{path}: {self.tree}/src/main.rs\n")

        def records():
            for path, (data, package) in zip(paths, cases):
                lock.write_bytes(data)
                yield dict(record, package_id=package, filenames=[str(path)], fresh=False)

        current["reported_artifacts"] = records()
        certificates, errors = self.module.certify_artifacts(
            current, None, current["source_hashes"], self.module.hash_artifacts(self.slot, paths),
            self.module.read_dep_info_snapshot(self.slot, self.tree))
        self.assertEqual(errors, [f"compiler inputs changed during build for {paths[i]}"
                                  for i in (3, 4)])
        for index in (3, 4):
            self.assertNotIn(str(paths[index].relative_to(self.slot)), certificates)
        for index in (0, 1, 2, 5):
            cert = certificates[str(paths[index].relative_to(self.slot))]
            self.assertEqual(cert["lock_closure"], self.module.lock_closure_digest(*cases[index]))
        self.assertEqual(len({cert["lock_closure"] for cert in certificates.values()}), 2)
        self.assertEqual(certificates[str(paths[0].relative_to(self.slot))],
                         certificates[str(paths[5].relative_to(self.slot))])

    def test_checksum_and_dependency_edges_change_digest(self):
        lock = b'''version = 3
[[package]]
name = "probe"
version = "0.1.0"
dependencies = ["a", "b"]
[[package]]
name = "a"
version = "1.0.0"
checksum = "one"
dependencies = ["b"]
[[package]]
name = "b"
version = "1.0.0"
'''
        package = "path+file:///tmp/probe#probe@0.1.0"
        digest = self.module.lock_closure_digest(lock, package)
        self.assertNotEqual(digest, self.module.lock_closure_digest(lock.replace(b'"one"', b'"two"'), package))
        self.assertNotEqual(digest, self.module.lock_closure_digest(lock.replace(b'dependencies = ["b"]', b'dependencies = []'), package))

    def test_build_script_parent_fingerprint_is_evicted(self):
        self.setup_transition("middle")
        self.output.unlink()
        self.fingerprint.unlink()
        self.output = self.slot / "debug/build/probe-abc123/build-script-build"
        self.output.parent.mkdir(parents=True)
        self.output.write_bytes(b"build script")
        self.output.with_suffix(".d").write_text(f"{self.output}: {self.tree}/src/main.rs\n")
        self.fingerprint = self.slot / "debug/.fingerprint/probe-abc123/build-script-build-script-build"
        self.fingerprint.parent.mkdir(parents=True)
        self.fingerprint.write_text("fingerprint")
        error, _ = self.execute(False)
        self.assertIsNone(error, error)
        self.change_lock("middle")
        error, _ = self.execute(True)
        self.assertIsNotNone(error)
        self.assertFalse(self.output.exists())
        self.assertFalse(self.fingerprint.exists())

    def test_unidentified_fingerprint_fails_without_deleting_unrelated(self):
        self.setup_transition("middle")
        self.fingerprint.unlink()
        self.fingerprint.parent.rmdir()
        other = self.slot / "debug/.fingerprint/other-456/stamp"
        other.parent.mkdir(parents=True)
        other.write_text("keep")
        self.change_lock("middle")
        error, _ = self.execute(True)
        self.assertFalse(self.output.exists())
        self.assertTrue(other.exists())
        self.assertIn(str(self.output), error)
        self.assertIn("fingerprint", error)
        self.assertIn("could not be identified", error)
        self.execute(False)
        self.assertTrue(other.exists())

    def rejected_dylib(self):
        receipt = self.setup_transition()
        uplift = self.slot / "debug/libprobe.so"
        uplift.write_bytes(b"selected dylib")
        receipt["reported_artifacts"] = [{
            "package_id": f"path+file://{self.tree}/probe#0.1.0",
            "target": {"name": "probe", "kind": ["dylib"]}, "fresh": True,
            "executable": None, "filenames": [str(uplift)]}]
        receipt["rejected_artifacts"] = [str(uplift)]
        receipt["dep_info_errors"] = [f"uncertified fresh artifact {uplift}"]
        return receipt, uplift

    def dylib_unit(self, uplift, digest, *, deps=False, linked=True):
        profile = uplift.parent
        if deps:
            output = profile / f"deps/libprobe-{digest}.so"
            marker = profile / f".fingerprint/probe-{digest}/lib-probe"
        else:
            unit = profile / "build/probe" / digest
            output = unit / "out/libprobe.so"
            marker = unit / "fingerprint/lib-probe"
        output.parent.mkdir(parents=True, exist_ok=True)
        marker.parent.mkdir(parents=True)
        marker.write_text("fingerprint")
        if linked:
            output.hardlink_to(uplift)
        else:
            output.write_bytes(uplift.read_bytes())
        return output, marker

    def finish_rejected_dylib(self, receipt, uplift):
        path = self.slot / "receipt.json"
        with self.assertRaisesRegex(ValueError, "uncertified fresh artifact") as error:
            self.module.finish_build(self.slot, path, receipt, None, {}, 0)
        self.assertFalse(uplift.exists())
        self.assertEqual(json.loads(path.read_text())["result"], "stale-artifacts")
        return str(error.exception)

    def retry_fixture(self, mixed=False, ambiguous=False):
        receipt, uplift = self.rejected_dylib()
        self.dylib_unit(uplift, "a7ab53a6e466f08d")
        if ambiguous:
            self.dylib_unit(uplift, "62709a8dd6055676")
        verified = json.loads((self.slot / ".verified-source-identity.json").read_text())
        dependency = verified["reported_artifacts"][0].copy()
        dependency["fresh"] = not mixed
        receipt["reported_artifacts"].append(dependency)
        receipt["changed_paths"] = []
        receipt["content_changed_paths"] = []
        receipt["uncertified_output"] = str(uplift)
        receipt["dep_info_errors"] = [f"uncertified fresh artifact {uplift}; rebuild required"]
        with self.assertRaisesRegex(ValueError, "uncertified fresh artifact"):
            self.module.finish_build(self.slot, self.slot / "receipt.json", receipt,
                                     verified, verified["artifacts"], 0)
        self.assertEqual(json.loads((self.slot / ".verified-source-identity.json").read_text()), verified)
        return uplift

    def check_retry(self, refresh):
        src = self.tree / "src/main.rs"
        before = src.stat().st_mtime_ns
        error, receipt = self.execute(False)
        self.assertIsNone(error, error)
        self.assertEqual(src.stat().st_mtime_ns != before, refresh)
        self.assertEqual("src/main.rs" in receipt["changed_paths"], refresh)

    def test_exact_retry_after_complete_dylib_eviction_keeps_source_mtime(self):
        receipt = self.setup_transition()
        uplift = self.slot / "debug/libprobe.so"
        self.dylib_unit_from_build(uplift, b"uncertified")
        src = self.tree / "src/main.rs"
        before = src.stat().st_mtime_ns
        record = {"reason": "compiler-artifact", "package_id": self.package_id,
                  "manifest_path": str(self.tree / "Cargo.toml"),
                  "target": {"name": "probe", "kind": ["dylib"]},
                  "filenames": [str(uplift)], "executable": None, "fresh": True}
        dependency = dict(receipt["reported_artifacts"][0], fresh=True)
        request = self.slot / "request.json"
        (self.slot / ".owner").write_text("test-owner")
        with patch.object(self.module, "read_package_roots", return_value=receipt["package_roots"]), \
             patch.object(self.module, "run_build_command", return_value=(0, [dependency, record])):
            with self.assertRaisesRegex(ValueError, "uncertified fresh artifact"):
                self.module.execute_build(request)
            self.assertFalse(uplift.exists())
            def rebuild(*args):
                self.dylib_unit_from_build(uplift, b"rebuilt")
                return 0, [dependency, dict(record, fresh=False)]
            (self.slot / ".owner").write_text("test-owner")
            with patch.object(self.module, "run_build_command", side_effect=rebuild):
                self.assertEqual(self.module.execute_build(request), 0)
        self.assertEqual(src.stat().st_mtime_ns, before)
        state = full_identity(self.slot)
        self.assertEqual(state["changed_paths"], [])
        self.assertEqual(state["artifact_certificates"]["debug/libprobe.so"]["sha256"],
                         hashlib.sha256(b"rebuilt").hexdigest())

    def test_rlib_written_after_its_cargo_record_is_certified(self):
        self.setup_transition()
        metadata = self.output.with_suffix(".rmeta")
        metadata.write_bytes(b"metadata")
        record = {"reason": "compiler-artifact", "package_id": self.package_id,
                  "manifest_path": str(self.tree / "Cargo.toml"),
                  "target": {"name": "probe", "kind": ["lib"]}, "executable": None}

        def build(fresh, *names):
            return self.build_records([dict(record, filenames=[str(name) for name in names], fresh=fresh)])

        self.output.write_bytes(b"written late")
        self.assertIsNone(build(False, metadata))
        self.assertIsNone(build(True, self.output, metadata))
        self.assertTrue(self.output.exists())

    def test_library_of_one_client_stays_certified_after_the_build_of_another(self):
        self.setup_transition()
        uplift = self.slot / "debug/libprobe.so"
        record = {"reason": "compiler-artifact", "package_id": self.package_id,
                  "manifest_path": str(self.tree / "Cargo.toml"),
                  "target": {"name": "probe", "kind": ["dylib"]},
                  "filenames": [str(uplift)], "executable": None, "features": []}
        units = {}
        for client, digest in (("retail", "a7ab53a6e466f08d"), ("mists", "b7ab53a6e466f08d")):
            uplift.unlink(missing_ok=True)
            uplift.write_bytes(client.encode())
            uplift.chmod(0o755)
            units[client], _marker = self.dylib_unit(uplift, digest)
            units[client].with_name("probe.d").write_text(f"{units[client]}: {self.tree}/src/main.rs\n")
            self.assertIsNone(self.build_records([dict(record, fresh=False)]))
        uplift.unlink()
        uplift.hardlink_to(units["retail"])
        self.assertIsNone(self.build_records([dict(record, fresh=True)]))
        self.assertEqual(uplift.read_bytes(), b"retail")

    def test_build_script_certificate_follows_only_build_dependencies(self):
        manifest = self.tree / "Cargo.toml"
        record = {"manifest_path": str(manifest), "target": {"kind": ["custom-build"]}}
        digest = self.module.lock_closure_digest
        for table, same in (("dependencies", True), ("build-dependencies", False)):
            manifest.write_text(f'[package]\nname="probe"\nversion="0.1.0"\n[{table}]\nmiddle="1"\n')
            names = self.module.build_script_dependencies(record)
            old, new = (digest(self.lock_text(leaf, "middle").encode(), "path+file:///probe#0.1.0", names)
                        for leaf in ("1.0.0", "2.0.0"))
            self.assertEqual(old == new, same, table)
        self.assertIsNone(self.module.build_script_dependencies(dict(record, target={"kind": ["lib"]})))

    def build_records(self, records):
        """The error of one launcher build in which Cargo prints `records`, or None."""
        request = self.slot / "request.json"
        (self.slot / ".owner").write_text("test-owner")
        with patch.object(self.module, "read_package_roots", return_value={self.package_id: [str(self.tree)]}), \
             patch.object(self.module, "run_build_command", return_value=(0, records)):
            try:
                self.module.execute_build(request)
            except ValueError as error:
                return str(error)
        return None

    def dylib_unit_from_build(self, uplift, data):
        uplift.write_bytes(data)
        uplift.with_suffix(".d").write_text(f"{uplift}: {self.tree}/src/main.rs\n")
        self.dylib_unit(uplift, "a7ab53a6e466f08d")

    def test_mixed_build_retry_refreshes(self):
        self.retry_fixture(mixed=True)
        self.check_retry(True)

    def test_ambiguous_eviction_retry_refreshes(self):
        self.retry_fixture(ambiguous=True)
        self.check_retry(True)

    def test_recreated_promotion_retry_refreshes(self):
        self.retry_fixture().write_bytes(b"other feature")
        self.check_retry(True)

    def test_changed_dependency_retry_refreshes(self):
        self.retry_fixture()
        self.output.write_bytes(b"other dependency")
        self.check_retry(True)

    def test_changed_lock_retry_refreshes(self):
        self.retry_fixture()
        self.change_lock()
        self.check_retry(True)

    def test_different_command_retry_refreshes(self):
        self.retry_fixture()
        state = full_identity(self.slot)
        state["cargo"].append("--lib")
        self.module.write_json(self.slot / ".source-identity.json", state)
        self.check_retry(True)

    def test_rejected_dylib_evicts_only_promoted_unit(self):
        receipt, uplift = self.rejected_dylib()
        selected = self.dylib_unit(uplift, "a7ab53a6e466f08d")
        sibling = self.dylib_unit(uplift, "62709a8dd6055676", linked=False)
        self.assertNotIn("fingerprint could not", self.finish_rejected_dylib(receipt, uplift))
        self.assertTrue(all(not path.exists() for path in selected))
        self.assertTrue(all(path.exists() for path in sibling))

    def test_rejected_dylib_evicts_hashed_dep_and_fingerprint(self):
        receipt, uplift = self.rejected_dylib()
        selected = self.dylib_unit(uplift, "cea639a85470bdfb", deps=True)
        self.finish_rejected_dylib(receipt, uplift)
        self.assertTrue(all(not path.exists() for path in selected))

    def test_ambiguous_dylib_leaves_both_units_intact(self):
        receipt, uplift = self.rejected_dylib()
        first = self.dylib_unit(uplift, "a7ab53a6e466f08d")
        second = self.dylib_unit(uplift, "62709a8dd6055676")
        self.assertIn("fingerprint could not", self.finish_rejected_dylib(receipt, uplift))
        self.assertTrue(all(path.exists() for path in first + second))

    def test_missing_dylib_marker_cannot_authorize_eviction(self):
        receipt, uplift = self.rejected_dylib()
        output, marker = self.dylib_unit(uplift, "a7ab53a6e466f08d")
        marker.unlink()
        self.assertIn("fingerprint could not", self.finish_rejected_dylib(receipt, uplift))
        self.assertTrue(output.exists())

    def test_uplifted_executable_evicts_hashed_source_and_fingerprint_only(self):
        receipt = self.setup_transition("middle")
        uplift = self.slot / "debug/probe"
        hashed = self.slot / "debug/deps/probe-abc123"
        uplift.write_bytes(b"binary")
        hashed.write_bytes(b"binary")
        fingerprint = self.slot / "debug/.fingerprint/probe-abc123/stamp"
        fingerprint.parent.mkdir(parents=True)
        fingerprint.write_text("fingerprint")
        other = self.slot / "debug/.fingerprint/other-456/stamp"
        other.parent.mkdir(parents=True)
        other.write_text("keep")
        receipt["reported_artifacts"] = [{"package_id": self.package_id,
            "target": {"name": "probe", "kind": ["bin"]},
            "executable": str(uplift), "filenames": [str(uplift)]}]
        receipt["rejected_artifacts"] = [str(uplift)]
        receipt["dep_info_errors"] = ["rejected fixture"]
        with self.assertRaises(ValueError):
            self.module.finish_build(self.slot, self.slot / "receipt.json", receipt, None, {}, 0)
        self.assertFalse(uplift.exists())
        self.assertFalse(hashed.exists())
        self.assertFalse(fingerprint.exists())
        self.assertTrue(other.exists())
        self.assertTrue(self.output.exists())
        self.assertTrue(self.fingerprint.exists())

    def test_rejected_uplifted_executable_evicts_only_linked_cargo_unit(self):
        current = self.setup_transition()
        uplift = self.slot / "debug/probe-tool"
        uplift.write_bytes(b"binary")
        outputs = []
        for digest in ("a7ab53a6e466f08d", "62709a8dd6055676"):
            unit = uplift.parent / "build/probe" / digest
            output = unit / "out/probe_tool"
            output.parent.mkdir(parents=True)
            marker = unit / "fingerprint/bin-probe-tool"
            marker.parent.mkdir()
            marker.write_text("fingerprint")
            outputs.append((output, marker))
        (backing, marker), (sibling, sibling_marker) = outputs
        backing.hardlink_to(uplift)
        sibling.write_bytes(uplift.read_bytes())
        current["reported_artifacts"] = [{"package_id": self.package_id,
            "target": {"name": "probe-tool", "kind": ["bin"]},
            "executable": str(uplift), "filenames": [str(uplift)]}]
        current["rejected_artifacts"] = [str(uplift)]
        current["dep_info_errors"] = ["uncertified fresh artifact; rebuild required"]

        receipt_path = self.slot / "receipt.json"
        with self.assertRaisesRegex(ValueError, "stale artifacts"):
            self.module.finish_build(self.slot, receipt_path, current, None, {}, 0)

        receipt = json.loads(receipt_path.read_text())
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertCountEqual(receipt["evicted_artifacts"],
                              [str(path.relative_to(self.slot))
                               for path in (uplift, backing, marker.parent)])
        self.assertFalse(uplift.exists())
        self.assertFalse(backing.exists())
        self.assertFalse(marker.exists())
        self.assertTrue(sibling.exists())
        self.assertTrue(sibling_marker.exists())

    def test_unrelated_lock_change_accepts_certificate_and_stale_check(self):
        self.setup_transition()
        self.change_lock()
        error, receipt = self.execute(True)
        with self.subTest(check="certificate"):
            self.assertFalse(receipt["dep_info_errors"], error)
        with self.subTest(check="stale"):
            self.assertEqual(self.module.find_stale_artifacts(receipt, {}, receipt["artifacts"]), [])
        self.assertTrue(self.output.exists())

    def test_transitive_lock_change_rejects_fresh_artifact(self):
        self.setup_transition("middle")
        self.change_lock("middle")
        error, receipt = self.execute(True)
        self.assertIsNotNone(error)
        self.assertEqual(receipt["result"], "stale-artifacts")

    def test_program_compiled_for_integration_tests_is_certified_for_a_later_build(self):
        self.setup_transition("middle")
        self.change_lock("middle")
        # Cargo compiles the program for an integration test and reports it with the test.
        self.output.write_bytes(b"compiled for the test")
        error, _ = self.execute(False, kind="bin", cargo=["cargo", "test", "--test", "integration"])
        self.assertIsNone(error, error)
        error, receipt = self.execute(True, kind="bin", cargo=["cargo", "build", "--bin", "probe"])
        self.assertIsNone(error, error)
        self.assertEqual(receipt["result"], "success")
        self.assertTrue(self.output.exists())

    def test_legacy_and_current_lock_bytes_in_one_pass_reject_changed_closure(self):
        self.setup_transition("middle")
        self.make_legacy()
        self.change_lock("middle")
        error, receipt = self.execute(True)
        self.assertIn("lock closure changed", error)
        self.assertEqual(receipt["result"], "stale-artifacts")
        self.assertFalse(self.output.exists())

    def test_old_certificate_is_compared_through_its_committed_lock(self):
        for name, lock_closure in (("no digest", None), ("digest of another launcher", "0" * 64)):
            with self.subTest(name), tempfile.TemporaryDirectory() as directory:
                self.use_new_repository(Path(directory))
                self.setup_transition()
                self.make_legacy(lock_closure=lock_closure)
                # The slot was last used by a later commit than the one with the lock of the certificate.
                self.change_lock()
                path = self.slot / ".verified-source-identity.json"
                previous = json.loads(path.read_text())
                previous["identity"]["head"] = self.git("rev-parse", "HEAD").decode().strip()
                path.write_text(json.dumps(previous))
                error, receipt = self.execute(True)
                self.assertIsNone(error, error)
                self.assertEqual(receipt["result"], "success")
                self.assertTrue(self.output.exists())

    def test_digest_of_another_launcher_rejects_changed_closure(self):
        self.setup_transition("middle")
        self.make_legacy(lock_closure="0" * 64)
        self.change_lock("middle")
        error, _ = self.execute(True)
        self.assertIn("lock closure changed", error)
        self.assertFalse(self.output.exists())

    def use_new_repository(self, slot):
        """Isolate each persisted receipt and its git history."""
        original = self.slot, self.tree
        self.addCleanup(lambda: (setattr(self, "slot", original[0]), setattr(self, "tree", original[1])))
        self.slot, self.tree = slot, slot / "tree"
        (self.tree / "src").mkdir(parents=True)
        self.git("init", "-q")
        self.git("config", "user.email", "test@example.com")
        self.git("config", "user.name", "Test")
        (self.tree / "src/main.rs").write_text("fn main() {}")
        (self.tree / "Cargo.toml").write_text('[package]\nname="probe"\nversion="0.1.0"\n')
        self.git("add", ".")
        self.git("commit", "-qm", "initial")

    def test_unverifiable_legacy_certificate_evicts_output_and_fingerprint(self):
        for unit_folder in (False, True):
            with self.subTest(unit_folder=unit_folder), tempfile.TemporaryDirectory() as directory:
                self.use_new_repository(Path(directory))
                self.setup_transition(unit_folder=unit_folder)
                self.make_legacy(mismatch=True)
                self.change_lock()
                error, receipt = self.execute(True)
                self.assertIsNotNone(error)
                self.assertEqual(receipt["result"], "stale-artifacts")
                with self.subTest(artifact="output"):
                    self.assertFalse(self.output.exists(), "rejected output must be evicted")
                with self.subTest(artifact="fingerprint"):
                    self.assertFalse(self.fingerprint.exists(), "fingerprint must be evicted")

    def test_non_lock_source_change_still_rejects_fresh_artifact(self):
        self.setup_transition()
        (self.tree / "src/main.rs").write_text("fn main() { println!(\"changed\"); }")
        self.git("add", "src/main.rs")
        self.git("commit", "-qm", "change source")
        error, receipt = self.execute(True)
        self.assertIsNotNone(error)
        self.assertEqual(receipt["result"], "stale-artifacts")


if __name__ == "__main__":
    unittest.main()
