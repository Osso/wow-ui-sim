"""Bounded subprocess coverage of the detached full-suite worker."""

import fcntl
import importlib.util
import io
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import patch


RUNNER = Path(__file__).with_name("full_suite.py")
SCOPES = ("integration", "prefork_full_ui", "lib")
PROFILES = ("retail", "ptr", "wrath", "mists", "wowforever", "era", "anniversary")


class IntegrationMetricsTests(unittest.TestCase):
    def run_worker(self, manifest):
        path = Path(tempfile.mkdtemp()) / 'manifest.json'
        path.write_text(json.dumps(manifest))
        return subprocess.run([sys.executable, str(RUNNER.with_name('full_suite_worker.py')),
                               str(path)], capture_output=True, text=True, timeout=20)

    def test_bulk_batch_records_per_name_wall_status_and_cpu_share(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            binary = root / 'native'
            write_executable(binary,
                "import sys, time\n"
                "names = sys.argv[sys.argv.index('--exact') + 1:]\n"
                "for name in names:\n"
                "    sum(i * i for i in range(50000))\n"
                "    time.sleep(.03)\n"
                "    print('test ' + name + ' ... ' + ('FAILED' if name == 'bad' "
                "else 'ignored' if name == 'ignored' else 'ok'), flush=True)\n"
                "sys.exit(1 if 'bad' in names else 0)\n")
            result = root / 'result.json'
            process = self.run_worker({'binary': str(binary), 'names': ['good', 'bad', 'ignored'],
                                       'result': str(result), 'measure_memory': False})
            self.assertEqual(process.returncode, 1, process.stderr)
            records = {record['name']: record for record in json.loads(result.read_text())['records']}
            self.assertEqual(records['good']['status'], 'passed')
            self.assertEqual(records['bad']['status'], 'failed')
            self.assertEqual(records['ignored']['status'], 'ignored')
            self.assertEqual(records['good']['cpu_source'], 'batch_share')
            self.assertGreaterEqual(records['good']['seconds'], .029)
            self.assertGreater(records['good']['cpu_seconds'], 0)
            self.assertIn('test good ... ok', process.stdout)

    def test_case_written_output_and_ignored_reason_keep_their_outcomes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            binary = root / 'native'
            write_executable(binary,
                "import sys\n"
                "names = sys.argv[sys.argv.index('--exact') + 1:]\n"
                "for name in names:\n"
                "    if name == 'noisy':\n"
                "        print('test ' + name + ' ... OK:5')\n"
                "        print('ok', flush=True)\n"
                "    elif name == 'skipped':\n"
                "        print('test ' + name + ' ... ignored, not implemented', flush=True)\n"
                "    else:\n"
                "        print('test ' + name + ' ... ok', flush=True)\n")
            result = root / 'result.json'
            path = root / 'manifest.json'
            path.write_text(json.dumps({'binary': str(binary), 'names': ['noisy', 'skipped', 'plain'],
                                        'result': str(result), 'measure_memory': False}))
            process = subprocess.run([sys.executable, str(RUNNER.with_name('full_suite_worker.py')),
                                       str(path)], capture_output=True, text=True, timeout=20)
            self.assertEqual(process.returncode, 0, process.stderr)
            records = {record['name']: record['status']
                       for record in json.loads(result.read_text())['records']}
            self.assertEqual(records, {'noisy': 'passed', 'skipped': 'ignored', 'plain': 'passed'})

    def test_isolated_name_records_its_own_cpu_and_memory_peak(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            binary = root / 'native'
            write_executable(binary,
                "import sys\n"
                "sum(i * i for i in range(200000))\n"
                "print('test solo ... ok')\n")
            result = root / 'result.json'
            process = self.run_worker({'binary': str(binary), 'names': ['solo'],
                                       'result': str(result), 'measure_memory': True,
                                       'isolate': True})
            self.assertEqual(process.returncode, 0, process.stderr)
            record = json.loads(result.read_text())['records'][0]
            self.assertEqual(record['cpu_source'], 'isolated')
            self.assertGreater(record['cpu_seconds'], 0)
            self.assertGreater(record['memory_peak_bytes'], 0)

    def test_success_without_selected_case_output_is_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            binary = root / 'native'
            write_executable(binary, "print('test result: ok. 0 passed')\n")
            result = root / 'result.json'
            process = self.run_worker({'binary': str(binary), 'names': ['missing'],
                                       'result': str(result), 'measure_memory': False})
            self.assertNotEqual(process.returncode, 0)
            self.assertEqual(json.loads(result.read_text())['records'][0]['status'], 'invalid')


class IntegrationCostRefreshTests(unittest.TestCase):
    def test_measured_durations_replace_known_costs_and_keep_unobserved_names(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            timings = root / 'timings.json'
            costs = root / 'costs.json'
            timings.write_text(json.dumps({
                'observed::case': {'seconds': 2.5, 'cpu_seconds': 2.1},
                'new::case': {'seconds': 0.25, 'cpu_seconds': 0.2}}))
            costs.write_text(json.dumps({'observed::case': 9.0, 'absent::case': 4.0}))
            script = RUNNER.with_name('refresh_integration_costs.py')
            process = subprocess.run([sys.executable, str(script), str(timings), str(costs)],
                                     capture_output=True, text=True, timeout=10)
            self.assertEqual(process.returncode, 0, process.stderr)
            self.assertEqual(json.loads(costs.read_text()),
                             {'absent::case': 4.0, 'new::case': 0.25, 'observed::case': 2.5})

    def test_invalid_measurement_is_rejected_without_writing(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            timings = root / 'timings.json'
            costs = root / 'costs.json'
            timings.write_text(json.dumps({'bad::case': {'seconds': 0}}))
            costs.write_text(json.dumps({'absent::case': 4.0}))
            script = RUNNER.with_name('refresh_integration_costs.py')
            process = subprocess.run([sys.executable, str(script), str(timings), str(costs)],
                                     capture_output=True, text=True, timeout=10)
            self.assertNotEqual(process.returncode, 0)
            self.assertEqual(json.loads(costs.read_text()), {'absent::case': 4.0})


class TestBudgetTests(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location('budget_runner', RUNNER)
        self.runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.runner)

    def test_explicit_budget_scales_permits_and_workers(self):
        for cpus, memory, workers, permits in ((16, 24, 16, 6), (8, 12, 8, 3), (4, 6, 4, 2), (1, 24, 1, 2)):
            with self.subTest(cpus=cpus, memory=memory):
                budget = self.runner.TestBudget(cpus, memory)
                self.assertEqual(budget.shard_count, workers)
                self.assertEqual(budget.timeout_slots, permits)
                self.assertEqual(budget.record(), {'cpus': cpus, 'mem_gib': memory,
                    'integration_shards': workers, 'timeout_child_slots': permits})

    def test_budget_rejects_nonpositive_or_above_admitted_limits(self):
        for cpus, memory in ((0, 24), (17, 24), (16, 0), (16, 25)):
            with self.subTest(cpus=cpus, memory=memory), self.assertRaises(ValueError):
                self.runner.TestBudget(cpus, memory)

    def test_measured_peak_caps_include_headroom_floor_and_unknown_cases(self):
        gib = 1024 ** 3
        peaks = {'peak_bytes': {'small::case': gib, 'large::case': 4 * gib}, 'headroom_percent': 50}
        self.assertEqual(self.runner.shard_memory_bytes(['small::case'], peaks), 5 * gib)
        self.assertEqual(self.runner.shard_memory_bytes(['large::case'], peaks), 6 * gib)
        self.assertEqual(self.runner.shard_memory_bytes(['new::case'], peaks), 6 * gib)


def selection_script(names, body):
    """A fake native test binary that runs every selected name in one process."""
    return ("import pathlib, sys, time\n"
            "root = pathlib.Path(__file__).parent\n"
            "if '--list' in sys.argv:\n"
            "    print('\\n'.join(name + ': test' for name in " + repr(names) + "))\n"
            "    sys.exit(0)\n"
            "selected = sys.argv[sys.argv.index('--exact') + 1:]\n"
            "for name in selected:\n"
            + "".join("    " + line + "\n" for line in body.splitlines())
            + "    print('test ' + name + ' ... ok', flush=True)\n")


class IntegrationShardingTests(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location('shard_runner', RUNNER)
        self.runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.runner)
        self.memory_costs = {'peak_bytes': {'observed': 2 * 1024 ** 3}, 'headroom_percent': 50}
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.launcher = self.root / 'systemd-run'
        write_executable(self.launcher,
            "import os, subprocess, sys\n"
            "for arg in sys.argv[1:sys.argv.index('--')]:\n"
            "    if arg.startswith('CPUAffinity='):\n"
            "        os.sched_setaffinity(0, set(map(int, arg.split('=', 1)[1].split())))\n"
            "sys.exit(subprocess.call(sys.argv[sys.argv.index('--') + 1:]))\n")
        self.runner.confirm_terminated = lambda *args: None

    def run_suite(self, body, costs=None, budget=None, guards=(), tail=(), timings=None,
                  memory_costs=None):
        import io
        binary = self.root / 'test-binary'
        write_executable(binary, body)
        return self.runner.run_dynamic_suite(
            [str(self.launcher), '--unit=fixture', '-p', 'MemoryMax=9G', '--', str(binary)],
            self.root, io.StringIO(), dict(os.environ), costs or {},
            budget or self.runner.TestBudget(2, 24), guards,
            memory_costs or self.memory_costs, tail, timings)

    def tail_plan(self, binary, threads=16):
        return {'name': 'lib', 'command': [str(self.launcher), '--unit=tail', '--', str(binary)],
                'env': dict(os.environ, RUST_TEST_THREADS=str(threads))}

    def test_profile_grouping_uses_only_measured_forever_families(self):
        families = ['protected_method_coverage', 'blizzard_ui_blizzard_apidocumentation']
        self.assertEqual(self.runner.grouped_families_for_profile('wowforever', families),
                         ['protected_method_coverage'])
        self.assertEqual(self.runner.grouped_families_for_profile('mists', families), [])

    def test_family_batches_keep_families_whole_and_heaviest_first(self):
        costs = {'alpha::slow': 100, 'alpha::cheap': 1, 'beta::a': 4}
        families = self.runner.family_queues(['alpha::cheap', 'beta::a', 'alpha::slow'], costs,
                                             ('alpha',))
        self.assertEqual([family[0] for family in families], ['alpha::slow', 'beta::a'])
        self.assertEqual(self.runner.take_batch(families, costs), ['alpha::slow'])
        self.assertEqual(self.runner.take_batch(families, costs), ['alpha::cheap'])
        self.assertEqual(self.runner.take_batch(families, costs), ['beta::a'])
        self.assertEqual(len(families), 0)

    def test_integration_binaries_share_one_step_and_no_batch(self):
        import io
        binaries = []
        for index, names in enumerate((['alpha::a', 'alpha::b'], ['beta::a'])):
            binary = self.root / f'integration_{index:02}'
            write_executable(binary, selection_script(names,
                "with (root / 'ran').open('a') as log:\n"
                "    log.write(pathlib.Path(__file__).name + ' ' + name + '\\n')"))
            binaries.append(str(binary))
        command = [str(self.launcher), '--unit=fixture', '-p', 'MemoryMax=9G', '--', *binaries]
        step, _, _ = self.runner.run_dynamic_suite(
            command, self.root, io.StringIO(), dict(os.environ), {},
            self.runner.TestBudget(2, 24), (), self.memory_costs)
        self.assertEqual((step['exit'], step['tests'], step['targets']),
                         (0, 3, {'integration_00': 2, 'integration_01': 1}))
        self.assertEqual(sorted((self.root / 'ran').read_text().splitlines()),
                         ['integration_00 alpha::a', 'integration_00 alpha::b',
                          'integration_01 beta::a'])

        with self.assertRaisesRegex(ValueError, 'alpha::a is in two binaries'):
            self.runner.run_dynamic_suite(
                [*command, binaries[0]], self.root, io.StringIO(), dict(os.environ), {},
                self.runner.TestBudget(2, 24), (), self.memory_costs)

    def test_empty_prefork_run_fails(self):
        for total, exit_code in ((82, 0), (0, 1)):
            step = {'exit': 0}
            self.runner.require_prefork_cases(
                'prefork', step, f'test result: ok. {total} passed; 0 failed; {total} total\n')
            self.assertEqual(step['exit'], exit_code)

    def test_family_batches_never_mix_case_prefixes(self):
        costs = {f'fam{index}::{name}': 1 for index in range(3) for name in ('a', 'b')}
        families = self.runner.family_queues(list(costs), costs,
                                             ('fam0', 'fam1', 'fam2'))
        batches = []
        while families:
            batches.append(self.runner.take_batch(families, costs))
        names = [name for batch in batches for name in batch]
        self.assertEqual(sorted(names), sorted(costs))
        for batch in batches:
            self.assertEqual(len({self.runner.family_of(name) for name in batch}), 1)

    def test_only_verified_families_keep_contiguous_processes(self):
        costs = {f'fam{index}::{name}': 1 for index in range(4) for name in ('a', 'b')}
        families = self.runner.family_queues(list(costs), costs, ('fam0',))
        self.assertEqual(len(families), 2)
        self.assertEqual(sorted(families[0]), ['fam0::a', 'fam0::b'])
        self.assertEqual(len(families[1]), 6)

    def test_unknown_admission_is_the_worker_share_and_known_uses_its_measured_cap(self):
        gib = 1024 ** 3
        self.assertEqual(self.runner.admission_bytes(['new::case'], self.memory_costs), 3 * gib // 2)
        self.assertEqual(self.runner.admission_bytes(['observed'], self.memory_costs), 3 * gib)

    def test_tail_jobs_reserve_memory_and_threads_from_integration_lanes(self):
        budget = self.runner.TestBudget(16, 24)
        self.assertEqual(self.runner.lane_plan(budget, False), (16, 0))
        self.assertEqual(self.runner.lane_plan(budget, True), (10, 6))
        self.assertEqual(self.runner.lane_plan(self.runner.TestBudget(4, 6), True), (4, 0))
        self.assertEqual(self.runner.lane_plan(self.runner.TestBudget(1, 24), True), (1, 0))

    def test_conformance_runs_exclusively_before_shared_work(self):
        names = ['timeout_reexec::capacity', 'ordinary::a', 'ordinary::b']
        body = selection_script(names, "pass")
        binary = self.root / 'test-binary'
        write_executable(binary, body)
        import io
        step, _, _ = self.runner.run_dynamic_suite(
            [str(self.launcher), '--unit=fixture', '-p', 'MemoryMax=9G', '--', str(binary)],
            self.root, io.StringIO(), dict(os.environ), {}, self.runner.TestBudget(2, 24), (),
            self.memory_costs)
        self.assertEqual(step['exit'], 0)
        self.assertEqual(step['tests'], 3)
        kinds = [batch['kind'] for batch in step['batches_detail']]
        self.assertEqual(kinds[0], 'reserved')

    def test_guarded_batches_leave_running_room_for_ordinary_work(self):
        guarded = [f'guarded::{index}' for index in range(6)]
        names = guarded + ['ordinary::a']
        body = selection_script(names,
            "if name.startswith('guarded::'):\n"
            "    with (root / 'guarded-spans').open('a') as spans:\n"
            "        spans.write(f'{time.monotonic()} start {name}\\n')\n"
            "    time.sleep(.3)\n"
            "    with (root / 'guarded-spans').open('a') as spans:\n"
            "        spans.write(f'{time.monotonic()} end {name}\\n')\n"
            "else:\n"
            "    (root / 'ordinary-ran').touch()")
        # Each guarded case is above the isolation threshold and runs alone.
        step, _, _ = self.run_suite(body, costs={name: 30 for name in guarded}, guards=guarded,
                                    budget=self.runner.TestBudget(3, 24))
        self.assertEqual(step['exit'], 0)
        self.assertEqual(step['tests'], 7)
        self.assertTrue((self.root / 'ordinary-ran').exists())
        spans = sorted((float(at), kind) for at, kind, _ in
                       (line.split() for line in (self.root / 'guarded-spans').read_text().splitlines()))
        active = peak = 0
        for _, kind in spans:
            active += 1 if kind == 'start' else -1
            peak = max(peak, active)
        self.assertGreaterEqual(peak, 2, 'guarded work ran fully serialized')
        self.assertLessEqual(peak, 2, 'guarded work exceeded its permit-derived lane cap')

    def test_each_batch_receives_its_measured_memory_cap(self):
        gib = 1024 ** 3
        launcher = self.root / 'systemd-run'
        write_executable(launcher,
            "import os, subprocess, sys\n"
            "args = sys.argv[1:]\n"
            "value = next(arg.split('=', 1)[1] for arg in args if arg.startswith('MemoryMax='))\n"
            "limit = int(value[:-1]) * 1024 ** 3 if value.endswith('G') else int(value)\n"
            "env = dict(os.environ, TEST_UNIT_MEMORY_BYTES=str(limit))\n"
            "sys.exit(subprocess.call(args[args.index('--') + 1:], env=env))\n")
        names = ['large::case', 'small::case']
        body = selection_script(names,
            "limit = int(os.environ['TEST_UNIT_MEMORY_BYTES'])\n"
            "required = 6 * 1024 ** 3 if name.startswith('large') else 2 * 1024 ** 3\n"
            "assert limit >= required, 'batch unit exceeded its memory budget'\n"
            "(root / (name.split('::')[0] + '-cap')).write_text(str(limit))")
        body = "import os\n" + body
        peaks = {'peak_bytes': {'large::case': 4 * gib, 'small::case': gib}, 'headroom_percent': 50}
        binary = self.root / 'test-binary'
        write_executable(binary, body)
        import io
        step, _, _ = self.runner.run_dynamic_suite(
            [str(launcher), '--unit=fixture', '-p', 'MemoryMax=3G', '--', str(binary)],
            self.root, io.StringIO(), dict(os.environ), {'large::case': 30},
            self.runner.TestBudget(2, 24), (), peaks)
        self.assertEqual(step['exit'], 0)
        self.assertEqual((self.root / 'large-cap').read_text(), str(6 * gib))
        self.assertEqual((self.root / 'small-cap').read_text(), str(5 * gib))

    def test_nonretail_profile_integration_writes_per_name_timings(self):
        names = ['alpha::case']
        binary = self.root / 'test-binary'
        write_executable(binary, selection_script(
            names, "print('test result: ok. 1 passed; 0 failed; 0 ignored', flush=True)"))
        config = self.root / 'tools'
        config.mkdir()
        (config / 'integration-costs.json').write_text('{}')
        (config / 'grouped-fixture-families.json').write_text('{"families": []}')
        timings = self.root / 'forever-timings.json'
        import io
        step, output = self.runner.run_profile_integration(
            'wowforever', {'command': [str(self.launcher), '--unit=fixture', '-p', 'MemoryMax=9G',
                                      '--', str(binary)]}, self.root, io.StringIO(), dict(os.environ),
            self.runner.TestBudget(2, 24), (), self.memory_costs, timings, [])
        self.assertEqual(step['exit'], 0, output)
        records = json.loads(timings.read_text())
        self.assertEqual(records['alpha::case']['status'], 'passed')
        self.assertGreater(records['alpha::case']['seconds'], 0)

    def test_exact_names_failures_and_per_name_metrics_are_recorded(self):
        timings = self.root / 'timings.json'
        names = ['alpha::a', 'alpha::ab', 'beta::bad', 'beta::ignored']
        body = selection_script(names,
            "time.sleep(.02)\n"
            "if name == 'beta::bad':\n"
            "    print('test ' + name + ' ... FAILED', flush=True)\n"
            "    continue")
        binary = self.root / 'test-binary'
        write_executable(binary, body)
        import io
        step, _, output = self.runner.run_dynamic_suite(
            [str(self.launcher), '--unit=fixture', '-p', 'MemoryMax=9G', '--', str(binary)],
            self.root, io.StringIO(), dict(os.environ), {}, self.runner.TestBudget(2, 24), (),
            self.memory_costs, (), timings)
        self.assertEqual(step['exit'], 1)
        self.assertEqual(self.runner.FAILED.findall(output), ['beta::bad'])
        records = json.loads(timings.read_text())
        self.assertEqual(sorted(records), names)
        self.assertEqual(records['beta::bad']['status'], 'failed')
        self.assertGreater(records['alpha::a']['seconds'], .019)
        self.assertGreater(records['alpha::a']['cpu_seconds'], 0)

    def test_a_failure_is_in_the_log_while_other_tests_run(self):
        names = ['timeout_reexec::bad', 'guarded::bad', 'ordinary::waits']
        binary = self.root / 'test-binary'
        write_executable(binary, selection_script(names,
            "if name != 'ordinary::waits':\n"
            "    print('reason of ' + name + '\\ntest ' + name + ' ... FAILED', flush=True)\n"
            "    sys.exit(101)\n"
            "deadline = time.monotonic() + 10\n"
            "while (root / 'log').read_text().count('reason of ') < 2:\n"
            "    assert time.monotonic() < deadline, 'the log has no failure yet'\n"
            "    time.sleep(.01)"))
        with open(self.root / 'log', 'w') as log:
            step, _, _ = self.runner.run_dynamic_suite(
                [str(self.launcher), '--unit=fixture', '-p', 'MemoryMax=9G', '--', str(binary)],
                self.root, log, dict(os.environ), {}, self.runner.TestBudget(2, 24),
                ('guarded::bad',), self.memory_costs)
        text = (self.root / 'log').read_text()
        self.assertEqual(sorted(item['exit'] for item in step['batches_detail']), [0, 101, 101])
        for name in names[:2]:
            self.assertEqual(text.count(f'tests: {name}\n'), 1)
            self.assertEqual(text.count(f'reason of {name}\n'), 1)
        self.assertIn('test ordinary::waits ... ok', text)

    def test_guarded_batches_hold_one_name_so_a_lane_never_waits_on_permits_for_many(self):
        guarded = [f'guarded::{index}' for index in range(6)]
        names = guarded + ['ordinary::a', 'ordinary::b']
        body = (
            "import pathlib, sys\n"
            "root = pathlib.Path(__file__).parent\n"
            "if '--list' in sys.argv:\n"
            "    print('\\n'.join(name + ': test' for name in " + repr(names) + "))\n"
            "    sys.exit(0)\n"
            "selected = sys.argv[sys.argv.index('--exact') + 1:]\n"
            "with (root / 'launches').open('a') as log:\n"
            "    log.write(','.join(selected) + '\\n')\n"
            "for name in selected:\n"
            "    print('test ' + name + ' ... ok', flush=True)\n")
        step, _, _ = self.run_suite(body, costs={name: .5 for name in guarded},
                                    guards=guarded, budget=self.runner.TestBudget(4, 24))
        self.assertEqual(step['exit'], 0)
        lines = (self.root / 'launches').read_text().splitlines()
        guarded_launches = [line for line in lines if line.startswith('guarded::')]
        self.assertEqual(len(guarded_launches), len(guarded))
        for line in guarded_launches:
            self.assertEqual(len(line.split(',')), 1, f'lane held several guarded names: {line}')

    def test_batches_are_large_enough_to_avoid_a_launch_per_few_tests(self):
        names = [f'bulk::case{index:02d}' for index in range(60)]
        body = (
            "import pathlib, sys\n"
            "root = pathlib.Path(__file__).parent\n"
            "if '--list' in sys.argv:\n"
            "    print('\\n'.join(name + ': test' for name in " + repr(names) + "))\n"
            "    sys.exit(0)\n"
            "selected = sys.argv[sys.argv.index('--exact') + 1:]\n"
            "with (root / 'launches').open('a') as log:\n"
            "    log.write(','.join(selected) + '\\n')\n"
            "for name in selected:\n"
            "    print('test ' + name + ' ... ok', flush=True)\n")
        step, _, _ = self.run_suite(body, costs={name: 1.0 for name in names},
                                    budget=self.runner.TestBudget(4, 24))
        self.assertEqual(step['exit'], 0)
        lines = (self.root / 'launches').read_text().splitlines()
        self.assertLessEqual(len(lines), 2, f'{len(lines)} launches for 60 one-second tests')
        self.assertGreaterEqual(max(len(line.split(',')) for line in lines), 30)

    def run_grouped_suite(self, body, costs, grouped):
        """Run through a launcher that, like systemd-run, forwards only --setenv names."""
        import io
        launcher = self.root / 'filtering-systemd-run'
        write_executable(launcher,
            "import os, subprocess, sys\n"
            "args = sys.argv[1:]\n"
            "names = [arg.split('=', 1)[1] for arg in args[:args.index('--')]\n"
            "         if arg.startswith('--setenv=')]\n"
            "env = {name: os.environ[name] for name in names if name in os.environ}\n"
            "sys.exit(subprocess.call(args[args.index('--') + 1:], env=env))\n")
        binary = self.root / 'test-binary'
        write_executable(binary, body)
        return self.runner.run_dynamic_suite(
            [str(launcher), '--unit=fixture', '-p', 'MemoryMax=9G', '--setenv=PATH', '--',
             str(binary)],
            self.root, io.StringIO(), dict(os.environ), costs, self.runner.TestBudget(2, 24), (),
            self.memory_costs, (), None, grouped)

    def test_verified_grouped_families_reach_each_batch_environment(self):
        names = ['fam::a']
        body = selection_script(names,
            "(root / 'grouped-env').write_text(os.environ.get("
            "'WOW_SIM_GROUPED_FIXTURE_FAMILIES', '<unset>'))")
        body = "import os\n" + body
        step, _, _ = self.run_grouped_suite(body, {}, ('fam',))
        self.assertEqual(step['exit'], 0)
        self.assertEqual((self.root / 'grouped-env').read_text(), 'fam')

    def test_verified_grouped_family_shares_one_process_despite_per_name_costs(self):
        shared = [f'fam::case{index}' for index in range(12)]
        loose = ['loose::a', 'loose::b']
        names = shared + loose
        body = (
            "import pathlib, sys\n"
            "root = pathlib.Path(__file__).parent\n"
            "if '--list' in sys.argv:\n"
            "    print('\\n'.join(name + ': test' for name in " + repr(names) + "))\n"
            "    sys.exit(0)\n"
            "selected = sys.argv[sys.argv.index('--exact') + 1:]\n"
            "with (root / 'launches').open('a') as log:\n"
            "    log.write(','.join(selected) + '\\n')\n"
            "for name in selected:\n"
            "    print('test ' + name + ' ... ok', flush=True)\n")
        # Every saved cost includes a fixture build and exceeds the isolation threshold.
        step, _, _ = self.run_grouped_suite(body, {name: 9.0 for name in names}, ('fam',))
        self.assertEqual(step['exit'], 0)
        launches = [sorted(line.split(','))
                    for line in (self.root / 'launches').read_text().splitlines()]
        self.assertIn(sorted(shared), launches)
        self.assertIn(['loose::a'], launches)
        self.assertIn(['loose::b'], launches)
        self.assertEqual(len(launches), 3)

    def test_tail_steps_run_concurrently_with_integration(self):
        tail_binary = self.root / 'tail-binary'
        write_executable(tail_binary,
            "import os, pathlib, sys, time\n"
            "root = pathlib.Path(__file__).parent\n"
            "(root / 'tail-cpus').write_text(repr(sorted(os.sched_getaffinity(0))))\n"
            "deadline = time.monotonic() + 5\n"
            "while not (root / 'integration-started').exists():\n"
            "    assert time.monotonic() < deadline, 'tail started after integration'\n"
            "    time.sleep(.01)\n"
            "(root / 'tail-ran').touch()\n"
            "print('test tail::one ... ok')\n")
        names = ['ordinary::a']
        body = "import subprocess\n" + selection_script(names,
            "child_mask = subprocess.check_output([sys.executable, '-c',\n"
            "    'import os; print(sorted(os.sched_getaffinity(0)))'], text=True)\n"
            "(root / 'child-cpus').write_text(child_mask)\n"
            "(root / 'integration-started').touch()\n"
            "deadline = time.monotonic() + 5\n"
            "while not (root / 'tail-ran').exists():\n"
            "    assert time.monotonic() < deadline, 'tail did not overlap integration'\n"
            "    time.sleep(.01)")
        tail = [self.tail_plan(tail_binary)]
        step, tail_steps, _ = self.run_suite(body, tail=tail)
        self.assertEqual(step['exit'], 0)
        self.assertEqual(tail_steps['lib'][0]['exit'], 0)
        self.assertGreater(step['tail_threads'], 0)
        child_cpus = set(json.loads((self.root / 'child-cpus').read_text()))
        tail_cpus = set(json.loads((self.root / 'tail-cpus').read_text()))
        self.assertEqual(len(child_cpus), 1)
        self.assertEqual(len(tail_cpus), 1)
        self.assertFalse(child_cpus & tail_cpus, 'reexec child competes with tail CPU')

    def test_tail_worker_preserves_planned_thread_cap(self):
        binary = self.root / 'bounded-tail'
        write_executable(binary, "import os, pathlib\n"
            "pathlib.Path(__file__).with_name('tail-threads').write_text(os.environ['RUST_TEST_THREADS'])\n")
        body = selection_script(['ordinary::a'], 'pass')
        step, results, _ = self.run_suite(body, budget=self.runner.TestBudget(16, 24),
                                         tail=[self.tail_plan(binary, threads=3)])
        self.assertEqual(step['exit'], 0)
        self.assertEqual(results['lib'][0]['exit'], 0)
        self.assertEqual((self.root / 'tail-threads').read_text(), '3')

    def test_tail_admission_reserves_memory_until_tail_exits(self):
        names = ['ordinary::a', 'ordinary::b']
        tail_binary = self.root / 'memory-tail'
        write_executable(tail_binary, "import pathlib, time\n"
            "root = pathlib.Path(__file__).parent\n"
            "with (root / 'spans').open('a') as f: f.write(f'{time.monotonic()} 9\\n')\n"
            "(root / 'tail-started').touch()\n"
            "deadline = time.monotonic() + 10\n"
            "while not list(root.glob('done-*')):\n"
            "    assert time.monotonic() < deadline\n"
            "    time.sleep(.01)\n"
            "with (root / 'spans').open('a') as f: f.write(f'{time.monotonic()} -9\\n')\n")
        body = selection_script(names,
            "deadline = time.monotonic() + 10\n"
            "while not (root / 'tail-started').exists():\n"
            "    assert time.monotonic() < deadline\n"
            "    time.sleep(.01)\n"
            "with (root / 'spans').open('a') as f: f.write(f'{time.monotonic()} 6\\n')\n"
            "time.sleep(.5)\n"
            "with (root / 'spans').open('a') as f: f.write(f'{time.monotonic()} -6\\n')\n"
            "(root / ('done-' + name)).touch()")
        tail = [self.tail_plan(tail_binary)]
        peaks = {'peak_bytes': {name: 4 * 1024 ** 3 for name in names}, 'headroom_percent': 50}
        step, tail_steps, _ = self.run_suite(body, budget=self.runner.TestBudget(4, 16),
                                            tail=tail, memory_costs=peaks)
        self.assertEqual(step['exit'], 0)
        self.assertEqual(tail_steps['lib'][0]['exit'], 0)
        events = sorted((float(at), int(delta)) for at, delta in
                        (line.split() for line in (self.root / 'spans').read_text().splitlines()))
        active = peak = 0
        for _, delta in events:
            active += delta
            peak = max(peak, active)
        self.assertEqual(peak, 15, 'tail plus integration exceeded the 16 GiB budget')


def write_executable(path, body):
    path.write_text(f"#!{sys.executable}\n" + body)
    path.chmod(0o755)


def wait_for(path, process):
    deadline = time.monotonic() + 5
    while not path.exists():
        if process.poll() is not None:
            raise AssertionError(
                f"Worker exited before {path.name}: {process.communicate()}"
            )
        if time.monotonic() >= deadline:
            raise AssertionError(f"Timed out waiting for {path.name}")
        time.sleep(0.01)


class CertifiedSuiteTests(unittest.TestCase):
    @staticmethod
    def stop_worker(process):
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
        process.communicate(timeout=5)

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.home = Path(self.temp.name)
        self.bin = self.home / 'bin'
        self.bin.mkdir()
        self.repo = self.home / 'Projects/wow/wow-ui-sim'
        self.repo.mkdir(parents=True)
        tools = self.repo / 'tools'
        tools.mkdir()
        (tools / 'integration-costs.json').write_text('{}')
        (tools / 'grouped-fixture-families.json').write_text('{"families": []}')
        (tools / 'integration-timeout-tests.json').write_text('[]')
        (tools / 'integration-memory-peaks.json').write_text(
            '{"peak_bytes": {"fixture": 1}, "headroom_percent": 0}')
        self.slot = self.home / '.cache/wow-ui-sim-targets/slot-3'
        self.slot.mkdir(parents=True)
        capacity = self.home / '.worktrees/logs/capacity.sh'
        capacity.parent.mkdir(parents=True)
        write_executable(capacity, "print('agents | ADD: available')\n")
        cvars = self.home / '.local/share/wow-sim/cvars.json'
        cvars.parent.mkdir(parents=True)
        cvars.write_text('{}')
        self.env = dict(os.environ, HOME=str(self.home),
                        PATH=f"{self.bin}{os.pathsep}{os.environ['PATH']}",
                        GIT_CONFIG_NOSYSTEM='1')
        def git(*args):
            return subprocess.run(['git', *args], cwd=self.repo, env=self.env,
                                  check=True, capture_output=True, text=True).stdout.strip()
        git('init', '-q')
        git('config', 'user.name', 'Test')
        git('config', 'user.email', 'test@example.invalid')
        (self.repo / 'source').write_text('frozen source\n')
        (self.repo / 'Cargo.toml').write_text(
            '[package]\nname = "wow-ui-sim"\n[lib]\nname = "wow_ui_sim"\ntest = false\n'
            '[workspace]\nmembers = [".", "crates/wow-ui-sim-core", "crates/sim-gui"]\n')
        core = self.repo / 'crates/wow-ui-sim-core'
        core.mkdir(parents=True)
        (core / 'Cargo.toml').write_text('[package]\nname = "wow-ui-sim-core"\n[lib]\nname = "wow_ui_sim_core"\n')
        gui = self.repo / 'crates/sim-gui'
        gui.mkdir(parents=True)
        (gui / 'Cargo.toml').write_text('[package]\nname = "sim-gui"\n[lib]\nname = "sim_gui"\n')
        shards = self.repo / 'tests/shards'
        shards.mkdir(parents=True)
        (shards / 's00.rs').write_text('')
        git('add', '-A')
        git('commit', '-qm', 'fixture')
        self.sha = git('rev-parse', 'HEAD')
        git('remote', 'add', 'origin', str(self.repo))
        write_executable(self.bin / 'cargo',
                         "import sys\nsys.exit('unexpected cargo invocation')\n")
        write_executable(self.bin / 'systemctl', "print('LoadState=not-found')\n")
        self.write_launcher("import json, os, pathlib, sys\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "(root / 'slot-argv.json').write_text(json.dumps(sys.argv[1:]))\n"
                         "print('guard rejected: owner mismatch', file=sys.stderr)\n"
                         "sys.exit(1)\n",
                         status="sys.exit('unknown unit ' + sys.argv[-1])")

    def write_launcher(self, body, status="print('SubState=exited\\nResult=success')"):
        """A slot-build.py that runs body to launch a build and answers --status with status."""
        write_executable(self.bin / 'slot-build.py',
                         f"import sys\nif '--status' in sys.argv:\n    {status}\n    sys.exit()\n{body}")

    def load_runner(self):
        spec = importlib.util.spec_from_file_location('full_suite', RUNNER)
        runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(runner)
        return runner

    def write_layout(self, root, manifests):
        for member, text in manifests.items():
            path = root / member / 'Cargo.toml' if member else root / 'Cargo.toml'
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
        return root

    def test_planner_selects_test_enabled_simulator_library_for_both_layouts(self):
        runner = self.load_runner()
        pre_split = self.write_layout(self.home / 'pre-split', {
            '': '[package]\nname = "wow-ui-sim"\n[workspace]\nmembers = ["."]\n'})
        self.assertEqual(runner.simulator_library_targets(pre_split), ('wow_ui_sim', ['wow_ui_sim']))
        split = self.write_layout(self.home / 'split', {
            '': '[package]\nname = "wow-ui-sim"\n[lib]\nname = "wow_ui_sim"\ntest = false\n'
                '[workspace]\nmembers = [".", "crates/wow-ui-sim-core", "crates/sim-gui"]\n',
            'crates/wow-ui-sim-core': '[package]\nname = "wow-ui-sim-core"\n[lib]\nname = "wow_ui_sim_core"\n',
            'crates/sim-gui': '[package]\nname = "sim-gui"\n[lib]\nname = "sim_gui"\n'})
        library, names = runner.simulator_library_targets(split)
        self.assertEqual(library, 'wow_ui_sim_core')
        self.assertEqual(set(names), {'wow_ui_sim', 'wow_ui_sim_core'})

    def test_optional_suite_rejects_split_receipt_missing_core_library(self):
        runner = self.load_runner()
        library, simulator_names = runner.simulator_library_targets(self.repo)
        def artifact(name, kind, executable, test=True, target_test=True):
            return {'executable': executable, 'profile': {'test': test},
                    'target': {'name': name, 'kind': [kind], 'test': target_test}}
        receipt = {'reported_artifacts': [
            artifact('integration_00', 'test', '/integration'),
            artifact('wow_ui_sim', 'lib', '/facade', target_test=False)]}
        with self.assertRaisesRegex(ValueError, 'certified test artifact missing or ambiguous'):
            runner.test_artifact(receipt, library, 'lib')
        self.assertEqual(runner.additional_test_targets(receipt, simulator_names), [])

    def test_integration_targets_must_match_the_shard_files(self):
        runner = self.load_runner()
        def receipt(*names):
            return {'reported_artifacts': [
                {'executable': f'/{name}', 'profile': {'test': True}, 'target': {'name': name, 'kind': ['test']}}
                for name in names]}
        shards = self.repo / 'tests/shards'
        (shards / 's01.rs').write_text('')
        both = receipt('integration_01', 'integration_00', 'enum_diff_coverage')
        self.assertEqual(runner.require_integration_targets(both, self.repo), ['integration_00', 'integration_01'])
        for names in (['integration_00'], ['integration_00', 'integration_01', 'integration_02'], []):
            with self.assertRaisesRegex(ValueError, 'differ from tests/shards'):
                runner.require_integration_targets(receipt(*names), self.repo)
        for shard in shards.iterdir():
            shard.unlink()
        with self.assertRaisesRegex(ValueError, 'differ from tests/shards'):
            runner.require_integration_targets(receipt(), self.repo)

    def test_optional_suite_includes_other_certified_test_targets(self):
        runner = self.load_runner()
        library, simulator_names = runner.simulator_library_targets(self.repo)
        def artifact(name, kind, executable='/binary', test=True, target_test=True):
            return {'executable': executable, 'profile': {'test': test},
                    'target': {'name': name, 'kind': [kind], 'test': target_test}}
        receipt = {'reported_artifacts': [artifact('integration_00', 'test', '/integration'),
                   artifact('wow_ui_sim_core', 'lib', '/core'),
                   artifact('wow_ui_sim', 'lib', '/facade', target_test=False),
                   artifact('sim_gui', 'lib', '/gui'),
                   artifact('enum_diff_coverage', 'test', '/enum'),
                   artifact('wow-sim', 'bin', '/wow-sim'),
                   artifact('dependency', 'lib', '/dependency', test=False)]}
        self.assertEqual(library, 'wow_ui_sim_core')
        self.assertEqual(runner.test_artifact(receipt, library, 'lib'), '/core')
        self.assertEqual(runner.additional_test_targets(receipt, simulator_names),
                         [('lib:sim_gui', 'sim_gui', 'lib'),
                          ('test:enum_diff_coverage', 'enum_diff_coverage', 'test'),
                          ('bin:wow-sim', 'wow-sim', 'bin')])

    def test_ptr_icu_selector_finds_the_one_library_with_the_tests(self):
        spec = importlib.util.spec_from_file_location(
            'run_ptr_icu_tests', RUNNER.parent.parent / '.github/scripts/run_ptr_icu_tests.py')
        selector = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(selector)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            def write_log(layout, names):
                executables = {name: root / layout / name for name in names}
                for executable in executables.values():
                    executable.parent.mkdir(parents=True, exist_ok=True)
                    executable.write_text('')
                build_log = root / layout / 'build.jsonl'
                records = [{'reason': 'compiler-artifact', 'target': {'name': name, 'kind': ['lib'],
                                                                        'test': not (layout == 'split' and name == 'wow_ui_sim')},
                            'profile': {'test': True}, 'executable': str(executable)}
                           for name, executable in executables.items()]
                build_log.write_text('\n'.join(json.dumps(record) for record in records) + '\n')
                return build_log, executables
            split_log, split = write_log('split', ('wow_ui_sim', 'wow_ui_sim_core', 'sim_system', 'sim_gui'))
            self.assertEqual(selector.read_test_binaries(split_log),
                             {name: split[name].resolve() for name in ('wow_ui_sim_core', 'sim_system')})
            system = split['sim_system'].resolve()
            with patch.object(selector, 'list_tests', lambda path, _: 'a: test' if path == system else ''):
                self.assertEqual(selector.find_tests(selector.read_test_binaries(split_log), 'a'), (system, 'a: test'))
            with patch.object(selector, 'list_tests', lambda *_: ''), self.assertRaises(RuntimeError):
                selector.find_tests(selector.read_test_binaries(split_log), 'a')

    def test_optional_feature_is_forwarded_to_build(self):
        process = subprocess.run(
            [sys.executable, str(RUNNER), 'run', self.sha, '--profile', 'ptr',
             '--target-dir', str(self.slot), '--optional'],
            env=self.env, capture_output=True, text=True, timeout=10,
        )
        self.assertNotEqual(process.returncode, 0)
        argv = json.loads((self.home / 'slot-argv.json').read_text())
        self.assertIn('sound,gui,casc,client-ptr', argv)
        self.assertIn('optional-tests', argv)
        self.assertEqual(argv[argv.index('optional-tests') - 1], '--features')

    def test_prefork_feature_reaches_only_the_builds_with_that_target(self):
        for profile, expected in (('retail', True), ('mists', True), ('ptr', False)):
            subprocess.run([sys.executable, str(RUNNER), 'run', self.sha, '--profile', profile,
                            '--target-dir', str(self.slot)],
                           env=self.env, capture_output=True, text=True, timeout=10)
            argv = json.loads((self.home / 'slot-argv.json').read_text())
            self.assertEqual('prefork-full-ui' in argv, expected, profile)

    def status_output(self, ref=None):
        command = [sys.executable, str(RUNNER), 'status']
        if ref:
            command.append(ref)
        return subprocess.run(command, env=self.env, capture_output=True,
                              text=True, check=True).stdout

    def status_record(self, sha, name, status, phase, timestamp, mtime):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True, exist_ok=True)
        record = {'sha': sha, 'profile': 'ptr', 'status': status,
                  'finished': timestamp, 'steps': {phase: {'status': status}}}
        path = results / name
        path.write_text(json.dumps(record))
        os.utime(path, (mtime, mtime))

    def test_status_newer_failure_and_different_canonical(self):
        old = 'a' * 40
        self.status_record(old, f'{old}-ptr.json', 'PASSED', 'lib', 'old-time', 100)
        self.status_record(self.sha, f'{self.sha}-ptr-attempt-200.json',
                           'FAILED', 'build', 'new-time', 200)
        output = self.status_output()
        self.assertIn('"status": "FAILED"', output)
        self.assertIn('"phase": "build"', output)
        self.assertIn('"finished": "new-time"', output)
        self.assertIn(old, output)
        self.assertIn('"status": "PASSED"', output)
        self.assertNotIn('no result yet', output)

    def test_status_failed_attempt_only_with_and_without_ref(self):
        self.status_record(self.sha, f'{self.sha}-ptr-attempt-200.json',
                           'FAILED', 'build', 'new-time', 200)
        for ref in (None, self.sha):
            with self.subTest(ref=ref):
                output = self.status_output(ref)
                self.assertIn('"status": "FAILED"', output)
                self.assertIn('"phase": "build"', output)
                self.assertIn('"finished": "new-time"', output)
                self.assertNotIn('no result yet', output)

    def test_status_canonical_only(self):
        self.status_record(self.sha, f'{self.sha}-ptr.json',
                           'PASSED', 'lib', 'old-time', 100)
        for ref in (None, self.sha):
            with self.subTest(ref=ref):
                output = self.status_output(ref)
                self.assertIn('"status": "PASSED"', output)
                self.assertIn('"finished": "old-time"', output)
                self.assertNotIn('no result yet', output)

    def test_status_failed_rerun_shows_same_sha_canonical(self):
        self.status_record(self.sha, f'{self.sha}-ptr.json', 'PASSED', 'lib', 'old-time', 100)
        self.status_record(self.sha, f'{self.sha}-ptr-attempt-200.json',
                           'FAILED', 'build', 'new-time', 200)
        for ref in (None, self.sha):
            with self.subTest(ref=ref):
                output = self.status_output(ref)
                self.assertIn('"status": "FAILED"', output)
                self.assertIn('"phase": "build"', output)
                self.assertIn('"status": "PASSED"', output)
                self.assertIn('"finished": "old-time"', output)

    def latest_attempt(self):
        results = self.home / "Projects/wow/full-suite-results"
        return max(results.glob(f"{self.sha}-ptr-attempt-*.json"), key=lambda p: p.stat().st_mtime_ns)

    def test_failed_launcher_with_unknown_unit_retains_owner(self):
        self.write_launcher("import json, os, pathlib, sys\n"
                            "(pathlib.Path(os.environ['HOME']) / 'slot-argv.json').write_text(json.dumps(sys.argv[1:]))\n"
                            "sys.exit(1)\n", status="sys.exit('unreadable state')")
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                  '--profile', 'ptr', '--target-dir', str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0)
        self.assertTrue((self.slot / '.owner').exists())
        argv = json.loads((self.home / 'slot-argv.json').read_text())
        unit = argv[argv.index('--unit') + 1]
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertIn(f'slot 3 retained: unit {unit}', record['error'])

    def test_failed_test_launcher_with_unknown_unit_retains_owner(self):
        self.write_launcher("import json, os, pathlib, sys\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
                         "p = root / '.cache/wow-ui-sim-targets/slot-3/receipts' / (unit + '.json')\n"
                         "p.parent.mkdir(exist_ok=True)\n"
                         "p.write_text(json.dumps({'result': 'success', 'returncode': 0, 'reported_artifacts': [{'executable': '/unused', 'profile': {'test': True}, 'target': {'name': 'integration_00', 'kind': ['test']}}, {'filenames': ['/lib/libwow_ui_sim_dylib.so'], 'target': {'name': 'wow_ui_sim_dylib', 'kind': ['dylib']}}]}))\n")
        write_executable(self.bin / 'systemd-run', "import sys\nsys.exit(1)\n")
        write_executable(self.bin / 'systemctl',
                         "import sys\n"
                         "sys.exit(1) if 'full-suite-test-' in ' '.join(sys.argv) else print('ActiveState=inactive\\nResult=success')\n")
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                  '--profile', 'ptr', '--target-dir', str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0)
        self.assertTrue((self.slot / '.owner').exists())
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertIn('slot 3 retained: unit full-suite-test-', record['error'])

    def test_failed_launcher_with_running_build_retains_owner(self):
        self.write_launcher("import sys\nsys.exit(1)\n", status="print('SubState=running\\nResult=success')")
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                  '--profile', 'ptr', '--target-dir', str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0, process.stderr)
        self.assertIn('still runs', json.loads(self.latest_attempt().read_text())['error'])
        self.assertTrue((self.slot / '.owner').exists())

    def run_with_real_launcher(self, worker):
        """The real launcher functions start worker, which gets the path of its receipt, and report its state."""
        launcher = RUNNER.parent.parent / 'scripts/slot-build.py'
        write_executable(self.bin / 'slot-build.py',
                         "import importlib.util, sys\n"
                         f"sys.path.insert(0, {str(launcher.parent)!r})\n"
                         f"spec = importlib.util.spec_from_file_location('slot_build', {str(launcher)!r})\n"
                         "module = importlib.util.module_from_spec(spec)\n"
                         "spec.loader.exec_module(module)\n"
                         "if '--status' in sys.argv: sys.exit(module.main(sys.argv[1:]))\n"
                         "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
                         "slot = module.TARGET_ROOT / 'slot-3'\n"
                         f"module.launch_unit(slot, unit, [sys.executable, '-c', {worker!r}, str(slot / 'receipts' / (unit + '.json'))])\n")
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                  '--profile', 'ptr', '--target-dir', str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=20)
        self.assertNotEqual(process.returncode, 0)
        return json.loads(self.latest_attempt().read_text())

    def test_build_that_ends_after_the_launcher_is_awaited(self):
        record = self.run_with_real_launcher(
            "import json, pathlib, sys, time\ntime.sleep(2)\n"
            "pathlib.Path(sys.argv[1]).write_text(json.dumps({'result': 'late-receipt', 'returncode': 0}))")
        self.assertIn('late-receipt', record['error'])

    def test_build_that_fails_after_the_launcher_is_reported(self):
        record = self.run_with_real_launcher("import sys, time\ntime.sleep(2)\nsys.exit(3)")
        self.assertIn('slot-build unit failed: exit-code', record['error'])
        self.assertEqual(record['steps']['integration']['status'], 'not_run')
        self.assertFalse((self.slot / '.owner').exists())

    def test_guard_failure_receipt_contains_all_phase_records(self):
        write_executable(self.bin / 'systemctl', "print('LoadState=not-found')\n")
        subprocess.run([sys.executable, str(RUNNER), 'run', self.sha, '--profile', 'ptr',
                        '--target-dir', str(self.slot)], env=self.env, capture_output=True, text=True, timeout=10)
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['steps']['build']['status'], 'FAILED')
        self.assertEqual(record['steps']['integration']['status'], 'not_run')
        self.assertEqual(record['steps']['prefork']['status'], 'not_applicable')
        self.assertEqual(record['steps']['lib']['status'], 'not_run')
        self.assertEqual(record['failures'], {'integration': [], 'lib': []})

    def test_failed_master_run_preserves_baseline_and_linked_passed_result(self):
        write_executable(self.bin / 'systemctl', "print('LoadState=not-found')\n")
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True)
        prior = results / ('a' * 40 + '-ptr.json')
        content = json.dumps({'sha': 'a' * 40, 'profile': 'ptr', 'status': 'PASSED', 'failures': {'integration': ['old']}})
        prior.write_text(content)
        (results / 'master-latest-ptr.json').symlink_to(prior.name)
        subprocess.run([sys.executable, str(RUNNER), 'run', 'master', '--profile', 'ptr',
                        '--target-dir', str(self.slot)], env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(prior.read_text(), content)
        self.assertEqual((results / 'master-latest-ptr.json').read_text(), content)
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['status'], 'FAILED')

    def test_failed_same_sha_rerun_preserves_pass_and_records_attempt(self):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True)
        prior = results / f'{self.sha}-ptr.json'
        content = json.dumps({'sha': self.sha, 'profile': 'ptr', 'status': 'PASSED', 'failures': {}})
        prior.write_text(content)
        previous_log = results / f'{self.sha}-ptr.log'
        previous_log.write_text('passed log\n')
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha, '--profile', 'ptr',
                                  '--target-dir', str(self.slot)], env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0, process.stderr)
        self.assertEqual(prior.read_text(), content)
        self.assertEqual(previous_log.read_text(), 'passed log\n')
        attempts = list(results.glob(f'{self.sha}-ptr-attempt-*.json'))
        self.assertEqual(len(attempts), 1)
        self.assertEqual(json.loads(attempts[0].read_text())['status'], 'FAILED')

    def test_build_log_io_failure_checks_unit_before_releasing_owner(self):
        self.write_launcher("print('launched')\n",
                            status="import os; sys.exit('unreadable state') if os.environ.get('UNKNOWN_UNIT') "
                                   "else print('SubState=exited\\nResult=success')")
        script = self.home / 'inject.py'
        script.write_text('''import builtins, importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
original = builtins.open
class Log:
    def __init__(self, stream): self.stream, self.failed = stream, False
    def __enter__(self): return self
    def __exit__(self, *args): return self.stream.__exit__(*args)
    def write(self, value):
        if sys.argv[4] == "write" and value.startswith("===== build:") and not self.failed:
            self.failed = True
            raise OSError("injected write failure")
        return self.stream.write(value)
    def flush(self):
        if sys.argv[4] == "flush" and not self.failed:
            self.failed = True
            raise OSError("injected flush failure")
        return self.stream.flush()
def injected(path, *args, **kwargs):
    stream = original(path, *args, **kwargs)
    return Log(stream) if str(path).endswith(".log") else stream
builtins.open = injected
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        for failure in ('write', 'flush'):
            with self.subTest(failure=failure):
                process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot), failure],
                                         env=self.env, capture_output=True, text=True, timeout=10)
                self.assertNotEqual(process.returncode, 0, process.stderr)
                self.assertFalse((self.slot / '.owner').exists())
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot), 'write'],
                                 env=dict(self.env, UNKNOWN_UNIT='1'), capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0)
        self.assertTrue((self.slot / '.owner').exists())
        record = json.loads(self.latest_attempt().read_text())
        self.assertIn('state unknown', record['error'])

    def test_log_open_and_close_failures_record_receipts(self):
        script = self.home / 'log-boundaries.py'
        script.write_text('''import builtins, importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
original = builtins.open
class Log:
    def __init__(self, stream): self.stream = stream
    def __enter__(self): return self.stream
    def __exit__(self, *args):
        self.stream.close()
        raise OSError("injected log close failure")
def injected(path, *args, **kwargs):
    if str(path).endswith(".log"):
        if sys.argv[4] == "open": raise OSError("injected log open failure")
        return Log(original(path, *args, **kwargs))
    return original(path, *args, **kwargs)
builtins.open = injected
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        for failure in ('open', 'close'):
            with self.subTest(failure=failure):
                process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot), failure],
                                         env=self.env, capture_output=True, text=True, timeout=10)
                record = json.loads(self.latest_attempt().read_text())
                self.assertEqual(record['status'], 'FAILED')
                self.assertIn(f'injected log {failure} failure', json.dumps(record))
                self.assertFalse((self.slot / '.owner').exists())

    def run_commit_point_fixture(self, fault):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True, exist_ok=True)
        canonical = results / f'{self.sha}-ptr.json'
        baseline = results / 'master-latest-ptr.json'
        canonical.write_bytes(json.dumps({'sha': self.sha, 'status': 'PASSED', 'failures': {}}).encode())
        baseline.write_bytes(b'{"status":"PASSED","failures":{"integration":["prior"]}}\n')
        if fault == 'baseline-read':
            baseline.write_bytes(b'{malformed')
        before = canonical.read_bytes(), baseline.read_bytes()
        script = self.home / 'commit-point-fault.py'
        script.write_text('''import importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
runner.build = lambda *args: {"reported_artifacts": [{"executable": "/unused", "profile": {"test": True}, "target": {"name": name, "kind": [kind]}} for name, kind in [("integration_00", "test"), ("wow_ui_sim_core", "lib")]] + [{"filenames": ["/lib/libwow_ui_sim_dylib.so"], "target": {"name": "wow_ui_sim_dylib", "kind": ["dylib"]}}]}
runner.run_step = lambda *args: ({"exit": 0}, "")
runner.confirm_terminated = lambda *args: None
original = runner.Path.replace
def injected(path, target):
    fault = sys.argv[4]
    if fault == "baseline-write" and target.name == "master-latest-ptr.json":
        raise OSError("injected baseline promotion failure")
    if fault == "canonical-write" and target.name == sys.argv[2] + "-ptr.json":
        raise OSError("injected canonical promotion failure")
    return original(path, target)
runner.Path.replace = injected
sys.exit(runner.run("master", 1, sys.argv[3], "ptr"))
''')
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot), fault],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        attempts = list(results.glob(f'{self.sha}-ptr-attempt-*.json'))
        return process, canonical, baseline, before, attempts

    def test_guard_rejection_exits_nonzero_with_failed_attempt(self):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True)
        (results / f'{self.sha}-ptr.json').write_text(json.dumps({'status': 'PASSED', 'failures': {}}))
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha, '--profile', 'ptr',
                                  '--target-dir', str(self.slot)], env=self.env, capture_output=True, text=True, timeout=10)
        attempts = list(results.glob(f'{self.sha}-ptr-attempt-*.json'))
        self.assertEqual(len(attempts), 1, process.stderr)
        self.assertEqual(json.loads(attempts[0].read_text())['status'], 'FAILED')
        self.assertNotEqual(process.returncode, 0)

    def test_baseline_promotion_failure_preserves_both_prior_results(self):
        process, canonical, baseline, before, attempts = self.run_commit_point_fixture('baseline-write')
        self.assertNotEqual(process.returncode, 0)
        self.assertEqual(canonical.read_bytes(), before[0])
        self.assertEqual(baseline.read_bytes(), before[1])
        self.assertEqual(len(attempts), 1)
        self.assertEqual(json.loads(attempts[0].read_text())['status'], 'FAILED')

    def test_malformed_baseline_after_claim_records_failed_attempt(self):
        process, canonical, baseline, before, attempts = self.run_commit_point_fixture('baseline-read')
        self.assertNotEqual(process.returncode, 0)
        self.assertEqual(len(attempts), 1, process.stderr)
        self.assertEqual(json.loads(attempts[0].read_text())['status'], 'FAILED')

    def test_canonical_promotion_failure_records_failed_attempt(self):
        process, canonical, baseline, before, attempts = self.run_commit_point_fixture('canonical-write')
        self.assertNotEqual(process.returncode, 0)
        self.assertEqual(canonical.read_bytes(), before[0])
        self.assertEqual(baseline.read_bytes(), before[1])
        self.assertEqual(len(attempts), 1, process.stderr)
        self.assertEqual(json.loads(attempts[0].read_text())['status'], 'FAILED')

    def test_release_failure_preserves_previous_pass(self):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True)
        canonical = results / f'{self.sha}-ptr.json'
        passed = json.dumps({'sha': self.sha, 'profile': 'ptr', 'status': 'PASSED', 'failures': {}})
        canonical.write_text(passed)
        script = self.home / 'release-failure.py'
        script.write_text('''import importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
runner.build = lambda *args: {"reported_artifacts": [{"executable": "/unused", "profile": {"test": True}, "target": {"name": name, "kind": [kind]}} for name, kind in [("integration_00", "test"), ("wow_ui_sim_core", "lib")]] + [{"filenames": ["/lib/libwow_ui_sim_dylib.so"], "target": {"name": "wow_ui_sim_dylib", "kind": ["dylib"]}}]}
runner.run_step = lambda *args: ({"exit": 0}, "")
runner.confirm_terminated = lambda *args: None
def fail(*args): raise OSError("injected release failure")
runner.release_slot = fail
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(canonical.read_text(), passed, process.stderr)
        attempts = list(results.glob(f'{self.sha}-ptr-attempt-*.json'))
        self.assertEqual(len(attempts), 1)
        record = json.loads(attempts[0].read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertIn('injected release failure', record['error'])
        self.assertTrue((self.slot / '.owner').exists())

    def test_persistent_log_failure_records_receipt(self):
        script = self.home / 'persistent-log.py'
        script.write_text('''import builtins, importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
original = builtins.open
class Log:
    def __init__(self, stream): self.stream = stream
    def __enter__(self): return self
    def __exit__(self, *args): return self.stream.__exit__(*args)
    def write(self, value): raise OSError("persistent log failure")
    def flush(self): return self.stream.flush()
def injected(path, *args, **kwargs):
    stream = original(path, *args, **kwargs)
    return Log(stream) if str(path).endswith(".log") else stream
builtins.open = injected
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertIn('persistent log failure', record['error'])
        self.assertIn('persistent log failure', record['log_error'])
        self.assertFalse((self.slot / '.owner').exists())

    def test_persistent_log_failure_exits_nonzero_with_failed_attempt(self):
        script = self.home / 'persistent-log.py'
        script.write_text('''import builtins, importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
original = builtins.open
class Log:
    def __init__(self, stream): self.stream = stream
    def __enter__(self): return self
    def __exit__(self, *args): return self.stream.__exit__(*args)
    def write(self, value): raise OSError("persistent log failure")
    def flush(self): return self.stream.flush()
def injected(path, *args, **kwargs):
    stream = original(path, *args, **kwargs)
    return Log(stream) if str(path).endswith(".log") else stream
builtins.open = injected
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0, process.stderr)
        results = self.home / 'Projects/wow/full-suite-results'
        self.assertFalse((results / f'{self.sha}-ptr.json').exists())
        attempts = list(results.glob(f'{self.sha}-ptr-attempt-*.json'))
        self.assertEqual(len(attempts), 1)
        record = json.loads(attempts[0].read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertIn('persistent log failure', record['error'])
        self.assertIn('persistent log failure', record['log_error'])
        self.assertFalse((self.slot / '.owner').exists())

    def test_cvar_log_failure_does_not_mask_unknown_unit(self):
        self.write_launcher("import json, os, pathlib, sys\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
                         "p = root / '.cache/wow-ui-sim-targets/slot-3/receipts' / (unit + '.json')\n"
                         "p.parent.mkdir(exist_ok=True)\n"
                         "p.write_text(json.dumps({'result': 'success', 'returncode': 0, 'reported_artifacts': [{'executable': '/unused', 'profile': {'test': True}, 'target': {'name': 'integration_00', 'kind': ['test']}}, {'filenames': ['/lib/libwow_ui_sim_dylib.so'], 'target': {'name': 'wow_ui_sim_dylib', 'kind': ['dylib']}}]}))\n")
        write_executable(self.bin / 'systemd-run', "import sys\nsys.exit(1)\n")
        write_executable(self.bin / 'systemctl',
                         "import sys\nsys.exit(1) if 'full-suite-test-' in ' '.join(sys.argv) else print('ActiveState=inactive\\nResult=success')\n")
        script = self.home / 'cvar-log.py'
        script.write_text('''import builtins, importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
original = builtins.open
class Log:
    def __init__(self, stream): self.stream = stream
    def __enter__(self): return self
    def __exit__(self, *args): return self.stream.__exit__(*args)
    def write(self, value):
        if value.startswith("cvar-after"): raise OSError("cvar log failure")
        return self.stream.write(value)
    def flush(self): return self.stream.flush()
def injected(path, *args, **kwargs):
    stream = original(path, *args, **kwargs)
    return Log(stream) if str(path).endswith(".log") else stream
builtins.open = injected
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0)
        self.assertTrue((self.slot / '.owner').exists())
        record = json.loads(self.latest_attempt().read_text())
        self.assertIn('state unknown', record['error'])
        self.assertIn('cvar log failure', record['cleanup_error'])

    def test_receipt_failure_retains_owner(self):
        script = self.home / 'receipt-failure.py'
        script.write_text('''import importlib.util, sys
spec = importlib.util.spec_from_file_location("runner", sys.argv[1])
runner = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runner)
def fail(*args): raise OSError("receipt write failure")
runner.write_result = fail
sys.exit(runner.run(sys.argv[2], 1, sys.argv[3], "ptr"))
''')
        process = subprocess.run([sys.executable, str(script), str(RUNNER), self.sha, str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0)
        self.assertIn('receipt write failure', process.stderr)
        self.assertTrue((self.slot / '.owner').exists())

    def test_guard_rejection_records_failure_without_running_tests(self):
        result = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                 '--profile', 'ptr', '--target-dir', str(self.slot)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        receipt = json.loads(self.latest_attempt().read_text())
        self.assertIn('FAILED', json.dumps(receipt).upper())
        self.assertIn('guard', json.dumps(receipt).lower())
        self.assertFalse(any(step.get('exit') == 0 for step in receipt['steps'].values()))
        argv = json.loads((self.home / 'slot-argv.json').read_text())
        self.assertIn('--owner', argv)
        self.assertEqual(argv[argv.index('--slot') + 1], '3')
        self.assertIn('sound,gui,casc,client-ptr', argv)
        self.assertEqual(argv[argv.index('--') + 1:argv.index('--') + 8],
                         ['cargo', 'test', '--no-run', '--all-targets', '--locked',
                          '--offline', '--message-format=json'])
        worktree = Path(argv[argv.index('--worktree') + 1])
        self.assertEqual(subprocess.check_output(['git', '-C', str(worktree), 'rev-parse', 'HEAD'],
                                                 env=self.env, text=True).strip(), self.sha)
        self.assertEqual((worktree / 'source').read_text(), 'frozen source\n')
        self.assertEqual(subprocess.check_output(['git', '-C', str(worktree), 'status', '--porcelain'],
                                                 env=self.env, text=True), '')
        self.assertFalse((self.slot / '.owner').exists())
        released = self.home / f'.local/state/wow-ui-sim/handoff/full-suite/{self.sha[:12]}-ptr/slot-3.owner.released'
        self.assertEqual(released.read_text(), f'full-suite {self.sha[:12]} ptr')
        again = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                '--profile', 'ptr', '--target-dir', str(self.slot)],
                               env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(again.returncode, 0, again.stderr)
        second = json.loads((self.home / 'slot-argv.json').read_text())
        self.assertEqual(second[second.index('--worktree') + 1], str(worktree))

    def test_cli_budget_reaches_native_tests_and_private_slice(self):
        binary = self.slot / 'budget-test'
        write_executable(binary,
            "import os, sys\n"
            "if '--list' in sys.argv:\n"
            "    print('budget::case: test')\n"
            "    sys.exit(0)\n"
            "if os.environ.get('WOW_SIM_TIMEOUT_CHILD_SLOTS') != '2': sys.exit('incorrect configured permit count')\n"
            "print('test budget::case ... ok')\n")
        self.write_launcher("import json, os, pathlib, sys\n"
            "slot = pathlib.Path(os.environ['HOME']) / '.cache/wow-ui-sim-targets/slot-3'\n"
            "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
            "receipt = slot / 'receipts' / (unit + '.json')\n"
            "receipt.parent.mkdir(exist_ok=True)\n"
            "records = [{'executable': str(slot / 'budget-test'), 'profile': {'test': True}, "
            "'target': {'name': name, 'kind': [kind]}} for name, kind in [('integration_00', 'test'), ('wow_ui_sim_core', 'lib')]]\n"
            "records.append({'filenames': [str(slot / 'libwow_ui_sim_dylib.so')], 'target': {'name': 'wow_ui_sim_dylib', 'kind': ['dylib']}})\n"
            "receipt.write_text(json.dumps({'result': 'success', 'returncode': 0, 'reported_artifacts': records}))\n")
        write_executable(self.bin / 'systemctl',
            "import json, os, pathlib, sys\n"
            "with (pathlib.Path(os.environ['HOME']) / 'control-argv').open('a') as log: log.write(json.dumps(sys.argv[1:]) + '\\n')\n"
            "print('ActiveState=inactive\\nResult=success\\nCPUUsageNSec=0\\nMemoryPeak=0')\n")
        write_executable(self.bin / 'systemd-run',
            "import subprocess, sys\nsys.exit(subprocess.call(sys.argv[sys.argv.index('--') + 1:]))\n")
        process = subprocess.run(
            [sys.executable, str(RUNNER), 'run', self.sha, '--profile', 'ptr', '--target-dir', str(self.slot),
             '--test-cpus', '4', '--test-mem-gib', '12'],
            env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(process.returncode, 0, process.stdout + process.stderr)
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['test_budget'], {'cpus': 4, 'mem_gib': 12,
            'integration_shards': 4, 'timeout_child_slots': 2})
        controls = [json.loads(line) for line in (self.home / 'control-argv').read_text().splitlines()]
        settings = next(args for args in controls if 'set-property' in args)
        self.assertIn('CPUQuota=400%', settings)
        self.assertIn('MemoryMax=12G', settings)
        self.assertIn('MemorySwapMax=0', settings)
        self.assertTrue(record['test_slice'].startswith('agents-fullsuite-'))
        self.assertIn(['--user', 'stop', record['test_slice']], controls)

    def test_wow_sim_bin_target_fits_the_measured_thread_budget(self):
        for name in ('integration-tests', 'lib-tests', 'wow-sim-tests'):
            write_executable(self.slot / name,
                "import os, pathlib, sys\n"
                "if '--list' in sys.argv:\n"
                "    print('sample::case: test')\n"
                "    sys.exit(0)\n"
                "name = pathlib.Path(__file__).name\n"
                "threads = int(os.environ['RUST_TEST_THREADS'])\n"
                "(pathlib.Path(os.environ['HOME']) / (name + '-threads')).write_text(str(threads))\n"
                "if name == 'wow-sim-tests' and threads > 3: sys.exit('full-UI bin tests exceed the 9G budget')\n"
                "print('test sample::case ... ok')\n")
        self.write_launcher("import json, os, pathlib, sys\n"
            "slot = pathlib.Path(os.environ['HOME']) / '.cache/wow-ui-sim-targets/slot-3'\n"
            "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
            "receipt = slot / 'receipts' / (unit + '.json')\n"
            "receipt.parent.mkdir(exist_ok=True)\n"
            "records = [{'executable': str(slot / binary), 'profile': {'test': True}, "
            "'target': {'name': name, 'kind': [kind]}} for name, kind, binary in "
            "[('integration_00', 'test', 'integration-tests'), ('wow_ui_sim_core', 'lib', 'lib-tests'), ('wow-sim', 'bin', 'wow-sim-tests')]]\n"
            "records.append({'filenames': [str(slot / 'libwow_ui_sim_dylib.so')], 'target': {'name': 'wow_ui_sim_dylib', 'kind': ['dylib']}})\n"
            "receipt.write_text(json.dumps({'result': 'success', 'returncode': 0, 'reported_artifacts': records}))\n")
        write_executable(self.bin / 'systemctl', "print('ActiveState=inactive\\nResult=success')\n")
        write_executable(self.bin / 'systemd-run',
            "import subprocess, sys\nsys.exit(subprocess.call(sys.argv[sys.argv.index('--') + 1:]))\n")
        process = subprocess.run(
            [sys.executable, str(RUNNER), 'run', self.sha, '--profile', 'ptr', '--target-dir', str(self.slot)],
            env=dict(self.env, FULL_SUITE_JOBS='16'), capture_output=True, text=True, timeout=10)
        self.assertEqual(process.returncode, 0, process.stdout + process.stderr)
        self.assertEqual((self.home / 'wow-sim-tests-threads').read_text(), '3')
        self.assertEqual((self.home / 'lib-tests-threads').read_text(), '16')

    def test_result_waits_for_certified_build_and_test_execution(self):
        test_binary = self.slot / 'integration-test'
        write_executable(test_binary,
                         "import os, pathlib, sys, time\n"
                         "if '--list' in sys.argv:\n"
                         "    print('sample::case: test')\n"
                         "    sys.exit(0)\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "(root / 'test-started').touch()\n"
                         "(root / 'test-ld-path').write_text(os.environ.get('LD_LIBRARY_PATH', ''))\n"
                         "with (root / 'test-thread-counts').open('a') as log: log.write(os.environ['RUST_TEST_THREADS'] + '\\n')\n"
                         "while not (root / 'test-release').exists(): time.sleep(.01)\n"
                         "print('test sample::case ... ok')\n")
        self.write_launcher("import json, os, pathlib, sys, time\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "argv = sys.argv[1:]\n"
                         "(root / 'slot-argv.json').write_text(json.dumps(argv))\n"
                         "(root / 'build-started').touch()\n"
                         "while not (root / 'build-release').exists(): time.sleep(.01)\n"
                         "slot = root / '.cache/wow-ui-sim-targets/slot-3'\n"
                         "unit = argv[argv.index('--unit') + 1]\n"
                         "receipt = slot / 'receipts' / (unit + '.json')\n"
                         "receipt.parent.mkdir(exist_ok=True)\n"
                         "records = [{'executable': str(slot / 'integration-test'), "
                         "'target': {'name': n, 'kind': [k]}, 'profile': {'test': True}} "
                         "for n, k in [('integration_00', 'test'), ('wow_ui_sim_core', 'lib'), ('enum_diff_coverage', 'test')]]\n"
                         "records.append({'filenames': [str(slot / 'debug/libwow_ui_sim_dylib.so')], "
                         "'target': {'name': 'wow_ui_sim_dylib', 'kind': ['dylib']}, 'profile': {'test': False}})\n"
                         "receipt.write_text(json.dumps({'result': 'success', 'returncode': 0, "
                         "'reported_artifacts': records}))\n")
        write_executable(self.bin / 'systemctl',
                         "print('ActiveState=inactive\\nSubState=exited\\nResult=success')\n")
        write_executable(self.bin / 'systemd-run',
                         "import json, os, pathlib, subprocess, sys\n"
                         "(pathlib.Path(os.environ['HOME']) / 'test-unit.json').write_text(json.dumps(sys.argv[1:]))\n"
                         "sys.exit(subprocess.call(sys.argv[sys.argv.index('--') + 1:]))\n")
        process = subprocess.Popen([sys.executable, str(RUNNER), 'run', self.sha,
                                    '--profile', 'ptr', '--target-dir', str(self.slot)],
                                   env=self.env, stdout=subprocess.PIPE,
                                   stderr=subprocess.PIPE, text=True, start_new_session=True)
        self.addCleanup(self.stop_worker, process)
        receipt = self.home / f'Projects/wow/full-suite-results/{self.sha}-ptr.json'
        wait_for(self.home / 'build-started', process)
        self.assertFalse(receipt.exists())
        (self.home / 'build-release').touch()
        wait_for(self.home / 'test-started', process)
        self.assertFalse(receipt.exists())
        (self.home / 'test-release').touch()
        stdout, stderr = process.communicate(timeout=10)
        self.assertEqual(process.returncode, 0, stderr)
        self.assertTrue(receipt.exists())
        self.assertEqual(json.loads(receipt.read_text())['status'], 'PASSED')
        self.assertEqual(json.loads(receipt.read_text())['steps']['test:enum_diff_coverage']['exit'], 0)
        log = Path(json.loads(receipt.read_text())['log']).read_text()
        self.assertIn('cvar-before', log)
        self.assertIn('cvar-after', log)
        self.assertEqual((self.home / '.local/share/wow-sim/cvars.json').read_text(), '{}')
        unit = json.loads((self.home / 'test-unit.json').read_text())
        self.assertIn('MemoryMax=9G', unit)
        self.assertIn('MemorySwapMax=0', unit)
        argv = json.loads((self.home / 'slot-argv.json').read_text())
        worktree = Path(argv[argv.index('--worktree') + 1])
        mount = self.home / '.cache/wow-ui-sim-srcmount/slot-3'
        self.assertIn(f'BindPaths={worktree}:{mount}', unit)
        self.assertIn(f'--working-directory={mount}', unit)
        self.assertEqual((self.home / 'test-ld-path').read_text(), str(self.slot / 'debug'))
        self.assertEqual((self.home / 'test-thread-counts').read_text().splitlines(),
                         ['1',
                          self.env.get('FULL_SUITE_JOBS', '16'),
                          self.env.get('FULL_SUITE_JOBS', '16')])
        self.assertTrue(all(step.get('exit', 0) == 0
                            for step in json.loads(receipt.read_text())['steps'].values()))
        argv = json.loads((self.home / 'slot-argv.json').read_text())
        worktree = Path(argv[argv.index('--worktree') + 1])
        self.assertEqual((worktree / 'source').read_bytes(), b'frozen source\n')
        self.assertEqual(subprocess.check_output(['git', '-C', str(worktree), 'rev-parse', 'HEAD'],
                                                 env=self.env, text=True).strip(), self.sha)

    def test_test_failures_preserve_phase_records_and_continue(self):
        binary = self.slot / 'test-binary'
        write_executable(binary,
                         "import sys\n"
                         "if '--list' in sys.argv:\n"
                         "    print('sample::fails: test')\n"
                         "    sys.exit(0)\n"
                         "print('test sample::fails ... FAILED')\n"
                         "sys.exit(7)\n")
        self.write_launcher("import json, os, pathlib, sys\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "slot = root / '.cache/wow-ui-sim-targets/slot-3'\n"
                         "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
                         "receipt = slot / 'receipts' / (unit + '.json')\n"
                         "receipt.parent.mkdir(exist_ok=True)\n"
                         "records = [{'executable': str(slot / 'test-binary'), 'profile': {'test': True}, "
                         "'target': {'name': n, 'kind': [k]}} for n, k in "
                         "[('integration_00', 'test'), ('wow_ui_sim_core', 'lib')]]\n"
                         "records.append({'filenames': [str(slot / 'libwow_ui_sim_dylib.so')], 'target': {'name': 'wow_ui_sim_dylib', 'kind': ['dylib']}})\n"
                         "receipt.write_text(json.dumps({'result': 'success', 'returncode': 0, 'reported_artifacts': records}))\n")
        write_executable(self.bin / 'systemctl', "print('ActiveState=inactive\\nSubState=exited\\nResult=success')\n")
        write_executable(self.bin / 'systemd-run',
                         "import subprocess, sys\nsys.exit(subprocess.call(sys.argv[sys.argv.index('--') + 1:]))\n")
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                  '--profile', 'ptr', '--target-dir', str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0, process.stderr)
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertEqual(record['steps']['integration']['exit'], 7)
        self.assertEqual(record['steps']['integration']['status'], 'FAILED')
        self.assertEqual(record['steps']['lib']['exit'], 7)
        self.assertEqual(record['steps']['lib']['status'], 'FAILED')
        self.assertEqual(record['steps']['prefork']['status'], 'not_applicable')
        self.assertEqual(record['failures'], {'integration': ['sample::fails'], 'lib': ['sample::fails']})
        self.assertIsNone(record['new_failures'])
        results = self.home / 'Projects/wow/full-suite-results'
        canonical = results / f'{self.sha}-ptr.json'
        passed = json.dumps({'sha': self.sha, 'profile': 'ptr', 'status': 'PASSED', 'failures': {}})
        canonical.write_text(passed)
        rerun = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                '--profile', 'ptr', '--target-dir', str(self.slot)],
                               env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(rerun.returncode, 0, rerun.stderr)
        self.assertEqual(canonical.read_text(), passed)
        attempts = [path for path in results.glob(f'{self.sha}-ptr-attempt-*.json')
                    if not path.name.endswith('-timings.json')]
        self.assertEqual(len(attempts), 2)
        self.assertEqual(json.loads(self.latest_attempt().read_text())['steps']['integration']['exit'], 7)

    def test_failed_certification_never_runs_test_binaries(self):
        self.write_launcher("import json, os, pathlib, sys\n"
                         "root = pathlib.Path(os.environ['HOME'])\n"
                         "unit = sys.argv[sys.argv.index('--unit') + 1]\n"
                         "receipt = root / '.cache/wow-ui-sim-targets/slot-3/receipts' / (unit + '.json')\n"
                         "receipt.parent.mkdir(exist_ok=True)\n"
                         "receipt.write_text(json.dumps({'result': 'stale-artifacts', 'returncode': 0, 'dep_info_errors': ['bad input']}))\n",
                         status="print('SubState=exited\\nResult=exit-code')")
        result = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                 '--profile', 'ptr', '--target-dir', str(self.slot)],
                                env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(result.returncode, 0, result.stderr)
        record = json.loads(self.latest_attempt().read_text())
        self.assertEqual(record['status'], 'FAILED')
        self.assertIn('bad input', record['error'])
        self.assertEqual(record['steps']['build']['status'], 'FAILED')
        self.assertEqual(record['steps']['integration']['status'], 'not_run')
        self.assertFalse((self.slot / '.owner').exists())

    def test_unknown_build_unit_state_retains_slot_and_fails(self):
        self.write_launcher("import json, os, pathlib, sys\n"
                         "(pathlib.Path(os.environ['HOME']) / 'slot-argv.json').write_text(json.dumps(sys.argv[1:]))\n",
                         status="sys.exit('unreadable state')")
        process = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                  '--profile', 'ptr', '--target-dir', str(self.slot)],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertNotEqual(process.returncode, 0)
        self.assertEqual((self.slot / '.owner').read_text(), f'full-suite {self.sha[:12]} ptr')
        argv = json.loads((self.home / 'slot-argv.json').read_text())
        unit = argv[argv.index('--unit') + 1]
        result = json.loads(self.latest_attempt().read_text())
        self.assertEqual(result['status'], 'FAILED')
        self.assertIn(f'slot 3 retained: unit {unit} state unknown', result['error'])

    def test_owned_slot_is_never_stolen(self):
        owner = self.slot / '.owner'
        owner.write_text('another owner')
        result = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                 '--target-dir', str(self.slot)], env=self.env,
                                capture_output=True, text=True, timeout=10)
        self.assertEqual(owner.read_text(), 'another owner')
        self.assertFalse((self.home / 'slot-argv.json').exists())
        self.assertIn('owner', (result.stdout + result.stderr).lower())

    def test_capacity_refusal_after_the_build_is_asked_again_until_the_limit(self):
        for refusals, granted in ((2, True), (1000, False)):
            with self.subTest(refusals=refusals):
                runner = self.load_runner()
                clock, calls = [0], []

                def require(*_):
                    calls.append(1)
                    if len(calls) <= refusals:
                        raise ValueError('capacity refused: busy')

                def sleep(seconds):
                    clock[0] += seconds

                log = io.StringIO()
                with patch.object(runner, 'require_capacity', require), \
                     patch.object(runner.time, 'monotonic', lambda: clock[0]), \
                     patch.object(runner.time, 'sleep', sleep):
                    if granted:
                        runner.wait_for_capacity(self.sha, 'ptr', log)
                        self.assertEqual(len(calls), 3)
                    else:
                        with self.assertRaisesRegex(ValueError, 'capacity refused'):
                            runner.wait_for_capacity(self.sha, 'ptr', log)
                        self.assertEqual(clock[0], 30 * 60)
                self.assertIn('waiting: capacity refused: busy', log.getvalue())

    def test_capacity_refusal_does_not_claim_slot(self):
        write_executable(self.home / '.worktrees/logs/capacity.sh',
                         "print('agents | HOLD: busy')\n")
        result = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha,
                                 '--target-dir', str(self.slot)], env=self.env,
                                capture_output=True, text=True, timeout=10)
        self.assertFalse((self.slot / '.owner').exists())
        self.assertFalse((self.home / 'slot-argv.json').exists())
        self.assertIn('HOLD: busy', result.stdout + result.stderr)

    def test_suite_lock_blocks_the_worker_before_checkout(self):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True)
        with (results / '.lock').open('w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            process = subprocess.Popen([sys.executable, str(RUNNER), 'run', self.sha,
                                        '--target-dir', str(self.slot)], env=self.env,
                                       stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                       text=True, start_new_session=True)
            self.addCleanup(self.stop_worker, process)
            time.sleep(.1)
            self.assertIsNone(process.poll())
            self.assertFalse((self.home / 'slot-argv.json').exists())
            self.assertFalse(list((self.home / '.worktrees').glob('wow-ui-sim-fullsuite-*')))
            fcntl.flock(lock, fcntl.LOCK_UN)
        process.communicate(timeout=10)

    def test_invalid_target_and_profile_are_rejected_before_launch(self):
        for options in (['--target-dir', str(self.slot.with_name('slot-4'))],
                        ['--target-dir', str(self.slot.with_name('slot-2'))],
                        ['--target-dir', str(self.slot), '--profile', 'unknown'],
                        ['--target-dir', str(self.slot), '--build-jobs', '0']):
            with self.subTest(options=options):
                result = subprocess.run([sys.executable, str(RUNNER), 'run', self.sha, *options],
                                        env=self.env, capture_output=True, text=True, timeout=10)
                self.assertNotEqual(result.returncode, 0)
                self.assertFalse((self.home / 'slot-argv.json').exists())

    def test_status_groups_profile_and_legacy_results(self):
        results = self.home / 'Projects/wow/full-suite-results'
        results.mkdir(parents=True)
        profile = {'sha': self.sha, 'profile': 'ptr', 'steps': {'lib': {'exit': 7}}}
        legacy = {'sha': self.sha, 'steps': {'lib': {'exit': 0}}}
        (results / f'{self.sha}-ptr.json').write_text(json.dumps(profile))
        (results / f'{self.sha}.json').write_text(json.dumps(legacy))
        process = subprocess.run([sys.executable, str(RUNNER), 'status', self.sha],
                                 env=self.env, capture_output=True, text=True, timeout=10)
        self.assertEqual(process.returncode, 0, process.stderr)
        output = json.loads(process.stdout)
        self.assertEqual(output['profiles']['ptr'], profile)
        self.assertIsNone(output['profiles']['retail'])
        self.assertEqual(output['legacy_retail'], legacy)

    def test_submit_sets_memory_limits(self):
        write_executable(self.bin / 'systemd-run',
                         "import json, os, pathlib, sys\n"
                         "(pathlib.Path(os.environ['HOME']) / 'unit.json').write_text(json.dumps(sys.argv[1:]))\n")
        result = subprocess.run([sys.executable, str(RUNNER), 'submit', self.sha,
                                 '--target-dir', str(self.slot)], env=self.env,
                                capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 0, result.stderr)
        argv = json.loads((self.home / 'unit.json').read_text())
        self.assertIn('MemoryMax=9G', argv)
        self.assertIn('MemorySwapMax=0', argv)


