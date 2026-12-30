#!/usr/bin/env python3
"""Launch an admitted Cargo build through a stable per-slot source mount."""
import argparse
from contextlib import contextmanager, ExitStack, redirect_stdout, suppress
import ctypes
import fcntl
import fnmatch
from functools import cache
import hashlib
import json
import os
import pickle
import re
import shutil
import math
import stat
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import tomllib

sys.path.insert(0, str(Path(__file__).resolve().parent))
import places  # noqa: E402


TARGET_ROOT = Path.home() / ".cache/wow-ui-sim-targets"
SOURCE_ROOT = Path.home() / ".cache/wow-ui-sim-srcmount"
# Slot 2 is retired (2026-10-27); slot 4 was restored on 2026-12-05 (user decision).
SLOTS = (0, 1, 3, 4)
# Rust Fastbuild, the default compiler of slot builds; --stock goes back (docs/remote-builds.md).
FASTBUILD_RUSTC = Path.home() / ".cache/wow-ui-sim-compilers/fastbuild-67c89af5/bin/sim-rustc"
CAPACITY = str(Path.home() / ".worktrees/logs/capacity.sh")
# A launched build records its lifetime, exit status and CPU here (no user systemd manager).
UNIT_STATE_SUFFIX = ".unit.json"
LIBRARY_SUFFIXES = {".rlib", ".rmeta", ".so", ".a", ".dll", ".dylib"}
# Cargo stdout/stderr is the warning-proof record; journald cannot preserve it.
OUTPUT_FILE_SETS_KEPT = 20
CARGO_STDOUT_SUFFIX = ".cargo.jsonl"
CARGO_STDERR_SUFFIX = ".cargo.stderr"
INCREMENTAL_STATE = ".incremental-state.json"
DEFAULT_INCREMENTAL_CAP_GIB = 6.0
INCREMENTAL_METADATA_TAIL = 1024 * 1024


class SupervisorLost(ValueError):
    """The supervisor exited without recording the child's exit or a start marker."""


class CargoLockBusy(ValueError):
    """Cargo holds a profile lock needed for cleanup."""


def check_owner(slot, owner):
    if (slot / ".owner").read_text() != owner:
        raise ValueError(f"slot owner mismatch: {slot / '.owner'}")


def validate_owner(owner):
    if not owner or not owner.strip():
        raise ValueError("slot owner must be nonempty and not whitespace-only")
    if "/" in owner or ".." in owner:
        raise ValueError(f"invalid slot owner {owner!r}: must not contain '/' or '..'")


@contextmanager
def slot_owner_lock(slot, *, nonblocking=False):
    flags = fcntl.LOCK_EX | (fcntl.LOCK_NB if nonblocking else 0)
    with open(slot / ".owner.lock", "a+b") as stream:
        fcntl.flock(stream, flags)
        try:
            yield
        finally:
            fcntl.flock(stream, fcntl.LOCK_UN)


def create_owner_file(target, owner):
    descriptor = os.open(target / ".owner", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(descriptor, "w") as stream:
        stream.write(owner)


def try_create_owner(target, owner):
    validate_owner(owner)
    target.mkdir(parents=True, exist_ok=True)
    try:
        with slot_owner_lock(target, nonblocking=True):
            create_owner_file(target, owner)
    except (BlockingIOError, FileExistsError):
        return False
    return True


def claim_slot(target, owner):
    """Claim an explicit slot, or reuse an existing claim for the same owner."""
    validate_owner(owner)
    target.mkdir(parents=True, exist_ok=True)
    with slot_owner_lock(target):
        claim = target / ".owner"
        try:
            existing = claim.read_text()
        except FileNotFoundError:
            create_owner_file(target, owner)
            return True
        if existing == owner:
            return False
    raise ValueError(f"slot owner mismatch: {claim}")


def claim_auto_slot(owner):
    validate_owner(owner)
    for slot in SLOTS:
        target = TARGET_ROOT / f"slot-{slot}"
        if try_create_owner(target, owner):
            return slot
    raise ValueError(f"no free slot in {SLOTS} for owner {owner}")


def release_lease(slot, owner, strict=False):
    return release_lease_with_report(slot, owner, strict)[0]


def release_lease_with_report(slot, owner, strict=False):
    validate_owner(owner)
    with slot_owner_lock(slot):
        try:
            check_owner(slot, owner)
        except (FileNotFoundError, ValueError):
            if strict:
                raise
            return False, {}
        try:
            with hold_cargo_locks(slot):
                report = wipe_incremental_locked(slot)
                (slot / ".owner").rename(slot / f".owner.released.{owner}")
        except CargoLockBusy as error:
            message = f"release deferred for {owner}; lease retained: {error}"
            if strict:
                raise CargoLockBusy(message) from error
            print(message, file=sys.stderr)
            return False, {}
    return True, report


def disk_inventory(slot):
    """Allocated bytes and mtimes, without following symlinks or double-counting links."""
    entries = {}
    for directory, children, files in os.walk(slot):
        for name in children + files:
            path = Path(directory) / name
            # A build or Git can remove a file during the listing.
            with suppress(FileNotFoundError):
                entries[path] = path.lstat()
    return entries


def cargo_v2_build_unit(path):
    """Key for Cargo 1.100's self-contained `build/<package>/<hash>/` unit directory.

    That directory holds the unit's fingerprint, out/ and run/ together, so it is
    removed as one unit.
    """
    if path.parent.parent.name != "build" or not re.fullmatch(r"[0-9a-f]{16}", path.name):
        return None
    return path.parents[2], path.parent.name, path.name


def is_cargo_v2_package_dir(path):
    """`build/<package>/` groups v2 units; deleting it would remove live siblings."""
    return (path.parent.name == "build" and path.is_dir() and not path.is_symlink()
            and any(cargo_v2_build_unit(child) for child in path.iterdir()))


def artifact_units(slot, entries):
    # Fingerprint package names can differ from bin/test names. Join aliases
    # only at the same hash; incremental's independent hashes remain separate.
    parents, members = {}, {}

    def root(key):
        parents.setdefault(key, key)
        if parents[key] != key:
            parents[key] = root(parents[key])
        return parents[key]

    def alias(base, name, artifact_hash):
        key = (base, name.replace("-", "_"), artifact_hash)
        return root(key)

    prefixes = ("test-integration-test-", "test-example-", "test-bench-",
                "test-lib-", "test-bin-", "run-build-script-", "build-script-",
                "example-", "lib-", "bin-")
    for path in entries:
        unit_dir = cargo_v2_build_unit(path)
        if unit_dir:
            members[path] = alias(*unit_dir)
            continue
        if is_cargo_v2_package_dir(path):
            continue
        if path.parent.name not in {".fingerprint", "deps", "build", "incremental"}:
            continue
        kind = path.parent.name
        match = re.fullmatch(r"(.+)-([a-z0-9]+)(?:\..*)?", path.name)
        if not match:
            continue
        name = match[1]
        library_output = path.suffixes and path.suffixes[0] in LIBRARY_SUFFIXES
        if kind == "deps" and library_output and name.startswith("lib"):
            name = name[3:]
        base = path.parent.parent
        key = alias(base, name, match[2])
        if kind == ".fingerprint" and not path.is_symlink():
            for marker in path.iterdir():
                marker_name = marker.name.removeprefix("dep-").removesuffix(".json")
                for prefix in prefixes:
                    if marker_name.startswith(prefix):
                        other = alias(base, marker_name[len(prefix):], match[2])
                        parents[root(other)] = root(key)
                        break
        members[path] = key
    units = {}
    for path, key in members.items():
        units.setdefault(root(key), []).append(path)
    return list(units.values())


def receipt_paths(receipt):
    paths = list(receipt.get("build_script_out_dirs", []))
    for record in receipt.get("reported_artifacts", []):
        paths.extend(name for name in
                     [record.get("executable"), *record.get("filenames", [])] if name)
    return paths


def client_profile(cargo):
    args = iter(cargo)
    for arg in args:
        if arg == "--":
            break
        if arg in ("--features", "-F"):
            value = next(args, "")
        elif arg.startswith("--features="):
            value = arg.partition("=")[2]
        else:
            continue
        for feature in re.split(r"[,\s]+", value):
            if feature.startswith(("client-", "retail-")):
                return feature
    return "client-retail"


def protected_receipt_paths(path, owner, master, profile):
    def read_summary():
        receipt = json.loads(path.read_text())
        if not receipt.get("finished_ns"):
            return None
        return [receipt.get("owner"), receipt.get("identity", {}).get("head"),
                client_profile(receipt.get("cargo", [])), receipt_paths(receipt)]

    summary = stat_cached("lane-receipt", path, read_summary)
    if not summary:
        return ()
    lane, head, client, outputs = summary
    if not lane and owner:
        # Older receipts recorded ownership only in the paired request.
        request = path.with_suffix(".request.json")
        if request.exists():
            lane = json.loads(request.read_text()).get("owner")
    if (owner and lane == owner) or (head == master and client == profile):
        if outputs is None:
            summary[3] = read_summary()[3]
        return summary[3]
    # Do not retain every finished lane's path list in memory and on disk.
    summary[3] = None
    return ()


def live_artifact_paths(slot):
    """Protect the current lane and pushed master for the last verified profile."""
    claim = slot / ".owner"
    owner = claim.read_text() if claim.exists() else None
    master = git(Path(__file__).resolve().parents[1], "rev-parse", "origin/master").decode().strip()
    verified = slot / ".verified-source-identity.json"
    profile = None
    paths = set()
    if verified.exists():
        baseline = json.loads(verified.read_text())
        profile = client_profile(baseline.get("cargo", []))
        if baseline.get("identity", {}).get("head") == master or (
                owner and baseline.get("owner") == owner):
            paths.update(receipt_paths(baseline))
    for path in (slot / "receipts").glob("*.json"):
        if path.name.endswith((".request.json", ".guard.json")):
            continue
        try:
            paths.update(protected_receipt_paths(path, owner, master, profile))
        except (FileNotFoundError, json.JSONDecodeError):
            continue
    return {Path(name) for name in paths}


def profile_lock_paths(slot):
    paths = set()
    for directory, children, files in os.walk(slot):
        if ".cargo-lock" in files or set(children) & {
                ".fingerprint", "deps", "build", "incremental"}:
            paths.add(Path(directory) / ".cargo-lock")
    return paths


@contextmanager
def hold_cargo_locks(slot):
    with ExitStack() as locks:
        for path in sorted(profile_lock_paths(slot)):
            stream = locks.enter_context(path.open("a+b"))
            try:
                fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as error:
                raise CargoLockBusy(f"slot build lock busy: {path}") from error
        yield


@contextmanager
def hold_pruning_locks(slot, owner, dry_run):
    if dry_run:
        yield
        return
    with slot_owner_lock(slot), hold_cargo_locks(slot):
        check_owner(slot, owner)
        yield


def receipt_artifact_identities(paths):
    identities = set()
    for path in paths:
        try:
            info = path.lstat()
        except FileNotFoundError:
            # A removed receipt output has no current inode to protect.
            continue
        identities.add((info.st_dev, info.st_ino))
    return identities


def prune_slot(slot, owner, cap_bytes, recent_hours=2, dry_run=False, now=None):
    with hold_pruning_locks(slot, owner, dry_run):
        return prune_locked_slot(slot, owner, cap_bytes, recent_hours, dry_run, now)


def superseded_unit_sessions(crate):
    sessions = sorted((path for path in crate.iterdir()
                       if path.is_dir() and path.name.startswith("s-")),
                      key=lambda path: (path.stat().st_mtime_ns, path.name))
    stale = []
    for session in sessions[:-1]:
        stale.append(session)
        lock = session.with_name(session.name + ".lock")
        if lock.exists():
            stale.append(lock)
    return stale


def superseded_sessions(slot):
    """Incremental session dirs that rustc will never read again.

    rustc loads only the newest session of each `incremental/<crate>-<hash>`
    directory; older ones (left by interrupted or failed compiles) are dead
    weight that reached ~70 GiB per slot on 2026-10-30.
    """
    return [path for crate in slot.glob("**/incremental/*") if crate.is_dir()
            for path in superseded_unit_sessions(crate)]


def remove_superseded_sessions(slot, dry_run):
    removed = []
    for path in superseded_sessions(slot):
        if not dry_run:
            if path.is_dir():
                shutil.rmtree(path)
            else:
                path.unlink()
        removed.append({"paths": [str(path)], "superseded_session": True})
        print(json.dumps(dict(removed[-1], dry_run=dry_run)), flush=True)
    return removed


def incremental_roots(slot):
    return sorted(path for path in slot.glob("**/incremental") if path.is_dir())


def incremental_units(slot):
    return sorted(path for root in incremental_roots(slot) for path in root.iterdir())


def cache_items(path):
    yield path
    for directory, children, files in os.walk(path):
        for name in children + files:
            yield Path(directory) / name


def allocated_bytes(paths):
    total, seen = 0, set()
    for path in paths:
        for item in cache_items(path):
            info = item.lstat()
            identity = (info.st_dev, info.st_ino)
            if identity not in seen:
                total += info.st_blocks * 512
                seen.add(identity)
    return total


def cache_metadata(path):
    digest, seen = hashlib.sha256(), set()
    newest, total = 0, 0
    for item in cache_items(path):
        info = item.lstat()
        identity = (info.st_dev, info.st_ino)
        record = [str(item.relative_to(path)), info.st_mtime_ns,
                  info.st_ctime_ns, info.st_size]
        digest.update(json.dumps(record).encode())
        newest = max(newest, info.st_mtime_ns)
        if identity not in seen:
            total += info.st_blocks * 512
            seen.add(identity)
    return {"bytes": total, "mtime_ns": newest, "signature": digest.hexdigest()}


def cache_crate(path):
    # `<crate>-<id>`, since rustc 1.102 also `<crate>-<id>-main`; a crate name has no hyphen.
    return path.name.partition("-")[0]


def cache_entry(slot, path, key=None):
    metadata = cache_metadata(path)
    return {"path": str(path.relative_to(slot)), "crate": cache_crate(path),
            "key": key, "signature": metadata["signature"],
            "mtime_ns": metadata["mtime_ns"]}


def state_entries(state):
    return {entry["path"]: entry for entry in state.get("touched", [])}


def read_incremental_state(slot):
    path = slot / INCREMENTAL_STATE
    return json.loads(path.read_text()) if path.exists() else {}


def write_incremental_state(slot, context, result, entries):
    ordered = sorted(entries, key=lambda entry: entry["path"])
    write_json(slot / INCREMENTAL_STATE, {"version": 2, "context": context,
                                           "result": result, "touched": ordered})


def new_incremental_report(cap_bytes):
    return {"cap_bytes": cap_bytes, "before_bytes": 0, "freed_bytes": 0,
            "remaining_bytes": 0, "over_cap_bytes": 0, "removed": []}


def remove_cache_unit(slot, path, reason, report):
    size = cache_metadata(path)["bytes"]
    report["removed"].append({"path": str(path.relative_to(slot)),
                              "reason": reason, "size_bytes": size})
    if path.is_dir():
        shutil.rmtree(path)
    else:
        path.unlink()


def finish_incremental_report(slot, report, before):
    remaining = allocated_bytes(incremental_roots(slot))
    report.update(before_bytes=before, freed_bytes=before - remaining,
                  remaining_bytes=remaining,
                  over_cap_bytes=max(0, remaining - report["cap_bytes"]))
    return report


def wipe_incremental_locked(slot, cap_bytes=0):
    roots = incremental_roots(slot)
    before = allocated_bytes(roots)
    report = new_incremental_report(cap_bytes)
    for root in roots:
        remove_cache_unit(slot, root, "release", report)
    (slot / INCREMENTAL_STATE).unlink(missing_ok=True)
    return finish_incremental_report(slot, report, before)


def prune_cache_sessions(slot, report):
    for unit in incremental_units(slot):
        if not unit.is_dir():
            continue
        for path in superseded_unit_sessions(unit):
            remove_cache_unit(slot, path, "superseded-session", report)


def remove_empty_cache_root(root):
    if not any(root.iterdir()):
        root.rmdir()


def enforce_incremental_cap(slot, cap_bytes, report):
    for root in incremental_roots(slot):
        remove_empty_cache_root(root)
    if allocated_bytes(incremental_roots(slot)) <= cap_bytes:
        return
    units = sorted(incremental_units(slot),
                   key=lambda path: (cache_metadata(path)["mtime_ns"], str(path)))
    for oldest in units:
        remove_cache_unit(slot, oldest, "cap", report)
        remove_empty_cache_root(oldest.parent)
        if allocated_bytes(incremental_roots(slot)) <= cap_bytes:
            break


def artifact_key(record):
    target = record.get("target", {})
    profile = record.get("profile", {})
    name = target.get("name", "").replace("-", "_")
    kinds = ",".join(sorted(target.get("kind", [])))
    profile_test = bool(profile.get("test", target.get("test", False)))
    target_test = bool(target.get("test", False))
    package = record.get("package_id", "")
    return f"{name}\0{kinds}\0{profile_test}\0{target_test}\0{package}"


def artifact_hashes(record):
    paths = [record.get("executable"), *record.get("filenames", [])]
    return {match.group() for path in paths if path
            for match in re.finditer(r"(?<![0-9a-f])[0-9a-f]{16}(?![0-9a-f])", path)}


def records_for_crate(records, crate):
    named = [record for record in records
             if record.get("target", {}).get("name", "").replace("-", "_") == crate]
    packages = {record.get("package_id", "") for record in named}
    return named if len(packages) == 1 else []


def metadata_cache_key(path, records):
    named = records_for_crate(records, cache_crate(path))
    if not named:
        return None
    sessions = sorted((item for item in path.iterdir()
                       if item.is_dir() and item.name.startswith("s-")),
                      key=lambda item: (item.stat().st_mtime_ns, item.name))
    if not sessions:
        return None
    metadata = sessions[-1] / "metadata.rmeta"
    if not metadata.is_file():
        return None
    # Rustc writes the crate-root artifact hash near the metadata tail.
    with metadata.open("rb") as stream:
        stream.seek(max(0, metadata.stat().st_size - INCREMENTAL_METADATA_TAIL))
        tail = stream.read()
    keys = {artifact_key(record) for record in named
            if any(value.encode() in tail for value in artifact_hashes(record))}
    return keys.pop() if len(keys) == 1 else None


def touched_cache_units(slot, previous, records):
    fresh = {artifact_key(record) for record in records if record.get("fresh") is True}
    previous = state_entries(previous)
    kept, changed = set(), set()
    for path in incremental_units(slot):
        if not path.is_dir():
            continue
        old = previous.get(str(path.relative_to(slot)))
        is_changed = old is None or old["signature"] != cache_metadata(path)["signature"]
        key = old.get("key") if old else None
        if is_changed:
            changed.add(path)
        if is_changed or key in fresh:
            kept.add(path)
    return kept, changed


def direct_cache_assignments(paths, records, assignments):
    candidates = {}
    for path in paths - assignments.keys():
        key = metadata_cache_key(path, records)
        if key is not None and key not in assignments.values():
            candidates.setdefault(key, []).append(path)
    return {matches[0]: key for key, matches in candidates.items() if len(matches) == 1}


def eliminate_cache_key(records, changed, assignments):
    for crate in {cache_crate(path) for path in changed}:
        named = records_for_crate(records, crate)
        if not named:
            continue
        paths = {path for path in changed if cache_crate(path) == crate}
        paths -= assignments.keys()
        keys = {artifact_key(record) for record in named if record.get("fresh") is False}
        keys -= set(assignments.values())
        if len(paths) == 1 and len(keys) == 1:
            assignments[next(iter(paths))] = next(iter(keys))
            return True
    return False


def assign_unambiguous_cache_keys(records, changed, assignments):
    while eliminate_cache_key(records, changed, assignments):
        pass
    assignments.update(direct_cache_assignments(changed, records, assignments))
    while eliminate_cache_key(records, changed, assignments):
        pass
    return assignments


def assign_cache_keys(slot, previous, records, kept, changed):
    previous = state_entries(previous)
    current = {artifact_key(record) for record in records}
    fresh = {artifact_key(record) for record in records if record.get("fresh") is True}
    assignments = {}
    for path in kept:
        old = previous.get(str(path.relative_to(slot)))
        key = old.get("key") if old else None
        if key in current and (path in changed or key in fresh):
            assignments[path] = key
    return assign_unambiguous_cache_keys(records, changed, assignments)


def remove_stale_cache_units(slot, kept, report):
    for path in incremental_units(slot):
        if path not in kept:
            remove_cache_unit(slot, path, "stale-hash", report)


def incremental_context(request):
    # Arguments after `--` go to the test executable and cannot change compilation.
    cargo = request["cargo"]
    build_args = cargo[:cargo.index("--")] if "--" in cargo else cargo
    return {"owner": request["owner"], "cargo": build_args,
            "worktree": str(Path(request["worktree"]).resolve())}


def clean_incremental_cache(slot, cap_bytes, keys):
    before = allocated_bytes(incremental_roots(slot))
    report = new_incremental_report(cap_bytes)
    remove_stale_cache_units(slot, keys, report)
    prune_cache_sessions(slot, report)
    enforce_incremental_cap(slot, cap_bytes, report)
    entries = [cache_entry(slot, path, keys[path]) for path in incremental_units(slot)]
    return entries, finish_incremental_report(slot, report, before)


def clean_existing_incremental(slot, context, cap_bytes, previous):
    matches = (previous.get("version") == 2
               and previous.get("context") == context
               and previous.get("result") == "success")
    if matches:
        keys = {slot / path: entry.get("key") for path, entry in state_entries(previous).items()}
        entries, report = clean_incremental_cache(slot, cap_bytes, keys)
    else:
        report = wipe_incremental_locked(slot, cap_bytes)
        entries = []
    write_incremental_state(slot, context, "building", entries)
    return {"context": context, "cap_bytes": cap_bytes,
            "touched": entries, "report": report}


def begin_incremental(request):
    if not request.get("incremental"):
        return None
    slot = Path(request["slot"])
    context = incremental_context(request)
    cap_bytes = request.get("incremental_cap_bytes",
                            int(DEFAULT_INCREMENTAL_CAP_GIB * 1024 ** 3))
    if cap_bytes <= 0:
        raise ValueError("incremental cap must be positive")
    with hold_pruning_locks(slot, request["owner"], False):
        previous = read_incremental_state(slot)
        return clean_existing_incremental(slot, context, cap_bytes, previous)


def update_receipt(path, fields):
    receipt = json.loads(Path(path).read_text())
    receipt.update(fields)
    write_json(Path(path), receipt)


def complete_incremental(request, begun, receipt_path):
    if begun is None:
        return None
    slot = Path(request["slot"])
    receipt = json.loads(Path(receipt_path).read_text())
    cap_bytes = begun["cap_bytes"]
    with hold_pruning_locks(slot, request["owner"], False):
        if receipt.get("result") == "success":
            records = receipt.get("reported_artifacts", [])
            kept, changed = touched_cache_units(slot, begun, records)
            keys = assign_cache_keys(slot, begun, records, kept, changed)
            entries, report = clean_incremental_cache(
                slot, cap_bytes, {path: keys.get(path) for path in kept})
            write_incremental_state(slot, begun["context"], "success", entries)
        else:
            report = wipe_incremental_locked(slot, cap_bytes)
    update_receipt(receipt_path, {"incremental_cleanup": {
        "before": begun["report"], "after": report}})
    return report


def prune_locked_slot(slot, owner, cap_bytes, recent_hours, dry_run, now):
    if cap_bytes <= 0 or not math.isfinite(cap_bytes):
        raise ValueError("slot cap must be positive and finite")
    if recent_hours < 0 or not math.isfinite(recent_hours):
        raise ValueError("recent hours must be nonnegative and finite")
    if not dry_run:
        check_owner(slot, owner)
    # Profile locks are held, so no rustc is writing a session right now.
    superseded = remove_superseded_sessions(slot, dry_run)
    entries = disk_inventory(slot)
    inodes = {(stat.st_dev, stat.st_ino): stat.st_blocks * 512
              for stat in entries.values()}
    total = sum(inodes.values())
    result = {"slot": str(slot), "dry_run": dry_run, "total_bytes": total,
              "remaining_bytes": total, "watermark_bytes": int(cap_bytes * .8),
              "removed": superseded, "over_cap_bytes": 0}
    if total <= cap_bytes:
        print(json.dumps(result), flush=True)
        return result
    now = time.time() if now is None else now
    protected = live_artifact_paths(slot)
    protected_inodes = receipt_artifact_identities(protected)
    cutoff = now - recent_hours * 3600
    candidates = []
    units = artifact_units(slot, entries)
    membership = {path: index for index, paths in enumerate(units) for path in paths}
    contents = [{} for _ in units]
    for path, info in entries.items():
        ancestor = path
        while ancestor != slot and ancestor not in membership:
            ancestor = ancestor.parent
        if ancestor in membership:
            contents[membership[ancestor]][path] = info
    for paths, covered in zip(units, contents):
        newest = max(stat.st_mtime for stat in covered.values())
        identities = {(stat.st_dev, stat.st_ino) for stat in covered.values()}
        if newest >= cutoff or protected.intersection(covered) or identities & protected_inodes:
            continue
        # Only count blocks that disappear: uplifted binaries can have hard links
        # outside the unit (or even outside this slot).
        links, metadata = {}, {}
        for info in covered.values():
            identity = (info.st_dev, info.st_ino)
            links[identity] = links.get(identity, 0) + 1
            metadata[identity] = info
        freed = sum(inodes[identity] for identity, count in links.items()
                    if count >= metadata[identity].st_nlink
                    or stat.S_ISDIR(metadata[identity].st_mode))
        # Stale incremental caches and binaries go first; fingerprint/build-only
        # units are small and dropping them cascades into rebuilds.
        bulky = any(path.parent.name in {"deps", "incremental"} or cargo_v2_build_unit(path)
                    for path in paths)
        candidates.append((not bulky, newest, sorted(paths), freed))
    for _, _, paths, freed in sorted(candidates):
        if result["remaining_bytes"] < result["watermark_bytes"]:
            break
        manifest = {"paths": [str(path) for path in paths], "size_bytes": freed}
        if not dry_run:
            check_owner(slot, owner)
            # Cargo profile locks remain held through the whole-unit deletion.
            for path in paths:
                if path.is_dir() and not path.is_symlink():
                    shutil.rmtree(path)
                else:
                    path.unlink(missing_ok=True)
        result["removed"].append(manifest)
        result["remaining_bytes"] -= freed
        print(json.dumps(dict(manifest, dry_run=dry_run)), flush=True)
    result["over_cap_bytes"] = max(0, result["remaining_bytes"] - int(cap_bytes))
    print(json.dumps(result), flush=True)
    return result


# Shared-host memory floor requested by world-of-osso after global OOM kills (2026-12-04);
# User 2026-12-05: each lane slot compiles with 3 Cargo jobs; scripts/places.py limits the builds (user 2026-12-06: lowered from 4 after memory-pressure peaks);
# the 9G per-build cgroup, this floor and capacity.sh SHED limits remain the hard protections.
LANE_CARGO_JOBS = "3"


def enables_optional_tests(cargo_args):
    """True when the cargo argv (before `--`) enables the optional-tests feature."""
    features, take_next = [], False
    for arg in cargo_args:
        if take_next:
            take_next = False
            features.append(arg)
        elif arg in ("--features", "-F"):
            take_next = True
        elif arg.startswith("--features="):
            features.append(arg.removeprefix("--features="))
        elif arg == "--all-features":
            return True
    return any(name == "optional-tests"
               for value in features for name in re.split(r"[,\s]+", value))


def with_lane_jobs(cargo):
    """Set -j before `--` to the lane job count.

    A lower caller request is always kept. Managed builds share one project
    memory cap (user decision 2026-12-13) instead of a 9G cgroup per build,
    so a lane under memory pressure must be able to serialize rustc.
    Unrestricted optional-tests builds still run at -j1: their --all-targets
    link exceeded the 9G cgroup at -j3 (2026-12-06; 16/47 oom-kills).
    """
    end = cargo.index("--") if "--" in cargo else len(cargo)
    kept, requested, skip = [], [], False
    for arg in cargo[:end]:
        if skip:
            skip = False
            requested.append(arg)
        elif arg in ("-j", "--jobs"):
            skip = True
        elif arg.startswith("--jobs=") or re.fullmatch(r"-j\d+", arg):
            requested.append(arg.removeprefix("--jobs=").removeprefix("-j"))
        else:
            kept.append(arg)
    if enables_optional_tests(kept) and kept[1:2] == ["test"] and "--no-default-features" not in kept:
        # Retail library and unrestricted optional tests hit the 9 GiB limit at -j3.
        targeted = any(arg.split("=", 1)[0] in ("--test", "--bin") for arg in kept)
        if "--lib" in kept or not targeted:
            requested = ["1"]
    jobs = min([int(LANE_CARGO_JOBS), *(int(n) for n in requested if n.isdigit())])
    return kept[:2] + ["-j", str(jobs)] + kept[2:] + cargo[end:]


def check_host_memory():
    if not places.enough_memory():
        raise ValueError(f"capacity refused: MemAvailable below {places.MIN_MEM_AVAILABLE_GIB} GiB")


def check_capacity(capacity_id):
    # Starvation floor: capacity.sh admits one slot build past the CPU cap while none is compiling.
    env = dict(os.environ, CAPACITY_ID=capacity_id,
               CAPACITY_GUARANTEE=f"{TARGET_ROOT}/slot-")
    env.pop("CAPACITY_PEEK", None)
    result = subprocess.run([CAPACITY], env=env, check=True,
                            capture_output=True, text=True)
    verdict = result.stdout.strip().rsplit("|", 1)[-1].strip()
    if verdict != "ADD" and not verdict.startswith("ADD:"):
        raise ValueError(f"capacity refused: {result.stdout.strip()}")


def source_mount(target):
    return SOURCE_ROOT / Path(target).name


def prepare_source_mount(mount):
    if mount.is_symlink():
        raise ValueError(f"source mount must be a directory, not a symlink: {mount}")
    mount.mkdir(parents=True, exist_ok=True)
    # Old host-side links are not part of the private bind mount.
    for child in mount.iterdir():
        if child.is_symlink() and not child.exists():
            child.unlink()


def build_argv(slot, worktree, cargo, incremental=False, rustc=None):
    target = TARGET_ROOT / f"slot-{slot}"
    # Keep a fixed path for Cargo fingerprints. The private namespace binds the worktree there.
    mount = source_mount(target)
    enabled = "1" if incremental else "0"
    return [
        "/usr/bin/bwrap", "--dev-bind", "/", "/", "--bind", str(worktree), str(mount),
        "--chdir", str(mount),
        "--setenv", "CARGO_INCREMENTAL", enabled, "--setenv", "RUSTC_WRAPPER", "",
        *(("--setenv", "RUSTC", str(rustc)) if rustc else ()),
        "--setenv", "CARGO_TARGET_DIR", str(target), "--", *cargo,
    ]


def started_path(target, unit):
    return target / "receipts" / f"{unit}.started"


def read_unit_state(state):
    try:
        return json.loads(state.read_text())
    except (FileNotFoundError, json.JSONDecodeError):
        return {}


def launch_unit(target, unit, argv, started=None):
    """Start argv detached from the caller; --supervise records it in the unit state file."""
    receipts = target / "receipts"
    receipts.mkdir(parents=True, exist_ok=True)
    state = receipts / (unit + UNIT_STATE_SUFFIX)
    with open(state, "x") as file:  # A unit name is used once, as with systemd units.
        json.dump({"start_ns": time.time_ns()}, file)
    with open(receipts / f"{unit}.unit.log", "ab") as log:
        supervisor = subprocess.Popen(
            [sys.executable, str(Path(__file__).resolve()), "--supervise", str(state),
             "--", *argv], stdin=subprocess.DEVNULL, stdout=log, stderr=log,
            start_new_session=True)
    if started is None:
        return
    started = Path(started)
    while not started.exists():
        state_data = read_unit_state(state)
        if "end_ns" in state_data:
            raise ValueError(f"unit {unit} failed before worker entry: "
                             f"exit code {state_data.get('returncode')}")
        if supervisor.poll() is not None:
            state_data = read_unit_state(state)
            if "end_ns" in state_data:
                raise ValueError(f"unit {unit} failed before worker entry: "
                                 f"exit code {state_data.get('returncode')}")
            raise SupervisorLost(
                f"unit {unit} lost: supervisor exit code {supervisor.returncode} "
                "without a child exit record; lease kept. Verify the worker and "
                "Cargo stopped, then run scripts/slot-build.py --release --slot N "
                "--owner OWNER")
        time.sleep(0.05)


def supervise(state, argv):
    started = json.loads(state.read_text())["start_ns"]
    child = subprocess.Popen(argv)
    write_json(state, {"start_ns": started, "pid": os.getpid()})
    # wait4 counts the CPU of every descendant Cargo waited for, like the unit's CPUUsageNSec.
    _, status, usage = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    write_json(state, {"start_ns": started, "pid": os.getpid(), "end_ns": time.time_ns(),
                       "returncode": child.returncode,
                       "cpu_ns": round((usage.ru_utime + usage.ru_stime) * 1e9)})
    return child.returncode


def find_unit_state(unit):
    for slot in SLOTS:
        path = TARGET_ROOT / f"slot-{slot}" / "receipts" / (unit + UNIT_STATE_SUFFIX)
        if path.exists():
            return json.loads(path.read_text())
    raise ValueError(f"unknown unit {unit}")


def process_alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        pass
    return True


def git(worktree, *args):
    return subprocess.check_output(["git", "-C", str(worktree), *args])


def source_identity(worktree):
    head = git(worktree, "rev-parse", "HEAD").decode().strip()
    diff = git(worktree, "diff", "--binary", "HEAD", "--")
    dirty = set(os.fsdecode(p) for p in git(
        worktree, "diff", "--name-only", "-z", "HEAD", "--").split(b"\0") if p)
    untracked = git(worktree, "ls-files", "--others", "--exclude-standard", "-z")
    digest = hashlib.sha256(diff)
    for path in sorted(p for p in untracked.split(b"\0") if p):
        name = os.fsdecode(path)
        dirty.add(name)
        file = worktree / name
        content = os.fsencode(os.readlink(file)) if file.is_symlink() else file.read_bytes()
        digest.update(path + b"\0" + hashlib.sha256(content).digest())
    return {"head": head, "dirty_sha256": digest.hexdigest()}, sorted(dirty)


def source_files(worktree):
    """Tracked files and new files that Git does not ignore, relative to the worktree."""
    return {os.fsdecode(p) for p in git(
        worktree, "ls-files", "--cached", "--others", "--exclude-standard", "-z").split(b"\0") if p}


def date_sources(worktree, recorded):
    """{name: [content hash, time]}: the recorded time for recorded content, else the present time.

    The time tells when this content came into the slot, so every older output is stale for Cargo.
    Folders end with "/": a build script that watches one sees a removed file only by its time.
    """
    files = source_files(worktree)
    folders = {f"{parent}/" for name in files for parent in Path(name).parents if parent != Path(".")}
    hashes = read_input_hashes(worktree, files | folders)
    now = time.time_ns()
    dated = {}
    for name, digest in hashes.items():
        known, moment = recorded.get(name, (None, now))
        if digest is not None:
            dated[name] = [digest, min(moment, now) if known == digest else now]
    return dated


def set_source_times(worktree, dated):
    for name, (_, moment) in dated.items():
        path = worktree / name
        stat = path.lstat()
        if stat.st_mtime_ns != moment and not path.is_symlink():
            os.utime(path, ns=(stat.st_atime_ns, moment))


def sources_unchanged_since(worktree, dated, moment):
    """Without the entries of files that changed while Cargo ran: which content it read is unknown."""
    def unchanged(name):
        try:
            return (worktree / name).lstat().st_ctime_ns <= moment
        except (FileNotFoundError, NotADirectoryError):
            return False
    return {name: entry for name, entry in dated.items() if unchanged(name)}


def changed_files(dated, recorded):
    """Files with other content than recorded, and recorded files that are gone."""
    return sorted(name for name in dated.keys() | recorded.keys() if not name.endswith("/")
                  and dated.get(name, [None])[0] != recorded.get(name, [None])[0])


def unchanged_retry_outputs(slot, attempt):
    removed = attempt.get("evicted_artifacts", [])
    if len(set(removed)) != 3 or any(os.path.lexists(slot / name) for name in removed):
        return False
    records = attempt.get("reported_artifacts", [])
    outputs = {Path(path) for record in records for path in record.get("filenames", [])}
    rejected = attempt.get("rejected_artifacts", [])
    if (len(rejected) != 1 or Path(rejected[0]) not in outputs
            or os.path.relpath(rejected[0], slot) not in removed
            or not attempt.get("artifacts") or not all(r.get("fresh") is True for r in records)):
        return False
    outputs.remove(Path(rejected[0]))
    hashes = hash_artifacts(slot, outputs)
    return len(hashes) == len(outputs) and all(
        attempt["artifacts"].get(name) == digest for name, digest in hashes.items())


def can_retry_dylib(request, previous, attempt, roots):
    if not previous or not attempt or not attempt.get("dylib_retry_baseline_ns"):
        return False
    if (previous.get("result") != "success"
            or previous.get("finished_ns") != attempt["dylib_retry_baseline_ns"]
            or attempt.get("result") != "stale-artifacts" or attempt.get("returncode") != 0
            or attempt.get("cargo") != request["cargo"] or not roots
            or not previous.get("source_hashes", {}).get("Cargo.lock")):
        return False
    for state in (previous, attempt):
        if (state.get("dirty_paths") != [] or state.get("worktree") != request["worktree"]
                or state.get("slot") != request["slot"] or state.get("package_roots") != roots
                or state.get("identity") != previous.get("identity")
                or state.get("source_hashes") != previous["source_hashes"]):
            return False
    slot, tree = Path(request["slot"]), Path(request["worktree"])
    if source_identity(tree) != (previous["identity"], []) or not unchanged_retry_outputs(slot, attempt):
        return False
    return snapshot_source_hashes(attempt, read_dep_info_snapshot(slot, tree)) == previous["source_hashes"]


def usable_record(state):
    """A killed build leaves "building", and a stale output must be compiled again: use neither."""
    return bool(state) and state.get("result", "success") in {"success", "failed"}


def prepare_source(worktree, previous, attempted=None):
    identity, dirty = source_identity(worktree)
    last = attempted if attempted is not None else previous
    recorded = last.get("source_times", {}) if usable_record(last) else {}
    dated = date_sources(worktree, recorded)
    set_source_times(worktree, dated)
    return {"worktree": str(worktree), "identity": identity, "dirty_paths": dirty,
            "source_times": dated, "sources_dated_ns": time.time_ns(),
            "changed_paths": changed_files(dated, recorded),
            "content_changed_paths": changed_files(dated, (previous or {}).get("source_times", {}))}


def read_slot_state(path):
    """None without a readable record; then all source files get the present time."""
    try:
        state = json.loads(path.read_text())
    except (FileNotFoundError, ValueError):
        return None
    return state if isinstance(state, dict) else None


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(value, indent=2) + "\n")
    temporary.replace(path)