class CvarIsolationTests(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location('cvar_runner', RUNNER)
        self.runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.runner)
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.data = Path(self.tmp.name)
        self.source = self.data / 'wow-sim/cvars.json'
        self.source.parent.mkdir(parents=True)
        self.source.write_text('{"a": 1}')
        os.utime(self.source, ns=(1_000_000_000, 2_000_000_000))

    def run_suite_body(self, body):
        with open(os.devnull, 'w') as log:
            with self.runner.isolated_cvars({'XDG_DATA_HOME': str(self.data)}, log):
                body()

    def test_concurrent_read_that_only_moves_atime_passes(self):
        # atime older than mtime, so a plain read updates atime under relatime.
        before = self.source.stat()
        self.run_suite_body(lambda: self.source.read_bytes())
        self.assertGreater(self.source.stat().st_atime_ns, before.st_atime_ns)

    def test_content_change_still_fails(self):
        with self.assertRaisesRegex(ValueError, 'persisted CVar file changed'):
            self.run_suite_body(lambda: self.source.write_text('{"a": 2}'))

    def test_a_user_without_a_cvar_file_gets_an_empty_store(self):
        self.source.unlink()
        with open(os.devnull, 'w') as log:
            with self.runner.isolated_cvars({'XDG_DATA_HOME': str(self.data)}, log) as env:
                copy = Path(env['XDG_DATA_HOME']) / 'wow-sim/cvars.json'
                self.assertEqual(copy.read_text(), '{}')
        self.assertFalse(self.source.exists())

    def test_a_cvar_file_that_appears_during_the_suite_fails(self):
        self.source.unlink()
        with self.assertRaisesRegex(ValueError, 'persisted CVar file changed'):
            self.run_suite_body(lambda: self.source.write_text('{}'))