# Stat-keyed reuse of values derived from file bytes (digests, parsed dep-info).
# A key includes inode, size, mtime and ctime; unprivileged writes always change
# ctime. Values read within RACY_NS of the last change are not stored, so a later
# write inside the same timestamp tick is re-read (Git's racy-clean rule).
# Entries are carried forward only when used, bounding the file to the live set.
STAT_CACHE, LOADED_STAT_CACHE = {}, {}
RACY_NS = 2_000_000_000


def file_stat_key(path):
    stat_result = os.stat(path)
    return [stat_result.st_dev, stat_result.st_ino, stat_result.st_size,
            stat_result.st_mtime_ns, stat_result.st_ctime_ns]


def stat_cached(kind, path, compute):
    name = f"{kind}\0{path}"
    key = file_stat_key(path)
    hit = STAT_CACHE.get(name) or LOADED_STAT_CACHE.get(name)
    if hit and hit[0] == key:
        STAT_CACHE[name] = hit
        return hit[1]
    value = compute()
    if file_stat_key(path) == key and time.time_ns() - max(key[3], key[4]) > RACY_NS:
        STAT_CACHE[name] = [key, value]
    return value


def file_sha256(path):
    def digest():
        with open(path, "rb") as stream:
            return hashlib.file_digest(stream, "sha256").hexdigest()
    return stat_cached("sha256", path, digest)


def load_stat_cache(path):
    STAT_CACHE.clear()
    LOADED_STAT_CACHE.clear()
    try:
        LOADED_STAT_CACHE.update(json.loads(path.read_text()))
    except (OSError, ValueError):
        pass


def save_stat_cache(path):
    temporary = path.with_suffix(".tmp")
    temporary.write_text(json.dumps(STAT_CACHE, separators=(",", ":")))
    temporary.replace(path)


def dylib_artifact_hashes(slot, records, artifacts):
    """Slot-relative dylib bytes the test runner must see before it starts a unit.

    Cargo writes one unhashed dylib name per profile, so a build with another
    feature set replaces the library a finished test binary loads.
    """
    hashes = {}
    for record in records:
        if not set(record.get("target", {}).get("kind", [])) & {"dylib", "cdylib"}:
            continue
        for output in [record.get("executable"), *record.get("filenames", [])]:
            if not output:
                continue
            name = os.path.relpath(output, slot)
            if artifacts.get(name) is None:
                continue
            hashes[name] = artifacts[name]
            parent = Path(name).parent
            twin = (parent.parent if parent.name == "deps" else parent / "deps") / Path(name).name
            if artifacts.get(str(twin)) == artifacts[name]:
                hashes[str(twin)] = artifacts[str(twin)]
    return hashes


def summarize_receipt(current):
    """Receipts keep a certificate count and digest; slot identity files keep the full map."""
    summary = dict(current)
    summary.pop("source_times", None)
    certificates = summary.pop("artifact_certificates", {})
    summary["artifact_certificate_count"] = len(certificates)
    summary["artifact_certificates_sha256"] = hashlib.sha256(
        json.dumps(certificates, sort_keys=True).encode()).hexdigest()
    summary["dylib_sha256"] = dylib_artifact_hashes(
        Path(summary["slot"]), summary.get("reported_artifacts", []),
        summary.get("artifacts", {}))
    return summary


def read_package_roots(worktree):
    result = subprocess.run(
        ["cargo", "metadata", "--no-deps", "--format-version", "1", "--offline"],
        cwd=worktree, capture_output=True, check=False)
    if result.returncode:
        # Match the existing all-tracked-input policy when metadata is unavailable.
        return {None: [str(worktree)]}
    packages = json.loads(result.stdout)["packages"]
    return {package["id"]: [str(Path(package["manifest_path"]).parent),
                           *(dep["path"] for dep in package["dependencies"]
                             if dep.get("path"))]
            for package in packages}


def package_inputs_changed(current, roots):
    worktree = Path(current["worktree"])
    return any((worktree / name).is_relative_to(root)
               for name in current["changed_paths"] for root in roots)


def dep_info_words(value):
    words = re.findall(r"(?:\\.|[^\s\\])+", value)
    return [re.sub(r"\\([ #\\:])", r"\1", word).replace("$$", "$")
            for word in words]


def parse_dep_info(content, worktree):
    return resolve_dep_info_outputs(parse_dep_info_text(content, worktree))


def parse_dep_info_text(content, worktree):
    # Depends only on the file text and worktree, so it may be stat-cached;
    # output realpaths depend on the filesystem and are resolved per call.
    outputs, inputs = set(), set()
    for line in content.replace("\\\n", " ").splitlines():
        target, separator, sources = line.partition(": ")
        if not separator or not sources.strip():
            continue
        outputs.update(str(worktree / word) for word in dep_info_words(target))
        # Keep symlink-sensitive /.. traversal until classification and existence checks.
        inputs.update(str(worktree / word) for word in dep_info_words(sources))
    if not outputs or not inputs:
        raise ValueError("no dependency rules")
    return {"outputs": sorted(outputs), "inputs": sorted(inputs)}


def resolve_dep_info_outputs(info):
    outputs = sorted({os.path.realpath(path, strict=False) for path in info["outputs"]})
    return {"outputs": outputs, "inputs": info["inputs"]}