class SlotLeaseLockTests(unittest.TestCase):
    def setUp(self):
        spec = importlib.util.spec_from_file_location('lease_runner', RUNNER)
        self.runner = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.runner)
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.home = Path(self.temp.name)
        self.slot = self.home / '.cache/wow-ui-sim-targets/slot-3'
        self.slot.mkdir(parents=True)
        capacity = self.home / '.worktrees/logs/capacity.sh'
        capacity.parent.mkdir(parents=True)
        write_executable(capacity, "print('agents | ADD: available')\n")
        self.env = patch.dict(os.environ, {'HOME': str(self.home)})
        self.env.start()
        self.addCleanup(self.env.stop)

    def test_concurrent_release_and_reclaim_keeps_new_owner(self):
        sha_a = 'a' * 40
        sha_b = 'b' * 40
        owner_a = self.runner.claim_slot(self.slot, sha_a, 'ptr')
        owner_file = self.slot / '.owner'
        paused = threading.Event()
        resume = threading.Event()
        stale_thread = None
        original_read_text = Path.read_text

        def pause_stale_read(path, *args, **kwargs):
            content = original_read_text(path, *args, **kwargs)
            if (path == owner_file and threading.current_thread() is stale_thread
                    and not paused.is_set()):
                paused.set()
                if not resume.wait(5):
                    raise AssertionError('stale release was not resumed')
            return content

        outcomes = {}

        def release_stale():
            outcomes['stale'] = self.runner.release_slot(self.slot, sha_a, 'ptr', owner_a)

        def release_first():
            try:
                outcomes['first'] = self.runner.release_slot(self.slot, sha_a, 'ptr', owner_a)
            except Exception as error:
                outcomes['first_error'] = error

        def reclaim():
            deadline = time.monotonic() + 5
            while time.monotonic() < deadline:
                try:
                    current = owner_file.read_text()
                except FileNotFoundError:
                    current = None
                if current != owner_a:
                    break
                time.sleep(0.005)
            try:
                outcomes['claim'] = self.runner.claim_slot(self.slot, sha_b, 'ptr')
            except Exception as error:
                outcomes['claim_error'] = error

        stale_thread = threading.Thread(target=release_stale)
        with patch.object(Path, 'read_text', pause_stale_read):
            stale_thread.start()
            self.assertTrue(paused.wait(5), 'stale release did not read owner')
            first = threading.Thread(target=release_first)
            claim = threading.Thread(target=reclaim)
            first.start()
            claim.start()
            time.sleep(0.2)
            resume.set()
            stale_thread.join(5)
            first.join(5)
            claim.join(5)
        self.assertFalse(stale_thread.is_alive())
        self.assertFalse(first.is_alive())
        self.assertFalse(claim.is_alive())
        self.assertNotIn('claim_error', outcomes)
        owner_b = f'full-suite {sha_b[:12]} ptr'
        self.assertEqual(outcomes.get('claim'), owner_b)
        self.assertEqual(owner_file.read_text(), owner_b)
        released = (self.home / '.local/state/wow-ui-sim/handoff/full-suite' /
                    f'{sha_a[:12]}-ptr/slot-3.owner.released')
        self.assertEqual(released.read_text(), owner_a)


if __name__ == "__main__":
    unittest.main()