def read_dep_info_snapshot(slot, worktree):
    files, executables, identities = {}, [], {}
    for directory, children, names in os.walk(slot):
        children[:] = [name for name in children
                       if not name.startswith(".") and name not in {"incremental", "receipts"}]
        for name in names:
            path = Path(directory) / name
            if path.is_file() and (path.stat().st_mode & 0o111 or path.suffix == ".exe"):
                executables.append(str(path))
                stat = path.stat()
                identities.setdefault((stat.st_dev, stat.st_ino), []).append(str(path))
            if path.suffix != ".d":
                continue
            try:
                files[str(path)] = resolve_dep_info_outputs(stat_cached(
                    f"dep-info\0{worktree}", path,
                    lambda: parse_dep_info_text(path.read_text(), worktree)))
            except (OSError, UnicodeError, ValueError) as error:
                files[str(path)] = {"error": str(error)}
    aliases = {path: paths for paths in identities.values() for path in paths}
    return {"files": files, "executables": executables, "aliases": aliases}


def is_compiler_dep_info(path):
    directory = Path(path).parent
    return directory.name == "deps" or (
        directory.name == "out" and cargo_v2_build_unit(directory.parent) is not None)


def matching_dep_files(record, snapshot):
    artifacts = {os.path.realpath(path, strict=False) for path in
                 [record.get("executable"), *record.get("filenames", [])] if path}
    # Cargo may report only the uplifted bin. Match the backing compiler output
    # by hard-link identity in this snapshot, never by guessing a metadata hash.
    aliases = snapshot.get("aliases", {})
    artifacts.update(alias for path in list(artifacts) for alias in aliases.get(path, []))
    candidates = {str(Path(path).with_suffix(".d")) for path in artifacts}
    matches = {name: info for name, info in snapshot["files"].items()
               if name in candidates or artifacts.intersection(info.get("outputs", []))}
    rustc_matches = {name: info for name, info in matches.items()
                     if is_compiler_dep_info(name)}
    return rustc_matches or matches


def target_dep_inputs(record, snapshot, allow_missing=False):
    matches = matching_dep_files(record, snapshot)
    if not matches and not allow_missing:
        raise ValueError(f"missing dep-info for {artifact_path(record)}")
    inputs = set()
    for name, info in matches.items():
        if "error" in info:
            raise ValueError(f"unreadable dep-info {name}: {info['error']}")
        inputs.update(info["inputs"])
    return inputs


def package_build_inputs(current, record):
    manifest = record.get("manifest_path")
    roots = current["package_roots"].get(record.get("package_id"), [])
    package = Path(current["worktree"])
    if manifest:
        package = Path(manifest).parent
    elif roots:
        package = Path(roots[0])
    inputs = {str(package / name) for name in ("build.rs", "Cargo.toml", "Cargo.lock")}
    inputs.add(str(Path(current["worktree"]) / "Cargo.lock"))
    return inputs


def build_input_path(current, name):
    worktree = Path(current["worktree"])
    mount = source_mount(current["slot"])
    path = worktree / name
    # Translate the bind path before realpath so host placeholder entries do not
    # affect the result. Keep `..` for filesystem traversal in the worktree.
    return worktree / path.relative_to(mount) if path.is_relative_to(mount) else path


def repo_relative_inputs(current, inputs):
    worktree = Path(current["worktree"])
    mount = source_mount(current["slot"])
    utility_mount = SOURCE_ROOT / f"ct-bins-{mount.name}"
    roots = [mount, *(Path(os.path.realpath(root, strict=False))
                      for root in (utility_mount, worktree))]
    relative = set()
    for name in inputs:
        path = Path(os.path.realpath(build_input_path(current, name), strict=False))
        for root in roots:
            if path.is_relative_to(root):
                relative.add(str(path.relative_to(root)))
                break
    return relative


def generated_input_paths(current, inputs):
    slot = Path(os.path.realpath(current["slot"], strict=False))
    generated = set()
    for name in inputs:
        path = Path(os.path.realpath(build_input_path(current, name), strict=False))
        if path.is_relative_to(slot) and not repo_relative_inputs(current, [str(path)]):
            generated.add(str(path))
    return generated


def artifact_path(record):
    if record.get("executable"):
        return record["executable"]
    filenames = record.get("filenames", [])
    return filenames[0] if filenames else record.get("target", {}).get("name", "unknown")


def is_repo_artifact(current, record):
    if record.get("package_id", "").startswith(("registry+", "git+")):
        return False
    paths = [path for path in [record.get("manifest_path"),
                              record.get("target", {}).get("src_path")] if path]
    # Records without ownership metadata cannot prove that they are external.
    return not paths or bool(repo_relative_inputs(current, paths))


def read_record_inputs(current, record, before, after):
    compiler_inputs = target_dep_inputs(record, after)
    inputs = repo_relative_inputs(current, compiler_inputs)
    if not inputs:
        raise ValueError(f"zero repo-relative inputs for {artifact_path(record)}")
    previous = target_dep_inputs(record, before, allow_missing=record.get("fresh") is False)
    inputs.update(repo_relative_inputs(current, previous))
    inputs.update(generated_input_paths(current, previous | compiler_inputs))
    inputs.update(repo_relative_inputs(current, package_build_inputs(current, record)))
    return sorted(inputs)


def read_target_inputs(current, before, after):
    targets, errors = {}, []
    for record in current["reported_artifacts"]:
        if not target_is_requested(current.get("cargo"), record):
            continue
        if not is_repo_artifact(current, record):
            continue
        try:
            targets[artifact_path(record)] = read_record_inputs(current, record, before, after)
        except ValueError as error:
            errors.append(str(error))
    return targets, errors


def input_content_digest(path, cache, ancestors=frozenset()):
    # Resolve before cache lookup: missing ancestors and symlink-sensitive /..
    # spellings must still fail, even if the resolved input was already hashed.
    resolved = Path(os.path.realpath(path, strict=True))
    if resolved in ancestors:
        raise ValueError(f"cyclic directory input: {path}")
    if resolved in cache:
        return cache[resolved]
    if path.is_dir():
        digest = hashlib.sha256(b"directory\0")
        for child in sorted(path.iterdir(), key=lambda child: os.fsencode(child.name)):
            name = os.fsencode(child.name)
            content = input_content_digest(child, cache, ancestors | {resolved})
            digest.update(len(name).to_bytes(8, "big") + name + content.encode("ascii") + b"\0")
        value = "tree-sha256:" + digest.hexdigest()
    else:
        value = file_sha256(resolved)
    cache[resolved] = value
    return value


def read_input_hashes(worktree, names):
    hashes, cache = {}, {}
    for name in sorted(names):
        try:
            hashes[name] = input_content_digest(worktree / name, cache)
        except FileNotFoundError:
            hashes[name] = None
    return hashes


def snapshot_source_hashes(current, snapshot):
    worktree = Path(current["worktree"])
    names = source_files(worktree)
    paths = {name for info in snapshot["files"].values() for name in info.get("inputs", [])}
    roots = {root for roots in current["package_roots"].values() for root in roots}
    roots.add(str(worktree))
    paths.update(str(Path(root) / name) for root in roots
                 for name in ("build.rs", "Cargo.toml", "Cargo.lock"))
    names.update(repo_relative_inputs(current, paths))
    # A newly emitted dep-info file can name a source directory for the first
    # time. Capture source parents before the child runs, not after it.
    names.update(str(parent) for name in list(names) if not Path(name).is_absolute()
                 for parent in Path(name).parents if parent != Path("."))
    return read_input_hashes(worktree, names)


class LockClosureRejected(ValueError):
    pass


class UncertifiedFreshArtifact(ValueError):
    pass


def lock_closure_digest(lock_bytes, package_id):
    packages = tomllib.loads(lock_bytes.decode())["package"]
    if "#" not in package_id:
        raise ValueError(f"unrecognized package ID: {package_id}")
    source, fragment = package_id.rsplit("#", 1)
    if "@" in fragment:
        name, version = fragment.rsplit("@", 1)
    elif source.startswith("path+file://"):
        name, version = Path(source.removeprefix("path+file://")).name, fragment
    else:
        raise ValueError(f"unrecognized package ID: {package_id}")
    source = None if source.startswith("path+") else source

    def resolve(name, version=None, source=None):
        matches = [p for p in packages if p["name"] == name
                   and (version is None or p["version"] == version)
                   and (source is None or p.get("source", "").split("#", 1)[0] == source)]
        if len(matches) != 1:
            raise ValueError(f"ambiguous or missing lock package: {name} {version}")
        return matches[0]

    roots = [p for p in packages if p["name"] == name and p["version"] == version
             and (p.get("source", "").split("#", 1)[0] if source else p.get("source")) == source]
    if len(roots) != 1:
        raise ValueError(f"ambiguous or missing lock package: {name} {version}")
    pending = roots
    entries = set()
    while pending:
        package = pending.pop()
        key = (package["name"], package["version"], package.get("source", ""))
        if key in entries:
            continue
        entries.add(key)
        for dependency in package.get("dependencies", []):
            match = re.fullmatch(r"([^ ]+)(?: ([^ ]+))?(?: \(([^)]+)\))?", dependency)
            if not match:
                raise ValueError(f"invalid lock dependency: {dependency}")
            pending.append(resolve(*match.groups()))
    content = [(p["name"], p["version"], p.get("source", ""),
                p.get("checksum", ""), sorted(p.get("dependencies", [])))
               for p in packages
               if (p["name"], p["version"], p.get("source", "")) in entries]
    return hashlib.sha256(json.dumps(sorted(content), separators=(",", ":")).encode()).hexdigest()


def feature_certificate_name(name, record):
    """Every client links its unit to the same unhashed output: keep one certificate per feature set."""
    if re.search(r"[-/][0-9a-f]{16}", name) or not record.get("features"):
        return name
    return f"{name}@{','.join(record['features'])}"


def certify_record(current, record, previous, source_before, artifacts, snapshot, digest):
    path = artifact_path(record)
    compiler_inputs = target_dep_inputs(record, snapshot)
    required = repo_relative_inputs(current, compiler_inputs)
    if not required:
        raise ValueError(f"missing compiler inputs for {path}")
    generated = generated_input_paths(current, compiler_inputs)
    required.update(generated)
    for name in compiler_inputs:
        if not (repo_relative_inputs(current, [name])
                or generated_input_paths(current, [name])):
            continue
        if not build_input_path(current, name).exists():
            sources = [dep for dep, info in matching_dep_files(record, snapshot).items()
                       if name in info["inputs"]]
            raise ValueError(f"missing compiler input content for {path}: {name} "
                             f"(dep-info: {', '.join(sources)})")
    inputs = required | repo_relative_inputs(current, package_build_inputs(current, record))
    hashes = read_input_hashes(Path(current["worktree"]), inputs)
    if any(hashes.get(name) is None for name in required):
        raise ValueError(f"missing compiler input content for {path}")
    # Slot-local generated files may be produced by this build; source inputs must predate it.
    if any(name not in source_before or source_before[name] != digest
           for name, digest in hashes.items() if name not in generated):
        raise ValueError(f"compiler inputs changed during build for {path}")
    outputs = set(record.get("filenames", []))
    if record.get("executable"):
        outputs.add(record["executable"])
    if not outputs:
        raise ValueError(f"missing compiler outputs for {path}")
    certificates = {}
    for output in sorted(outputs):
        name = os.path.relpath(output, current["slot"])
        if name not in artifacts:
            raise ValueError(f"missing output hash for {output}")
        certificate = {"inputs": hashes, "sha256": artifacts[name]}
        package_id = record.get("package_id", "")
        lock_path = Path(current["worktree"]) / "Cargo.lock"
        try:
            certificate["lock_closure"] = digest(lock_path.read_bytes(), package_id)
        except (OSError, ValueError, KeyError) as error:
            raise LockClosureRejected(f"unverifiable lock closure for {output}: {error}") from error
        feature_name = feature_certificate_name(name, record)
        old = previous.get(feature_name) or previous.get(name)
        if record.get("fresh") is not False:
            comparable = dict(old) if old else {}
            if "lock_closure" in certificate and old:
                if "lock_closure" not in comparable:
                    revision = current.get("previous_revision")
                    try:
                        lock = git(Path(current["worktree"]), "show", f"{revision}:Cargo.lock") if revision else b""
                        if hashlib.sha256(lock).hexdigest() != old.get("inputs", {}).get("Cargo.lock"):
                            raise ValueError("legacy lock digest mismatch")
                        comparable["lock_closure"] = digest(lock, package_id)
                    except (OSError, subprocess.CalledProcessError, ValueError, KeyError):
                        raise LockClosureRejected(f"unverifiable legacy lock for {output}") from None
                if comparable["lock_closure"] != certificate["lock_closure"]:
                    raise LockClosureRejected(f"lock closure changed for {output}")
                comparable["inputs"] = dict(comparable["inputs"], **{"Cargo.lock": hashes.get("Cargo.lock")})
            if comparable != certificate:
                raise UncertifiedFreshArtifact(f"uncertified fresh artifact {output}; rebuild required")
        certificates[name] = certificates[feature_name] = certificate
    return certificates


def certify_artifacts(current, previous, source_before, artifacts, snapshot):
    digest = cache(lock_closure_digest)
    certificates = dict((previous or {}).get("artifact_certificates", {}))
    current["previous_revision"] = (previous or {}).get("identity", {}).get("head")
    current["closure_verified"] = []
    current["rejected_artifacts"] = []
    errors = []
    for record in current["reported_artifacts"]:
        if not target_is_requested(current.get("cargo"), record):
            continue
        if not is_repo_artifact(current, record):
            continue
        try:
            certified = certify_record(
                current, record, certificates, source_before, artifacts, snapshot, digest)
            certificates.update(certified)
            if record.get("fresh") is not False and all(
                    "lock_closure" in cert for cert in certified.values()):
                current["closure_verified"].append(artifact_path(record))
        except (OSError, ValueError, KeyError, tomllib.TOMLDecodeError) as error:
            errors.append(str(error))
            if isinstance(error, UncertifiedFreshArtifact):
                current["uncertified_output"] = artifact_path(record)
            if isinstance(error, (LockClosureRejected, UncertifiedFreshArtifact)):
                current["rejected_artifacts"].append(artifact_path(record))
    return certificates, errors


def matched_input_changes(current, inputs, changes):
    inputs = set(inputs)
    if not inputs:
        return set()
    worktree = Path(current["worktree"])
    return {name for name in changes if name in inputs or any(
        str(parent) in inputs and (worktree / parent).is_dir()
        for parent in Path(name).parents)}


def target_selectors(cargo):
    """Target selectors from the Cargo command, or None when it selects every target."""
    if not cargo:
        return None
    selectors, explicit = set(), False
    args = cargo[1:cargo.index("--")] if "--" in cargo else cargo[1:]
    index = 0
    while index < len(args):
        arg = args[index]
        option, separator, value = arg.partition("=")
        if option in {"--all-targets", "--lib", "--bins", "--tests",
                      "--examples", "--benches"}:
            explicit = True
            selectors.add(option)
        elif option in {"--bin", "--test", "--example", "--bench"}:
            explicit = True
            if not separator and index + 1 < len(args):
                index += 1
                value = args[index]
            selectors.add((option, value))
        index += 1
    return selectors if explicit else None


def target_is_requested(cargo, record):
    """Cargo also builds bins for integration tests; do not guard unselected targets.

    Libraries and build scripts stay guarded: a selected target links them as
    dependencies, and their kind cannot prove that they were selected directly.
    """
    selectors = target_selectors(cargo)
    if selectors is None:
        return True
    kind = next(iter(record.get("target", {}).get("kind", [])), "")
    options = {"bin": ("--bins", "--bin"), "test": ("--tests", "--test"),
               "example": ("--examples", "--example"),
               "bench": ("--benches", "--bench")}.get(kind)
    if options is None or "--all-targets" in selectors:
        return True
    name = record.get("target", {}).get("name", "")
    # Cargo accepts a glob as a target name, such as `--test 'integration_*'`.
    return options[0] in selectors or any(
        fnmatch.fnmatchcase(name, selector[1])
        for selector in selectors if selector[0] == options[1])


def find_stale_artifacts(current, previous_artifacts, artifacts,
                         previous_certificates=None):
    stale = []
    changed = set(current["changed_paths"])
    content_changed = set(current["content_changed_paths"])
    previous_certificates = previous_certificates or {}
    for record in current["reported_artifacts"]:
        if not target_is_requested(current.get("cargo"), record):
            continue
        path = artifact_path(record)
        inputs = current["target_inputs"].get(path, [])
        relevant_changes = matched_input_changes(current, inputs, changed)
        if path in current.get("closure_verified", []):
            relevant_changes.discard("Cargo.lock")
        if not relevant_changes:
            continue
        name = os.path.relpath(path, current["slot"])
        if record.get("fresh") is not False:
            stale.append(name)
            continue
        if not record.get("executable"):
            continue
        changed_hash = name in artifacts and previous_artifacts.get(name) != artifacts[name]
        # Manifest and lockfile edits (dev-dependencies, workspace members, other
        # targets) often leave an executable's bytes unchanged; fresh=false suffices.
        source_changed = {path for path in content_changed
                          if Path(path).name not in {"Cargo.toml", "Cargo.lock"}}
        required_changes = matched_input_changes(current, inputs, source_changed)
        sibling_covers_changes = any(
            sibling.get("executable") and artifact_path(sibling) != path
            and sibling.get("fresh") is False
            and (sibling_name := os.path.relpath(artifact_path(sibling), current["slot"]))
                in previous_artifacts
            and sibling_name in artifacts
            and previous_artifacts[sibling_name] != artifacts[sibling_name]
            and required_changes <= matched_input_changes(
                current, current["target_inputs"].get(artifact_path(sibling), []), required_changes)
            for sibling in current["reported_artifacts"]
        ) if required_changes and not changed_hash else False
        # A comment-only edit rebuilds identical bytes. The prior certificate
        # covers those exact bytes, so fresh=false plus a matching certificate
        # hash is enough (user decision 2026-11-05).
        prior_certified = (previous_certificates.get(name) or {}).get("sha256") == artifacts.get(name)
        if name not in artifacts or (required_changes and not changed_hash
                                     and not sibling_covers_changes and not prior_certified):
            stale.append(name)
    return sorted(set(stale))


def unread_package_paths(current):
    inputs = {name for names in current["target_inputs"].values() for name in names}
    roots = {root for paths in current["package_roots"].values() for root in paths}
    roots = repo_relative_inputs(current, roots)
    changes = set(current["content_changed_paths"])
    read_changes = matched_input_changes(current, inputs, changes)
    return sorted(name for name in changes - read_changes
                  if any(Path(name).is_relative_to(root) for root in roots))


def artifact_package(record):
    source, _, fragment = record.get("package_id", "").rpartition("#")
    return (fragment.split("@", 1)[0] if "@" in fragment
            else Path(source.removeprefix("path+file://")).name)


def cargo_v2_outputs(profile, package, name):
    for output in (profile / "build" / package).glob(f"*/out/{name}"):
        unit = output.parents[1]
        if cargo_v2_build_unit(unit):
            yield output, unit / "fingerprint"


def dylib_units(profile, package, target):
    yield from cargo_v2_outputs(profile, package, f"lib{target}.so")
    for output in (profile / "deps").glob(f"lib{target}-*.so"):
        digest = output.stem.rsplit("-", 1)[1]
        if re.fullmatch(r"[0-9a-f]{16}", digest) and output.name == f"lib{target}-{digest}.so":
            yield output, profile / ".fingerprint" / f"{package}-{digest}"


def promoted_dylib_unit(slot, record):
    target = record.get("target", {})
    name = target.get("name", "")
    package = artifact_package(record)
    if not (set(target.get("kind", [])) & {"dylib", "cdylib"} and name and package):
        return None
    uplift = Path(artifact_path(record))
    profile = uplift.parent
    if (profile.parent != slot or uplift.name != f"lib{name}.so"
            or not uplift.is_file() or uplift.resolve() != uplift):
        return None
    return hardlinked_compiler_unit(uplift, dylib_units(profile, package, name), f"lib-{name}")


def promoted_v2_executable_unit(slot, record):
    executable = record.get("executable")
    name = record.get("target", {}).get("name")
    package = artifact_package(record)
    if not (executable and name and package):
        return None
    uplift = Path(executable)
    profile = uplift.parent
    if profile.parent != slot or not uplift.is_file() or uplift.resolve() != uplift:
        return None
    units = cargo_v2_outputs(profile, package, name.replace("-", "_") + uplift.suffix)
    return hardlinked_compiler_unit(uplift, units, f"bin-{name}")


def hardlinked_compiler_unit(uplift, units, marker_name):
    # Cargo promotes a hard link. Equal bytes in another feature unit are not ownership.
    matches = [(output, fingerprint) for output, fingerprint in units
               if output.is_file() and output.resolve() == output and output.samefile(uplift)]
    if len(matches) != 1:
        return None
    output, fingerprint = matches[0]
    marker = fingerprint / marker_name
    if marker.is_file() and marker.resolve() == marker:
        return output, fingerprint
    return None


def finish_build(slot, receipt, current, previous, artifacts, returncode):
    previous_artifacts = (previous or {}).get("artifacts", {})
    previous_certificates = (previous or {}).get("artifact_certificates", {})
    stale_paths = find_stale_artifacts(
        current, previous_artifacts, artifacts,
        previous_certificates) if returncode == 0 else []
    roots = [root for roots in current["package_roots"].values() for root in roots]
    missing_evidence = (returncode == 0 and not current["reported_artifacts"]
                        and package_inputs_changed(current, roots))
    dep_info_errors = current.get("dep_info_errors", []) if returncode == 0 else []
    stale = bool(stale_paths) or missing_evidence or bool(dep_info_errors)
    result = "success" if returncode == 0 else "failed"
    if stale:
        result = "stale-artifacts"
    rejected = {os.path.relpath(path, slot)
                for path in current.get("rejected_artifacts", [])}
    evicted = []
    eviction_errors = []
    dylib_eviction = set()
    for record in current["reported_artifacts"]:
        if os.path.relpath(artifact_path(record), slot) not in rejected:
            continue
        outputs = {Path(p) for p in [record.get("executable"), *record.get("filenames", [])] if p}
        fingerprints = set()
        executable = record.get("executable")
        v2_executable = promoted_v2_executable_unit(slot, record)
        if v2_executable:
            output, fingerprint = v2_executable
            outputs.add(output)
            fingerprints.add(fingerprint)
        elif executable:
            uplift = Path(executable)
            if uplift in outputs and uplift.parent.name not in {"deps", "build"} and uplift.is_file():
                name = record.get("target", {}).get("name", "").replace("-", "_")
                suffix = uplift.suffix
                candidates = []
                for candidate in (uplift.parent / "deps").glob(f"{name}-*{suffix}"):
                    stem = candidate.name[:-len(suffix)] if suffix else candidate.name
                    if (re.fullmatch(re.escape(name) + r"-[a-f0-9]+", stem)
                            and candidate.is_file() and not candidate.is_symlink()
                            and candidate.read_bytes() == uplift.read_bytes()):
                        candidates.append(candidate)
                if len(candidates) == 1:
                    outputs.add(candidates[0])
        dylib = promoted_dylib_unit(slot, record)
        if dylib:
            outputs.add(dylib[0])
            fingerprints.add(dylib[1])
            dylib_eviction = {str(path.relative_to(slot)) for path in (Path(artifact_path(record)), *dylib)}
        identified = bool(fingerprints)
        for output in outputs:
            if output.parent.parent.name == "build":
                fingerprint = output.parent.name
                profile = output.parent.parent.parent
            elif output.parent.name == "deps":
                match = re.search(r"-([a-f0-9]+)(?:\.[^.]+)*$", output.name)
                profile = output.parent.parent
                package = artifact_package(record)
                fingerprint = f"{package}-{match.group(1)}" if match and package else ""
            else:
                fingerprint = ""
            if fingerprint:
                candidate = profile / ".fingerprint" / fingerprint
                if candidate.is_dir():
                    fingerprints.add(candidate)
                    identified = True
        if not identified:
            eviction_errors.append(f"{artifact_path(record)}: fingerprint could not be identified")
            outputs = {Path(p) for p in [record.get("executable"), *record.get("filenames", [])] if p}
        for path in sorted(outputs | fingerprints):
            if not path.is_relative_to(slot):
                continue
            if path.is_dir() and not path.is_symlink():
                shutil.rmtree(path)
            elif path.exists() or path.is_symlink():
                path.unlink()
            else:
                continue
            evicted.append(str(path.relative_to(slot)))
    current = dict(current, artifacts=artifacts, returncode=returncode, result=result,
                   evicted_artifacts=evicted, unread_package_paths=unread_package_paths(current),
                   finished_ns=time.time_ns())
    if (previous and dylib_eviction and set(evicted) == dylib_eviction and not eviction_errors
            and not stale_paths and not missing_evidence and len(rejected) == 1
            and not current["changed_paths"] and not current["content_changed_paths"]
            and len(dep_info_errors) == 1
            and current.get("uncertified_output") == current["rejected_artifacts"][0]
            and all(r.get("fresh") is True for r in current["reported_artifacts"])):
        current["dylib_retry_baseline_ns"] = previous.get("finished_ns")
    write_json(receipt, summarize_receipt(current))
    write_json(slot / ".source-identity.json", current)
    if result == "success":
        write_json(slot / ".verified-source-identity.json", current)
    if stale:
        reason = ("no Cargo compiler-artifact records visible for changed package inputs"
                  if missing_evidence else f"missing fresh=false or changed SHA256: {stale_paths}")
        if dep_info_errors:
            reason = "; ".join(dep_info_errors)
        if eviction_errors:
            reason += "; " + "; ".join(eviction_errors)
        raise ValueError(f"stale artifacts: {reason}; see {receipt}")


def hash_artifacts(slot, paths):
    artifacts = {}
    for path in sorted(paths):
        if path.is_file() and not path.is_symlink():
            artifacts[os.path.relpath(path, slot)] = file_sha256(path)
    return artifacts


def collect_artifacts(slot, started_ns, previous, records):
    # Retain discovery/hash evidence for capturing wrappers. Only current Cargo
    # records select artifacts for the freshness decision.

    paths = {slot / name for name in (previous or {}).get("artifacts", {})}
    for directory, children, files in os.walk(slot):
        children[:] = [name for name in children
                       if not name.startswith(".") and name not in {"incremental", "receipts"}]
        for name in files:
            path = Path(directory) / name
            if path.is_symlink() or not path.is_file():
                continue
            stat = path.stat()
            artifact = (stat.st_mode & 0o111 or path.suffix in LIBRARY_SUFFIXES
                        or path.suffix == ".exe")
            if artifact and max(stat.st_mtime_ns, stat.st_ctime_ns) >= started_ns:
                paths.add(path)
    paths.update(Path(name) for record in records
                 for name in [record.get("executable"), *record.get("filenames", [])] if name)
    return hash_artifacts(slot, paths)


def cargo_output_paths(receipt, unit):
    """Complete Cargo stdout/stderr files beside the receipt, named by unit."""
    receipt = Path(receipt)
    return (receipt.with_name(unit + CARGO_STDOUT_SUFFIX),
            receipt.with_name(unit + CARGO_STDERR_SUFFIX))


def stderr_sibling(stdout_path):
    name = stdout_path.name
    if not name.endswith(CARGO_STDOUT_SUFFIX):
        raise ValueError(f"not a Cargo stdout file: {stdout_path}")
    return stdout_path.with_name(name[:-len(CARGO_STDOUT_SUFFIX)] + CARGO_STDERR_SUFFIX)


def prune_build_outputs(receipts, keep=OUTPUT_FILE_SETS_KEPT):
    """Bound disk use by keeping only the newest Cargo output files."""
    if keep < 0:
        raise ValueError("kept output count must be nonnegative")
    outputs = sorted(receipts.glob("*" + CARGO_STDOUT_SUFFIX),
                     key=lambda path: path.stat().st_mtime, reverse=True)
    for stdout in outputs[keep:]:
        for path in (stdout, stderr_sibling(stdout)):
            try:
                path.unlink()
            except FileNotFoundError:
                pass
    kept = {stderr_sibling(stdout) for stdout in outputs[:keep]}
    for stderr in receipts.glob("*" + CARGO_STDERR_SUFFIX):
        if stderr not in kept:
            try:
                stderr.unlink()
            except FileNotFoundError:
                pass


def cargo_output_summary(stdout_path):
    """Build-finished record, success flag and compiler warning count."""
    try:
        lines = Path(stdout_path).read_text(errors="replace").splitlines()
    except FileNotFoundError:
        return None
    finished = None
    warnings = 0
    for line in lines:
        try:
            record = json.loads(line)
        except ValueError:
            continue
        if not isinstance(record, dict):
            continue
        if record.get("reason") == "build-finished":
            finished = bool(record.get("success"))
        elif (record.get("reason") == "compiler-message"
              and isinstance(record.get("message"), dict)
              and record["message"].get("level") == "warning"):
            warnings += 1
    return {"build_finished": finished is not None, "success": finished,
            "warning_count": warnings}


def find_unit_cargo_output(unit):
    candidates = []
    for slot in SLOTS:
        path = (TARGET_ROOT / f"slot-{slot}" / "receipts" / (unit + CARGO_STDOUT_SUFFIX))
        try:
            candidates.append((path.stat().st_mtime, path))
        except FileNotFoundError:
            continue
    return max(candidates)[1] if candidates else None


def run_build_command(command, stdout_path=None, stderr_path=None):
    """Run Cargo, recording its complete stdout/stderr and the records it prints."""
    for path in (stdout_path, stderr_path):
        if path is not None:
            Path(path).parent.mkdir(parents=True, exist_ok=True)
    records = []
    with ExitStack() as streams:
        stdout_file = (streams.enter_context(open(stdout_path, "wb"))
                       if stdout_path is not None else None)
        stderr_file = (streams.enter_context(open(stderr_path, "wb"))
                       if stderr_path is not None else None)
        with subprocess.Popen(command, stdout=subprocess.PIPE,
                              stderr=stderr_file) as child:
            for line in child.stdout:
                if stdout_file is not None:
                    stdout_file.write(line)
                    stdout_file.flush()
                sys.stdout.buffer.write(line)
                sys.stdout.buffer.flush()
                try:
                    record = json.loads(line)
                except (ValueError, UnicodeDecodeError):
                    continue
                if isinstance(record, dict) and record.get("reason") in {
                        "compiler-artifact", "build-script-executed"}:
                    records.append(record)
            return child.wait(), records


def execute_build(request_path, cap_gib=28, recent_hours=2):
    request = json.loads(request_path.read_text())
    try:
        marker = started_path(Path(request["slot"]), request["unit"])
        marker.parent.mkdir(parents=True, exist_ok=True)
        marker.write_text("")
        return execute_request(request, cap_gib, recent_hours)
    finally:
        if request.get("release_lease", True):
            released, report = release_lease_with_report(
                Path(request["slot"]), request["owner"])
            receipt = Path(request["receipt"])
            account = request.get("incremental") or report.get("freed_bytes")
            if released and account and receipt.exists():
                update_receipt(receipt, {"incremental_release": report})


def prepare_request(request):
    slot = Path(request["slot"])
    state = slot / ".source-identity.json"
    verified = slot / ".verified-source-identity.json"
    previous = read_slot_state(verified)
    attempted = read_slot_state(state)
    worktree = Path(request["worktree"])
    roots = read_package_roots(worktree)
    if can_retry_dylib(request, previous, attempted, roots):
        attempted = previous
    current = prepare_source(worktree, previous, attempted or {})
    if attempted and attempted.get("result") == "failed":
        # A failed build also compiled crates that the next build finds fresh.
        previous = dict(previous or {}, artifact_certificates=attempted.get("artifact_certificates", {}))
    del attempted  # Do not retain a second certificate map while Cargo runs.
    current.update(unit=request["unit"], owner=request["owner"], cargo=request["cargo"],
                   worktree=str(worktree), slot=str(slot), package_roots=roots)
    write_json(state, dict(current, artifacts={}, result="building"))
    receipt = Path(request["receipt"])
    write_json(receipt, summarize_receipt(dict(current, artifacts={}, result="building")))
    return {"slot": slot, "worktree": worktree, "previous": previous,
            "current": current, "receipt": receipt}


def finish_request(request, prepared, begun, cap_gib, recent_hours):
    receipt = prepared["receipt"]
    try:
        complete_incremental(request, begun, receipt)
    finally:
        prune_build_outputs(receipt.parent)
        with redirect_stdout(sys.stderr):
            prune_slot(prepared["slot"], request["owner"],
                       cap_gib * 1024 ** 3, recent_hours)
        save_stat_cache(prepared["slot"] / ".stat-cache.json")


@contextmanager
def only_build_of(path):
    """Wait for the other build of this worktree or slot: both keep file times and records per build."""
    folder = os.open(path, os.O_RDONLY)
    try:
        fcntl.flock(folder, fcntl.LOCK_EX)
        yield
    finally:
        os.close(folder)


def execute_request(request, cap_gib, recent_hours):
    # In this order a build that waits for a folder does not keep a build place.
    with only_build_of(request["worktree"]), only_build_of(request["slot"]), places.place("build"):
        return execute_locked_request(request, cap_gib, recent_hours)


def execute_locked_request(request, cap_gib, recent_hours):
    slot = Path(request["slot"])
    check_owner(slot, request["owner"])
    load_stat_cache(slot / ".stat-cache.json")
    begun = begin_incremental(request)
    with redirect_stdout(sys.stderr):
        prune_slot(slot, request["owner"], cap_gib * 1024 ** 3, recent_hours)
    prepared = prepare_request(request)
    if begun is not None:
        update_receipt(prepared["receipt"],
                       {"incremental_cleanup": {"before": begun["report"]}})
    try:
        return run_verified_build(request=request, **prepared)
    finally:
        finish_request(request, prepared, begun, cap_gib, recent_hours)


@contextmanager
def state_on_disk(slot, *states):
    """Empty these dicts and give their memory back for the time of the block; Cargo needs it.

    The file has no name, so it ends with the process. /tmp can be in memory, the slot is not.
    """
    with tempfile.TemporaryFile(dir=slot) as file:
        pickle.dump(states, file, pickle.HIGHEST_PROTOCOL)
        for state in states:
            state.clear()
        ctypes.CDLL(None).malloc_trim(0)
        try:
            yield
        finally:
            file.seek(0)
            for state, content in zip(states, pickle.load(file)):
                state.update(content)


def run_verified_build(slot, worktree, receipt, current, previous, request):
    guard_cpu = time.process_time()
    previous = {} if previous is None else previous
    before = read_dep_info_snapshot(slot, worktree)
    source_before = snapshot_source_hashes(current, before)
    current["source_hashes"] = source_before
    pre_cpu = time.process_time() - guard_cpu
    started_ns = time.time_ns()
    stdout_file, stderr_file = cargo_output_paths(receipt, request["unit"])
    current["cargo_stdout_file"] = str(stdout_file)
    current["cargo_stderr_file"] = str(stderr_file)
    with state_on_disk(slot, current, previous, before, source_before, STAT_CACHE, LOADED_STAT_CACHE):
        returncode, records = run_build_command(request["cargo"], stdout_file, stderr_file)
    current["source_times"] = sources_unchanged_since(
        worktree, current["source_times"], current["sources_dated_ns"])
    guard_cpu = time.process_time()
    current["build_script_out_dirs"] = [record["out_dir"] for record in records
                                        if record.get("reason") == "build-script-executed"]
    records = [record for record in records if record.get("reason") != "build-script-executed"]
    current["reported_artifacts"] = records
    after = read_dep_info_snapshot(slot, worktree)
    current["target_inputs"], current["dep_info_errors"] = read_target_inputs(
        current, before, after)
    artifacts = collect_artifacts(slot, started_ns, previous, records)
    current["artifact_certificates"], certificate_errors = certify_artifacts(
        current, previous, source_before, artifacts, after)
    current["dep_info_errors"].extend(certificate_errors)
    finish_build(slot, receipt, current, previous, artifacts, returncode)
    write_json(receipt.with_suffix(".guard.json"),
               {"guard_cpu_s": {"before_build": round(pre_cpu, 3),
                                "after_build": round(time.process_time() - guard_cpu, 3)}})
    return returncode


def print_status(unit):
    state = find_unit_state(unit)
    if "end_ns" in state:
        substate, cpu = "exited", state["cpu_ns"]
        result = "success" if state["returncode"] == 0 else "exit-code"
    elif "pid" in state and not process_alive(state["pid"]):
        # The supervisor died without recording an exit (e.g. its Pi session ended).
        substate, cpu, result = "failed", "unavailable", "killed"
    else:
        substate, cpu, result = "running", "unavailable", "success"
    print(f"SubState={substate}")
    print(f"Result={result}")
    print(f"CPUUsageNSec={cpu}")
    end = state.get("end_ns") or time.time_ns()
    print(f"WallTimeSec={(end - state['start_ns']) / 1e9:.6f}")
    output = find_unit_cargo_output(unit)
    summary = cargo_output_summary(output) if output is not None else None
    print(f"CargoOutput={'none' if output is None else output}")
    if summary is None:
        print("BuildFinished=unavailable")
        print("Success=unavailable")
        print("Warnings=unavailable")
        return
    print(f"BuildFinished={'true' if summary['build_finished'] else 'false'}")
    print(f"Success={'unavailable' if summary['success'] is None else str(summary['success']).lower()}")
    print(f"Warnings={summary['warning_count']}")


def requests_json_messages(cargo):
    cargo_args = cargo[:cargo.index("--")] if "--" in cargo else cargo
    pairs = zip(cargo_args, cargo_args[1:] + [""])
    return any(arg.startswith("--message-format=json")
               or (arg == "--message-format" and value.startswith("json"))
               for arg, value in pairs)


def slot_parser():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--execute", type=Path, help=argparse.SUPPRESS)
    parser.add_argument("--supervise", type=Path, help=argparse.SUPPRESS)
    parser.add_argument("--status", metavar="UNIT")
    parser.add_argument("--slot", choices=("auto", *(str(slot) for slot in SLOTS)))
    parser.add_argument("--worktree", type=Path)
    parser.add_argument("--unit")
    parser.add_argument("--owner")
    parser.add_argument("--capacity-id")
    parser.add_argument("--release", action="store_true",
                        help="release --slot N for --owner and exit")
    parser.add_argument("--run", action="store_true",
                        help="claim --slot N, run the command after --, and release")
    parser.add_argument("--retain-lease", action="store_true",
                        help="keep the slot claim after a build or --run")
    parser.add_argument("--slot-cap-gib", type=float, default=28,
                        help="prune above this allocated size (default: 28 GiB)")
    parser.add_argument("--stock", action="store_true",
                        help="build with the installed rustc in place of Rust Fastbuild")
    parser.add_argument("--incremental", action="store_true",
                        help="enable and bound Cargo's incremental cache (default: off)")
    parser.add_argument("--incremental-cap-gib", type=float,
                        default=DEFAULT_INCREMENTAL_CAP_GIB,
                        help="incremental allocated-byte cap (default: 6 GiB)")
    parser.add_argument("--prune-recent-hours", type=float, default=2,
                        help="retain units modified within this age (default: 2 hours)")
    parser.add_argument("--prune-dry-run", action="store_true",
                        help="list pruning for --slot read-only; no owner claim required")
    parser.add_argument("cargo", nargs=argparse.REMAINDER)
    return parser


def dry_run_prune(args, parser):
    if args.slot in (None, "auto"):
        parser.error("--prune-dry-run requires --slot N")
    if any([args.release, args.run, args.retain_lease, args.incremental]):
        parser.error("--prune-dry-run cannot be combined with lease arguments")
    prune_slot(TARGET_ROOT / f"slot-{args.slot}", None,
               args.slot_cap_gib * 1024 ** 3, args.prune_recent_hours, dry_run=True)


def validate_numeric_options(args, parser):
    if not math.isfinite(args.slot_cap_gib) or args.slot_cap_gib <= 0:
        parser.error("--slot-cap-gib must be positive and finite")
    if not math.isfinite(args.prune_recent_hours) or args.prune_recent_hours < 0:
        parser.error("--prune-recent-hours must be nonnegative and finite")
    if not math.isfinite(args.incremental_cap_gib) or args.incremental_cap_gib <= 0:
        parser.error("--incremental-cap-gib must be positive and finite")


def show_slot_status(args, parser):
    if any([args.slot is not None, args.worktree, args.unit, args.owner,
            args.capacity_id, args.cargo, args.release, args.run, args.retain_lease,
            args.incremental]):
        parser.error("--status cannot be combined with launch arguments")
    print_status(args.status)


def release_slot_command(args, parser):
    if args.slot in (None, "auto") or not args.owner:
        parser.error("--release requires --slot N and --owner OWNER")
    if any([args.worktree, args.unit, args.capacity_id, args.cargo, args.incremental]):
        parser.error("--release cannot be combined with launch arguments")
    released, report = release_lease_with_report(
        TARGET_ROOT / f"slot-{args.slot}", args.owner, strict=True)
    if released and report.get("removed"):
        print(json.dumps(report))


def run_slot_command(args, parser, command):
    if args.incremental:
        parser.error("--incremental requires a supervised Cargo launch")
    if args.slot in (None, "auto") or not args.owner:
        parser.error("--run requires --slot N and --owner OWNER")
    if any([args.worktree, args.unit, args.capacity_id]):
        parser.error("--run cannot be combined with launch arguments")
    if not command:
        parser.error("provide a command after --")
    target = TARGET_ROOT / f"slot-{args.slot}"
    claim_slot(target, args.owner)
    try:
        return subprocess.call(command)
    finally:
        if not args.retain_lease:
            release_lease(target, args.owner)


def validate_launch(args, parser, cargo):
    if not all([args.worktree, args.unit, args.owner, args.capacity_id]):
        parser.error("launch requires --worktree, --unit, --owner and --capacity-id")
    if not cargo:
        parser.error("provide a Cargo command after --")
    if Path(cargo[0]).name != "cargo":
        parser.error(f"the command after -- must start with cargo, got {cargo[0]!r}")
    if not requests_json_messages(cargo):
        parser.error("the Cargo command must pass --message-format=json before any --; "
                     "artifact certification needs compiler-artifact records")
    if not args.worktree.is_absolute() or not args.worktree.is_dir():
        parser.error("--worktree must be an absolute directory path")
    if not args.stock and not FASTBUILD_RUSTC.exists():
        parser.error(f"no compiler {FASTBUILD_RUSTC}; unpack it (docs/remote-builds.md) or pass --stock")


def start_slot_worker(args, parser, cargo, selected_slot, target):
    worktree = args.worktree.resolve()
    cargo = with_lane_jobs(cargo)
    check_host_memory()
    check_capacity(args.capacity_id)
    check_owner(target, args.owner)
    prepare_source_mount(source_mount(target))
    if Path(args.unit).name != args.unit or args.unit in {".", ".."}:
        parser.error("--unit must be a unit name, not a path")
    request = target / "receipts" / f"{args.unit}.request.json"
    write_json(request, {"slot": str(target), "worktree": str(worktree),
                         "owner": args.owner, "unit": args.unit, "cargo": cargo,
                         "release_lease": not args.retain_lease,
                         "incremental": args.incremental,
                         "incremental_cap_bytes": int(args.incremental_cap_gib * 1024 ** 3),
                         "receipt": str(request.with_name(f"{args.unit}.json"))})
    worker = [sys.executable, str(Path(__file__).resolve()), "--execute", str(request),
              "--slot-cap-gib", str(args.slot_cap_gib),
              "--prune-recent-hours", str(args.prune_recent_hours)]
    argv = build_argv(selected_slot, worktree, worker, incremental=args.incremental,
                      rustc=None if args.stock else FASTBUILD_RUSTC)
    launch_unit(target, args.unit, argv, started=started_path(target, args.unit))


def launch_slot_build(args, parser, cargo):
    validate_launch(args, parser, cargo)
    if args.slot in (None, "auto"):
        selected_slot = claim_auto_slot(args.owner)
        claimed_here = True
    else:
        selected_slot = int(args.slot)
        claimed_here = claim_slot(TARGET_ROOT / f"slot-{selected_slot}", args.owner)
    target = TARGET_ROOT / f"slot-{selected_slot}"
    try:
        start_slot_worker(args, parser, cargo, selected_slot, target)
    except SupervisorLost:
        raise
    except BaseException:
        if claimed_here and not args.retain_lease:
            release_lease(target, args.owner)
        raise
    print(f"slot={selected_slot}")
    print(args.unit)


def main(argv=None):
    parser = slot_parser()
    args = parser.parse_args(argv)
    command = args.cargo[1:] if args.cargo[:1] == ["--"] else args.cargo
    if args.supervise:
        return supervise(args.supervise, command)
    if args.execute:
        return execute_build(args.execute, args.slot_cap_gib, args.prune_recent_hours)
    if args.prune_dry_run:
        return dry_run_prune(args, parser)
    validate_numeric_options(args, parser)
    if args.status:
        return show_slot_status(args, parser)
    if args.release:
        return release_slot_command(args, parser)
    if args.run:
        return run_slot_command(args, parser, command)
    return launch_slot_build(args, parser, command)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
