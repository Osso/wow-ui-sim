# Native desktop/local development

Normal builds **and runs** use `scripts/build-host.py`. `desktop` means native Rust and runtime in desktop WSL as `osso-test`; `local` means both on this machine. Choose local while gaming on desktop. Raw `cargo` commands remain local.

## Commands

```sh
python3 scripts/build-host.py --run
python3 scripts/build-host.py --build-host local --run
python3 scripts/build-host.py --bin wow-cli --features tools --run -- --no-addons --no-saved-vars lua-errors
python3 scripts/build-host.py --check
python3 scripts/build-host.py --test --test 'integration_*' FILTER -- --nocapture
python3 scripts/build-host.py --no-default-features --features sound,gui,casc,client-ptr --check
python3 scripts/build-host.py --no-default-features --features sound,gui,casc,client-ptr --test --test 'integration_*' FILTER -- --nocapture
```

`--test` is the last helper option: everything after it goes to Cargo, including test filters and the test-executable separator. Without a test name `--test` is refused (see [named tests](#named-tests)). `--check` checks the selected binary; `--bin wow-cli` selects the CLI. Alternate profiles disable default features. `--release` selects release output; `--no-build --run` runs an existing selected-host binary without Cargo.

```sh
scripts/start-profile.sh live
scripts/start-profile.sh --build-host local ptr
scripts/start-profile.sh all
```

The Python profile launcher preserves `live`/`retail`, `ptr`, `mists`, and `all`, selecting profile-specific Cargo features. `WOW_SIM_START_RELEASE=1`, `WOW_SIM_START_FOREGROUND=1` (single profile only), and `WOW_SIM_START_NO_BUILD=1` retain their meanings. Background logs and helper PIDs appear in `target/profile-runs/`; a printed PID is not GUI readiness proof.

## Named tests

User rule: outside a release, only named tests that cover the change run. `scripts/build-host.py --test` and
`scripts/slot-build.py` (a launch and `--run`) refuse `cargo test` without a test name, and a whole module
(`MODULE::`). `--no-run` and `--list` stay allowed. A plain `cargo test` and a test program started by
`slot-build.py --run` are not checked; the rule is the same there. All tests run only in the release suite
(`scripts/release.py`), which builds with `--no-run`.

## Local slot builds

Use `scripts/slot-build.py` for shared-slot Cargo builds. Slots 0, 1, 3 and 4 are
for general use (slot 4 was briefly retired on 2026-12-04 and restored on 2026-12-05). Slot 2 was retired on 2026-10-27; both `slot-build.py --slot` and
`full-suite --target-dir` reject it. The Cargo command must pass
`--message-format=json` before any `--`. Without it, artifact certification has no
compiler-artifact records, so `slot-build.py` rejects the request before launch. It bind-mounts the lane
worktree at `~/.cache/wow-ui-sim-srcmount/slot-N` with a nested `bwrap` bind
inside the managed project sandbox, paired with target `~/.cache/wow-ui-sim-targets/slot-N` and
`CARGO_INCREMENTAL=0` by default. Incremental compilation has been off for slot
builds since 2026-12-04 (user decision): lanes deleted `debug/incremental` after
every compile for disk reasons, so the cache cost about 4 GiB per active slot
with no reuse. `--incremental` opts into the bounded lifecycle below; it does
not change the default. Dependencies are never built incrementally, so this
affects only workspace crates. Keep the fixed bind source path per slot; Cargo
fingerprints still depend on it. The host directory is only a bind destination.
After admission and lease validation, the launcher removes dangling top-level
links from the selected slot's destination before binding the current worktree.

Slot builds use the Rust Fastbuild compiler (`rustc 1.102.0-beta.2`) by default
since 2026-12-29 (user decision). The launcher sets `RUSTC` to
`~/.cache/wow-ui-sim-compilers/fastbuild-a61aa020/bin/sim-rustc`. To go back to the
installed compiler, pass `--stock`. CI, Docker, release builds, bare Cargo and
`full-suite` use the stock compiler. Unpack the package once per machine:

```bash
cd ~/.cache/wow-ui-sim-compilers
echo "a61aa020087a2b7cf52eab62f946a8c0c07091cc1b06aa8d4a52786445f0edeb  $HOME/handoff/fastbuild-99d8b5c.tar.zst" | sha256sum -c &&
  mkdir fastbuild-a61aa020 && tar --zstd --no-same-owner -xf ~/handoff/fastbuild-99d8b5c.tar.zst -C fastbuild-a61aa020
```

Cargo sees only the output of `rustc -vV`. Since package 99d8b5c it has a `fastbuild:` line
with a hash, so Cargo compiles again after a change of the package. The files of the old
package only use disk space: the owner of a slot deletes its `debug` once, when the worktree
takes the new launcher. Do not delete in a slot that another lane uses, also between its builds.

The launcher owns the slot lease. `--slot auto`, or omitting `--slot`, picks the
first available slot in `SLOTS` by exclusive `O_EXCL` creation of `slot-N/.owner`
(mode `0600`, exact `--owner` string, no newline). Auto claims skip a slot if its
`.owner.lock` is held. Explicit `--slot N` waits for that lock, then claims an
absent owner, reuses an owner equal to `--owner`, and rejects a foreign owner.
Owner names must contain non-whitespace text and must not contain `/` or `..`;
invalid names are rejected before any claim, run, or release. Claims and releases
hold an exclusive `flock` on `slot-N/.owner.lock`, so a release checks the current
owner and renames `.owner` to `.owner.released.<owner>` atomically with respect
to another claim or release. `full-suite` uses the same lock for its claim and
release paths.
Launch prints `slot=N` and the unit name. The `--execute` worker renames `.owner`
to `.owner.released.<owner>` when the build finishes, success or failure, only if
the content still equals the owner and the [release checks](#opt-in-incremental-lifecycle)
pass. Use `--release --slot N --owner X` after direct test runs, or
`--run --slot N --owner X -- <command...>` to claim, run, and release by default.
`--retain-lease` keeps the claim after a build or `--run`. `full-suite` keeps its
claim until its tests finish. Existing JSON markers remain unchanged for running lanes. A newly
claimed lease is released if admission or a pre-worker check fails, if spawning
the supervisor fails, or if the supervisor records the child's exit before the
`--execute` worker writes its start marker; `--retain-lease` keeps it. If the
supervisor exits without a child exit record, the launcher reports the unit as
lost and keeps the lease because the child may still run. Verify that the worker
and Cargo have stopped before manually releasing with `--release --slot N
--owner OWNER`.
Before it claims a slot, the launcher checks `capacity.sh` once with `CAPACITY_ID` from `--capacity-id` and
refuses anything except a literal `ADD` verdict. It does not poll for admission.
For the pre-claim check, use the same `CAPACITY_ID` and
`CAPACITY_GUARANTEE=$HOME/.cache/wow-ui-sim-targets/slot-` as the launcher.
The shared helper decides whether the one-lane guarantee applies. It requires
no active compiler or linker for that target root and no other floor reservation
in the last minute. It can bypass the ordinary agent CPU, queue, memory-pressure
and reservation holds, but not `SHED`, the disk floor, task limit or live-run
window. Do not claim on `HOLD`.

A build takes a build place while it runs and waits when all are taken or when
`MemAvailable` is below 6 GiB; see `python3 scripts/places.py --help`. The number of build
places is a setting of the machine, `~/.config/wow-ui-sim/places.json`. The default of one
place, `/tmp/wow-ui-sim-compile.lock`, is the present operating rule because of memory; two
places are for a host where the proof run of two builds in 32 GB passed. Do not lock that
file around a call of the launcher: the build then waits for its own caller.

Tests and pictures share four run places. Start each program with
`python3 scripts/places.py run -- PROGRAM ARG...`. A measurement that needs the exclusive
test workload lock takes its run place before that lock. The reverse order can deadlock
when all places are held by tests waiting for the workload lock.

The launcher refuses a launch while `MemAvailable` is below 6 GiB. Before
admission, it sets three Cargo jobs for ordinary builds and honors lower job counts for
`optional-tests`. To avoid concurrent Retail links that once hit the former 9 GiB unit limit,
the launcher forces `-j 1` for `cargo test` with `optional-tests` (including
`--all-features`) unless `--no-default-features` is present or the command
selects a named `--test` or `--bin` without `--lib`. For Retail, `--lib` still
forces one job even alongside a named target. `--all-targets` alone does not
select a named target.
The request records the effective job count. Arguments after `--` are unchanged.

```sh
scripts/slot-build.py --slot auto --worktree "$HOME/.worktrees/wow-ui-sim-lane" --unit lane-build --owner lane-owner --capacity-id lane-capacity -- /usr/bin/cargo test --test 'integration_*' --no-run --message-format=json
scripts/slot-build.py --status lane-build
scripts/slot-build.py --run --slot 3 --owner lane-owner -- path/to/test-binary
scripts/slot-build.py --release --slot 3 --owner lane-owner
```

Launch prints the unit name without waiting for the build. The build runs
detached under a `--supervise` process in the project slice, which bounds its
memory (there is no per-build `MemoryMax`). The supervisor writes
`slot-N/receipts/UNIT.unit.json` (start, exit code and wait4 CPU of the build
tree) and appends its output to `slot-N/receipts/UNIT.unit.log`. A unit name
can be used once.
`RUSTC_WRAPPER` is set to an empty value so Cargo configuration cannot select
sccache instead of the incremental compiler. Status reads the unit state file and prints
`SubState` (`running`, `exited`, or `failed` when the supervisor died without
recording an exit), `Result`, `CPUUsageNSec` (after exit), and `WallTimeSec`
(elapsed while running).
It also prints `CargoOutput`, `BuildFinished`, `Success`, and `Warnings`, read from
that unit's retained Cargo stdout file (see [receipts](#source-freshness-and-receipts)).
Use the helper from the checkout that contains it; it builds `--worktree`.

The freshness guard stores file digests and parsed dep-info in
`slot-N/.stat-cache.json`, keyed by device, inode, size, mtime and ctime.
A value is reused only while that key is unchanged. Values read within 2 s of
the file's last change are not stored, so a write in the same timestamp tick is
re-read. Each build keeps only the entries it used. Output realpaths in dep-info
are resolved on every build.

### Integration test targets

The modules of `tests/` compile into eight targets, `integration_00` to `integration_07`, so a test edit compiles one of them. `tests/shards/s00.rs` to `s07.rs` are the committed module lists, equal for all client profiles. Test names stay `module::test`.

- `cargo xtask test-shards` writes the lists and the `[[test]]` entries. A module in the list keeps its target; a new one goes to the target with the fewest lines. Modules that use each other share a target.
- `tests/test_shards.rs` fails when a module is in no target or a list names a removed module.
- `cargo test --test 'integration_*' FILTER` compiles and runs all eight, one after the other. Quote the pattern. `--test integration_03 FILTER` compiles one; `rg 'mod NAME;' tests/shards` tells which.
- Commands and measurements in older text name the former single target `integration`.

`prefork_full_ui` runs on Retail and Mists only, and only with the feature `prefork-full-ui`, which no client feature enables. Cargo omits the target without a message when `--all-targets` or `--tests` runs without the feature. The full commands are:

```sh
cargo test --features prefork-full-ui --test prefork_full_ui
cargo test --no-default-features --features sound,gui,casc,client-mists,prefork-full-ui --test prefork_full_ui
```

The full suite passes the feature on these two profiles and fails when the target is absent or runs no test.

### Linux test dylib and codegen units

On Linux, the integration test targets link `crates/wow-ui-sim-dylib` (a `dylib` re-export of `wow-ui-sim`), so a library edit relinks one shared object, not the whole simulator into each test executable. Windows and release builds stay static: a Rust dylib of this size exceeds the 65,535-export DLL limit. `[profile.dev]` sets `lto = "off"` and `[profile.dev.package.wow-ui-sim-core]` sets `codegen-units = 256` (2026-12-20).

Measured 2026-10-29 on an incremental-primed slot (one-line library edit, `CPUUsageNSec` of the slot unit): static ~98 CPU-s; dylib only 78–95; dylib + 16 codegen units 58–75 (median 68). The first cold build with 16 codegen units cost ~488 CPU-s. The ≤60 CPU-s target is not yet met. Raw receipts and the Cargo timing report are kept in the private handoff (compile-edit-60).

Measured 2026-12-20 at `c2bec7ceca` (Retail `cargo test --no-run --lib --test integration --bin wow-sim -j 1`, retained incremental cache, process-tree CPU-s; private handoff incremental-knob-trials-b). With `lto = false`, rustc still runs local ThinLTO, which regenerated 15 of 16 core objects on each semantic edit:

| Edit | `lto = false`, 16 CGUs | `lto = "off"`, 256 CGUs |
|---|---:|---:|
| doc comment | 199 | 185 |
| C API body | 623 | 147 |
| Lua API body | 641 | 131 |
| test body | 156 | 146 |

The `lto = "off"` profile runs tests and `lua-errors` about 10–13% slower. The remaining ~130–185 CPU-s floor is frontend, metadata and relinking of the whole core crate.

Edit loop. Measured 2026-12-20 at `c3437bd9c0` (Retail, retained incremental cache, process-tree CPU-s; private handoff crate-domain-split). The focused loop builds only `--test integration`; it skips the core, GUI and wow-sim unit-test harnesses and their links:

| Edit | Full `--lib --test integration --bin wow-sim` | Focused `cargo test --no-run --test integration` |
|---|---:|---:|
| C API body | 99 | 37 |
| Lua API body | 89 | 44 |
| test body | 36 | 27 |
| loader body | 68 | 55 |

Iterate with the focused loop, keep the same argv so the cache stays warm, and run the full target set and other profiles once at the end. Bytes written: focused C API edit 2.7 GB (1.7 GB incremental cache), full Retail build without incremental 2.8 GB, first incremental full build 9.2 GB.

### Slot size limit

The worker holds `.owner.lock` while it acquires each Cargo profile's
`.cargo-lock`, checks ownership, and prunes. Holding the owner lock through
inventory and deletion prevents a lease handover during the prune. Auto claims
skip the locked slot and can claim another one. The worker does not wait for
Cargo profile locks: a held lock refuses pruning with `slot build lock busy`
and the lock path.
While holding those locks it first removes superseded incremental sessions
(every `incremental/<crate>-<hash>/s-*` directory and its `.lock` except the
newest) regardless of the cap; rustc only reads the newest session. On
2026-10-30 these were about 70 GiB of each ~100 GiB slot.
Before Cargo and again after the build, the worker prunes when allocated disk
usage exceeds `--slot-cap-gib` (default 28 GiB, stopping below 80% of the cap,
22.4 GiB). History: 130 GiB until 2026-11-08; 44 GiB until 2026-12-21, when the
project reached 237 of its 250 GB quota with four slots at 37-44 GiB. A 28 GiB
dry run on 2026-12-21 reclaimed 13-20 GiB per slot, leaving about 24 GiB each. Units with `deps` or `incremental` members go first, then
fingerprint/build-only units; each group is ordered by newest member mtime. Fingerprints,
matching deps files, build directories, and incremental sessions are removed
together per name/hash within each build-profile directory. Fingerprint
package/target aliases are joined only at the same hash. Independently hashed
incremental directories are separate cache units; different revisions are not
coalesced. Same-hash library sidecars, including `.so.dwp`, belong to the
library's unit; a recent sidecar protects every member.

The worker reuses stat-keyed receipt liveness data in the existing
`slot-N/.stat-cache.json`. Each prune protects completed receipts for the
current `.owner` and receipts at `origin/master` for the last successfully
built client profile. New receipts store the owner; older receipts use their
paired `.request.json`. A finished lane no longer pins a week of compiled
outputs. Protected paths retain units by path or hardlink identity, even
when receipt paths are outside the slot. The pruner
checks device and inode afresh on each prune. Units modified within
`--prune-recent-hours` (default 2) are also retained. Protected units and
unclassified files can prevent reaching the cap; the summary reports the
remaining bytes and `over_cap_bytes` after pruning. This is a cleanup target,
not a hard quota. Excess alone does not block a launch. Allocated bytes count
hard links once; predicted reclaimed
bytes exclude links retained outside the unit. Each removal prints a JSON
manifest with paths and bytes to the service log. Worker pruning diagnostics
use stderr, leaving stdout byte-exact for the launched command. Standalone
`--prune-dry-run` reports use stdout.
Receipts and source-identity files are never removed. Receipts list every
Cargo-reported output (fresh or rebuilt) and `build_script_out_dirs`; Cargo does
not touch fresh units, so mtime alone would rank a build's live dependencies and
build-script outputs as the oldest units. The verified `artifacts` hash map is
cumulative across builds and does not protect anything.

Read-only inspection does not require ownership or launch a build:

```sh
scripts/slot-build.py --slot 3 --prune-dry-run
```

It prints the same removal plan and before/remaining byte totals without deleting
anything or writing the stat cache. Inspecting an active slot gives a moving
snapshot. Actual pruning requires the existing exclusive ownership claim and
all profile locks; do not share a claim between concurrent builds. No `cargo clean`
is used.

Measured on 2026-11-08 in slot 0 with `cargo test --no-run --test integration`. At the
new default the slot held 47.98 GiB (most of it `debug/incremental`) and the
plan removed 14.23 GiB: 11.85 GiB superseded incremental hashes and 2.39 GiB stale
test-binary hashes (`wow_cli`, benches, `wow_sim`). The slot dropped to 33.74 GiB
and stayed at 34.26 GiB after the build. All planned units were older than
`--prune-recent-hours`, and none of the current build's two rebuilt targets
(`wow_ui_sim_test_harness`, `integration`) appeared in the removal list.
The same two-target rebuild measured 34.9-41.3 CPU-s under the 130 GiB default and
54.9 CPU-s in one no-prune sample under 44 GiB. The build that did
prune cost 82.1 CPU-s wall 91 s, including the 14.23 GiB deletion; the rebuilt
target set was identical in every sample. Slots at or below 44 GiB prune nothing.
The superseded-session sweep is unchanged and always runs, even below the cap.

Alternatives considered on the same evidence:

- The ordinary slot pruner cannot prune by worktree: incremental directories
  are named by crate and metadata hash, not by worktree. The worktree-switch
  source refresh already forces recompilation, and those old hashes age into
  the ordinary oldest-first eviction. The opt-in lifecycle below instead records
  the worktree explicitly and wipes the cache when that context changes.
- Disabling `CARGO_INCREMENTAL` was adopted on 2026-12-04 (see above). It
  does not recompile dependencies; only workspace crates lose reuse.

### Opt-in incremental lifecycle

`--incremental` sets `CARGO_INCREMENTAL=1` for the supervised Cargo process.
The default remains `CARGO_INCREMENTAL=0`, and no incremental state is created
without the flag. The opt-in context is the exact owner, resolved worktree and
Cargo argv up to `--`, including the client profile and feature set. Arguments
after `--` (test filters, `--test-threads`) do not change it. A context change or
a killed build wipes the previous cache. A build that Cargo itself ends with an
error, for example a compile error, keeps it: rustc publishes no session after an
error and uses the last finished one. The state is
in `slot-N/.incremental-state.json`.

Before and after Cargo, the worker holds the slot owner lock and then every
existing profile `.cargo-lock` non-blockingly. The owner lock blocks new supported
claims while lock paths are discovered; a held Cargo lock refuses cleanup rather
than deleting active files. Cleanup keeps only the newest `s-*` session and its
lock per crate/hash. It does not look for unused hashes: Cargo reports no name
for the folders of rustc, so a library and a program with the same crate name
cannot be told apart. After a change of dependencies or features the old hashes
stay until the cap or the release removes them.

`--incremental-cap-gib` sets a hard allocated-byte cap (default 6 GiB). After
that, whole crate/hash directories are evicted by oldest mtime, then
path name, until the actual total is within the cap. Hard links are counted
once. The cap applies before and after Cargo, not during it. The worst-case
peak is the cap plus one build's new incremental data: about 11.5 GB at the
default cap for a build that adds a full Retail cache. This differs from the
soft, whole-slot `--slot-cap-gib` pruning target above.

Every launcher release wipes all `**/incremental` directories and the state,
even when the last build did not use `--incremental`. If any Cargo profile lock
is busy, release reports the lock path and keeps the lease and cache intact.
Automatic release writes a diagnostic without changing the build or command
exit result. Explicit `--release` exits nonzero; retry after Cargo stops.

Build receipts record allocated bytes before, freed and remaining in
`incremental_cleanup.before` and `incremental_cleanup.after`; automatic release
adds `incremental_release`. Manual release prints the removal report when it
deletes anything.

### Edit loop in one slot

One lane keeps one slot and repeats the same Cargo call after each edit. Rust
Fastbuild is the default compiler, so no option is needed for it.

```sh
# First build. It prints `slot=N`; use that number from then on.
scripts/slot-build.py --slot auto --incremental --retain-lease --worktree "$HOME/.worktrees/wow-ui-sim-lane" --unit lane-1 --owner lane-owner --capacity-id lane-capacity -- /usr/bin/cargo test --lib --test 'integration_*' --no-run --message-format=json
scripts/slot-build.py --status lane-1

# Run the changed tests from the worktree. PROGRAM is `executable` in slot-N/receipts/lane-1.cargo.jsonl.
# In Cargo's deps folder it gets its own settings folder. LIBDIR: see "Source freshness and receipts".
LD_LIBRARY_PATH="$HOME/.cache/wow-ui-sim-targets/slot-N/debug:LIBDIR" scripts/slot-build.py --run --retain-lease --slot N --owner lane-owner -- python3 scripts/places.py run -- PROGRAM TEST_NAME

# After an edit: the same call with `--slot N` and a new unit name (lane-2, lane-3, ...).

# End of the loop.
scripts/slot-build.py --release --slot N --owner lane-owner
```

- Do not change the owner, the worktree or the Cargo arguments before `--`: each
  change wipes the cache. Another client profile is such a change.
- A compile error keeps the cache: repair it and repeat the call. A killed build
  wipes the cache.
- Pass `--retain-lease` on every build and `--run`. Without it, the slot is
  released at the end and the cache is wiped.
- The default cap of 6 GiB is enough for Retail: Rust Fastbuild measured at most
  5,012,680,704 bytes (2026-12-30). Above the cap the oldest unit goes first, also
  if it is still in use. If `incremental_cleanup.after` in the receipt lists
  removals with the reason `cap`, raise `--incremental-cap-gib`.
- Release the slot when the loop ends or the lane waits for something else. A kept
  slot blocks other lanes. The next loop then starts with a full build.

### SSD write budget

Slot builds are the project's main source of SSD writes (2026-12-20 cgroup sample:
25.3 MB/s for this project). A full Retail test build with `--incremental` adds
about 5 GB of incremental cache (knob-trials prime: 5.05 GB). That cache is
wiped on any change of Cargo argv or feature set and on release, so a build that
is not followed by a rebuild with the same argv writes it for nothing.

- Use `--incremental` only for an edit loop: the same lane rebuilds the same
  Cargo argv in the same retained slot after an edit. Verifiers and one-shot
  gates (each profile built once) must not pass it.
- Finish all builds of one profile before switching to the next; alternating
  profiles with `--incremental` rewrites the cache at every switch.
- Build test or binary artifacts only for profiles whose executables you run.
  Use `cargo check --lib --tests` for warning-only gates; it writes metadata,
  not object code.

### Source freshness and receipts

The fixed source mount hides worktree changes from Cargo's path identity. Older
file mtimes can therefore reuse another tree's artifacts, even with incremental
compilation disabled. The helper records HEAD, a binary dirty-diff hash (including
untracked file contents), dirty paths, and per-target artifact hashes in
`slot-N/.verified-source-identity.json` only after the child exits zero and the
guard accepts. The separate `slot-N/.source-identity.json` records attempts,
including building, failed, and rejected runs; it never supplies the content or
artifact baseline. Existing attempt-only slots have no verified baseline and
receive the conservative unknown-source checks.
Before Cargo starts, every source file gets the time when its present content came
into the slot. `.source-identity.json` keeps the content hash and this time per file
and folder (`source_times`). Equal content gets the recorded time, also in another
worktree; other content and new files get the present time. So every output that is
older than the content is stale for Cargo, and unchanged crates stay compiled when a
slot changes worktree. File bytes do not change. Rules:

- Folders have times too: a build script that watches a folder sees a deleted file
  only by the time of the folder.
- A file that changes while Cargo runs loses its entry and gets a new time next.
- All files get a new time without a usable record: missing or unreadable, a killed
  build (`building`), or a rejected build (`stale-artifacts`).
- A failed build keeps its times and the certificates of the crates it compiled.
- Files that a build script writes are in the slot, not in the source: Cargo runs the
  script again when a file that it watches is newer.

Each slot has its own times, so builds of one worktree in two slots run one after the
other: the launcher locks the worktree folder until its build ends. It locks the slot
folder too, because all builds in a slot use the same records.

While Cargo runs, the launcher keeps its records in an unnamed file in the slot, not in
memory. The file ends with the process.

Clients link their units to the same unhashed outputs, such as `debug/wow-sim`. The
certificates keep one entry per feature set for these names. A dynamic library has no
features, so its entry has the name of its compiler unit.

An exact retry after a rejected build keeps the recorded times only if Cargo reported every
artifact fresh and the sole failure was an uncertified promoted dylib. The
launcher must have removed the promotion, unique unit output and fingerprint.
All three must remain absent. The verified baseline, clean worktree, input
hashes, package roots, remaining Cargo outputs and command must still match.
The retry runs the normal certification checks against the last successful
build. Mixed builds and incomplete evidence give all files a new time.

Each unit writes `slot-N/receipts/UNIT.json` with its source identity, changed
paths (`changed_paths`: files whose content differs from the last build), content changes
(`content_changed_paths`), command, result and artifact SHA256 values. Receipts
also record `dylib_sha256`, a map from slot-relative dylib path to the bytes this
build produced. Cargo writes one unhashed dylib name per profile, so a later build
with another feature set replaces the library a finished test binary loads. A
runner must check each slot-relative path in `dylib_sha256` before it starts a
unit and refuse on a hash mismatch. Put the verified library directory first in
`LD_LIBRARY_PATH`, followed by the output of `rustc --print target-libdir` of the
compiler that built the program. For Rust Fastbuild this is
`~/.cache/wow-ui-sim-compilers/fastbuild-a61aa020/lib/rustlib/x86_64-unknown-linux-gnu/lib`.
If Cargo reports `debug/libwow_ui_sim_dylib.so`, a same-named file in
`debug/deps` can belong to another build or Rust toolchain. Each unit also writes
`slot-N/receipts/UNIT.cargo.jsonl` (the complete Cargo stdout) and
`slot-N/receipts/UNIT.cargo.stderr` (the complete Cargo stderr). The receipt
records both absolute paths as `cargo_stdout_file` and `cargo_stderr_file`. These
files are the authoritative record of the build output. `--status` reads them for `BuildFinished` (presence of Cargo's
`build-finished` record), `Success` (that record's flag) and `Warnings` (count of
`compiler-message` records whose message level is `warning`). Only the newest 20
output pairs per slot are retained; earlier pairs are deleted after each build.
The command arguments are passed through unchanged and Cargo stdout is also
echoed to the unit log; Cargo stderr goes only to its file. The worker reads visible stdout for this build's Cargo
`compiler-artifact` records, without changing the submitted arguments. Use Cargo's
JSON message format to expose those records. Receipts retain the records and each
package's metadata-derived manifest-parent and path-dependency roots.

Every repo-owned compiler-artifact record is judged on its own inputs, including
libraries, binaries and tests. Ownership comes from `manifest_path` or target
`src_path` under the worktree, fixed source mount or utility mount. Registry and
Git package sources (`registry+`/`git+`) are external and excluded. Records without
ownership paths cannot prove they are external and are checked. Records whose
target kind the command does not select are not judged. An explicit `--bin`,
`--test`, `--example` or `--bench` selection (or its plural form) limits that
executable kind to matches; `--all-targets` selects everything. Libraries and
build scripts remain guarded because selected targets link them as dependencies,
and a dependency kind cannot prove direct selection. Cargo also builds bins to
provide `CARGO_BIN_EXE_<name>` for integration tests, so `--lib --test
integration` does not judge `debug/wow-sim`.

The worker snapshots Cargo `.d` dep-info before the child starts and reads it
again after the child exits.
It uses each record's `filenames` and `executable` paths to find rustc's dep-info
under `deps/` or Cargo's `build/<package>/<hash>/out/`. If Cargo reports only the
uplifted binary, the worker uses its backing executable's dep-info when the
snapshot shows a hard link. Each snapshot retains its own hard-link mapping;
other metadata hashes are not guessed by name. The uplifted binary's adjacent `.d`
is used only when no matching rustc dep-info exists. If the post-build existence
check finds a repository or generated compiler input absent, the rejection and receipt name the missing path and the selected `.d`
files that list it; later input-hash failures are reported unchanged. Each record's inputs include
only its own previous and current dep-info. No executable-to-library linkage is
guessed: Cargo fingerprints rebuild dependents when a library rebuilds. The guard
checks each library's own compiler inputs for the stale-mtime hazard. Inputs include
`include_str!`/`include_bytes!` files, not only Rust sources. Each record's
package adds its `build.rs`, `Cargo.toml`, and `Cargo.lock`, plus the workspace
`Cargo.lock`. Receipts retain these inputs as
repo-relative paths. After parsing Make escaping and line continuations, the
worker translates the slot's fixed bind prefix to the worktree recorded in the
request before resolving the filesystem path. Source input checks do not depend
on host-side links in the bind destination. The `ct-bins-slot-N` utility mount
also maps to repo-relative keys.
Inputs outside these roots are ignored. Missing or unreadable dep-info for a
repo-owned record fails closed, even with no content diff. Missing previous
dep-info is allowed when Cargo reports `fresh=false` and valid current dep-info
exists; unreadable previous dep-info still fails. Zero current repo-relative
inputs fail before package inputs are added. A content diff outside all valid
record inputs does not make any artifact stale; this includes documentation,
tools and non-embedded runtime files. Receipts record unmatched content changes
under metadata-derived package roots as informational `unread_package_paths`.
This includes unread Rust source paths and does not reject the build.

Content changes are computed from the last successfully verified source identity,
not the latest attempt or `changed_paths`. Failed and rejected builds never
advance that baseline, so retrying cannot erase a pending content diff. When the content diff intersects a
record's own inputs, Cargo must report `fresh=false`. If that record is an
executable, its SHA256 must also differ from the previous hash at the same path,
unless the only changed content inputs are `Cargo.toml` or `Cargo.lock` files:
manifest edits (dev-dependencies, workspace members, other targets) often leave
executable bytes unchanged, so `fresh=false` is enough (user decision 2026-10-29).
An unchanged executable is also accepted when another executable reported in the
same build has `fresh=false`, a changed SHA256, and inputs covering every changed
non-manifest content input read by the unchanged executable (user decision
2026-11-02). An unchanged executable is also accepted when the prior certificate
for its exact path records the current SHA256 (user decision 2026-11-05): a
comment-only edit rebuilds identical bytes, and those bytes are already certified.
Missing artifacts and artifacts with no matching prior certificate remain stale.
Otherwise the run fails with `stale artifacts`. Libraries do not require changed
hashes. A changed library or
`.rmeta` cannot certify an executable whose own inputs changed. Unreported artifacts and records with
disjoint inputs are not judged for freshness. A test-only edit therefore does not
reject an unaffected fresh bin, even within the same package. Records affected
only by `changed_paths` require `fresh=false`; executables also require a current
hash, but identical rebuilt bytes are accepted.
For a fresh artifact, a root `Cargo.lock` change does not reject reuse when its
package and transitive dependency closure is unchanged. The closure digest covers
each reachable package's name, version, source, checksum, and sorted dependency
list. The lockfile exception does not change other input checks or source times.

The slot-wide identity is only the baseline for content changes, not proof that every
cached profile or metadata hash was built from that tree. Each reported repo-owned
output also needs an `artifact_certificates` entry keyed by its exact slot-relative
output path. The certificate contains the output SHA256 and content SHA256 values
for its current normalized dep-info and package inputs. Previous-only dep-info
inputs remain in stale-decision evidence, not the rebuilt output's certificate.
Certificates for unreported
outputs retain their original input hashes across unrelated builds. A `fresh=true`
record must match its own certificate, including its complete input set and output
bytes, even when the slot-wide content diff is empty. A missing certificate fails
closed. A program that Cargo compiles for an integration test gets its certificate in that
build, although the command does not name it. Rust Fastbuild writes an rlib after its Cargo record; the worker adds the rlib that
lies beside the reported metadata. Certificates also record the lock closure digest. The digest
of a build script covers only the `build-dependencies`. The worker rereads
`Cargo.lock` for each requested repository output that reaches lock validation.
Within one certification pass it reuses a digest
only for identical lock bytes and the same package ID. It discards the cache
before the next pass. A certificate without a digest, or with another digest (launchers of
other worktrees can compute it in another way), is compared again: the worker finds the
`Cargo.lock` with the certificate's SHA256 in the Git history and computes its digest in
the present way. When no commit has that file, the fresh artifact is rejected. A changed
closure also rejects it.
For lock-closure rejections and uncertified fresh artifacts, the worker evicts the
rejected record's outputs and matching fingerprint entries and records them in
`evicted_artifacts` in the receipt. For an uplifted executable, the worker
identifies its matching hashed `deps` artifact and evicts it with its fingerprint.
An output in `build/<package>/<hash>/out/` is evicted with the `fingerprint` folder beside `out/`.
For a `build/<package>/<hash>/out/` executable, eviction requires a unique hard
link to the promoted executable and a matching `bin-<target>` marker. This lets
an old certificate that used the aggregate `.d` be replaced by a rebuilt one.
For a rejected `dylib` or `cdylib` promoted as `<profile>/lib<target>.so`, the
worker evicts the backing output and its fingerprint only when exactly one
candidate is a hard link to the promoted file and that candidate's fingerprint
contains the matching `lib-<target>` marker. Candidates are the package's
`build/<package>/<hash>/out/` units and the hashed libraries in `deps/`.
Identical bytes alone do not identify the backing output. If the fingerprint
cannot be identified, the worker deletes only the reported rejected outputs and
fails with an explicit error. It does not delete unrelated fingerprints.

Eviction does not change the certification rules or make the rejected build
acceptable. A `fresh=false` record with valid dep-info and output hashes can
establish a certificate. Changing receipt identities does not provide proof.

Directory dep-info inputs are certified as recursive content trees. Entries are
sorted by relative name and hashed with length-delimited names and content digests;
changes, additions, removals and renames below the directory change its digest.
Symlinks follow filesystem resolution, including symlink-sensitive `..` traversal;
missing targets and directory cycles fail closed. Directory digest values use a
`tree-sha256:` prefix to distinguish trees from files, including inside nested
trees. Existing file digest values are unchanged. A changed descendant also
matches the directory input in `changed_paths` checks, content-change checks and
unread-input reporting. Thus nested edits retain the changed-output-SHA
requirement for rebuilt executables, not only certificate checks for fresh reuse.

The worker hashes tracked/untracked source files, their parent directories, known
source dep-info inputs and package manifests before launching the child. Parent
snapshots cover directory inputs first named by newly generated dep-info. Shared
subtrees and files are hashed once per snapshot. It hashes each record's source inputs
again afterward and rejects changed or previously unsnapshotted source inputs.
Dep-info inputs retain `..` components through bind-prefix translation and are
resolved with `os.path.realpath(strict=False)` before classification. Source and
current-slot inputs must also exist at their unnormalized spelling after that
translation, so a removed ancestor cannot be hidden by resolution.
Inputs inside the resolved source mounts keep repo-relative certificate keys.
All other inputs anywhere inside the current slot's resolved target directory
are required to exist and are content-hashed, using resolved absolute paths as
certificate keys. This includes target-triple layouts, any `build/<package>/out/`
depth, and external symlink aliases to slot-local files. These generated inputs
can be created or replaced by the child; their final hashes must match the
certificate on fresh reuse. Resolved paths outside the source mounts and current
slot remain external, including other slots, toolchain and registry inputs. Missing current compiler inputs
fail closed. Optional absent package files are represented by null hashes. Certificates advance only with an accepted
build, alongside the verified identity. Failed or rejected attempts cannot certify
an output. All reported filenames are hashed, including untouched `.rmeta` files,
not just executables or newly modified files.

When no compiler-artifact record is visible (for example, a wrapper captures Cargo
stdout), a successful child fails closed only if the diff intersects package inputs.
A visible library-only record is checked on its own dep-info and freshness.
A hidden stream with no package-input diff does not fail. Wrappers remain supported,
but captured output or filesystem hashes cannot substitute for the missing records.
For receipt evidence, the worker still scans newly touched executables/libraries
and rehashes previous paths. Receipt, hidden, and incremental subdirectories are
excluded from discovery. Those discovered paths do not select freshness candidates.
Checks can record library artifacts without an executable. Inspect the retained
unit's terminal result as well as its receipt; launch success is not build success.

## Host selection and dependencies

`python3 scripts/build-host.py --save-build-host desktop` saves the shared default in `~/.config/game-engine/build-host`; use `local` to change it. The configured default is desktop. Explicit `--build-host` overrides it for one invocation. Host failure is an error, never a host fallback.

Shared snapshot, selection, and native execution helpers live in `/syncthing/Sync/Projects/world-of-osso/game-engine/scripts/`. Set `BUILD_HOST_SCRIPTS` to override that dependency. Desktop uses pinned Rust 1.98.1 through rustup and same-ABI native runtime dependencies; local uses installed Arch Cargo/rustc without rustup, not fallback; observed 2026-10-10: `/usr/bin/cargo` and `/usr/bin/rustc` 1.99.0 (installed state, not a local pin). Record actual `cargo -V` and `rustc -Vv` for build evidence; there is no Docker runtime or bundled ICU substitution. Existing CI/release Docker pipelines remain separate and unchanged, including the [standalone PTR ICU workflow](ptr-icu-build.md).

## Source, cache, and lifetime

Desktop source and Cargo targets persist under `~/.cache/native-builds/<key>/` on desktop. Snapshots include current working edits and selected owned compile/runtime inputs, not only committed source. `crates/` includes internal workspace packages such as the dev-only test harness: Cargo resolves their manifests even for binary-only builds. The helper is not thereby a production compilation dependency. Staged input proof (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/dev-harness-build-inputs-2026-10-11/README.md`) records missing-manifest failures and corrected local workspace resolution; it is not a desktop build/transport pass. Previously supplied files are pruned without deleting app-owned runtime directories; content changes receive fresh mtimes, including A/B/A changes. Builds do not hold a runtime lock for the app's lifetime.

Runtime Blizzard caches remain host-local and profile-scoped under `~/.cache/wow-ui-sim/blizzard-ui/<profile>/AddOns`; desktop resolves that home as `osso-test`. Host selection does not populate or migrate those caches. SSH leases control remote cleanup. Source SCP has a 60-second attempt limit and at most three transient attempts; permanent failures fail immediately.

### Local admission CPU scope

Measure CPU usage and capacity over the same cgroup scope. On October16,2026, local `agents.slice/cpu.max` was `max 100000` and main `nproc` reported32 CPUs; a measurement service with `CPUQuota=20%` reported1 from `nproc`, while `nproc --all` reported32. The then-current local capacity helper paired slice-wide CPU counters with a `nproc` denominator when the slice quota was unlimited, so a smaller polling-service quota produced a misleading `agents 9.9/1 CPU` verdict. This is not evidence that the slice has a one-core limit.

Main temporarily removed only its polling unit's quota, preserving its PID, low priority, bounded memory and normal queue/memory/pressure admission; actual build limits and guards stayed separate. The shared helper was subsequently changed by the other main session to use `getconf _NPROCESSORS_ONLN` for an unlimited host-wide slice, retiring the need for that wrapper workaround. Main inspected the changed quota expression and observed `getconf` returning32 in the same20%-quota service boundary. This is bounded source/probe evidence, not a complete shared-helper gate. Receipts: `~/.local/state/wow-ui-sim/handoff/iconbackground-capacity-scope-main-disposition.md` and `~/.local/state/wow-ui-sim/handoff/capacity-getconf-shared-fix-20261016T112030751633Z.json`. No FIFO bypass or host-slice policy change; no Cargo bottleneck or jobs12 speedup claim.

## Evidence and pending runtime proof

Main-observed evidence on October 3, 2026: actual native desktop GUI binary build passed (4m9s); headless CLI startup `--no-addons --no-saved-vars lua-errors` returned `[]`, exit 0 (`target/native-desktop-lua-errors.log`). These are bounded build/CLI observations, not full parity or warning-free acceptance.

Normal desktop GUI failed before its first frame: `target/native-desktop-gui-long.log` ends with connection reset (101) while creating the Wayland event loop. Engine `target/native-wslg-boundary.log` records the correct `/run/user/1000/wayland-0` symlink to `/mnt/wslg/runtime-dir/wayland-0`, repeated Weston SIG11 in `stderr.log`, and repeated approximately 102-second RDP peer disconnect/restart cycles. Windows msrdc ran in Session 0 while the active console was Session 1. Host compositor crash is observed; crash root cause and session causality are not established. This is not a simulator Lua/CASC/font stall. No WSL, service, or process restart was performed.

The actual local `wow-cli` helper built and printed `--help` in 0.35 seconds: bounded local CLI proof, not GUI acceptance or a local server pass. Local capability remains supported; actual local runtime acceptance is deferred, not required now for the current gate. User rejected local server build attempts; actual local server proof is deferred and its no-local-compile guard remains. Corrected source gate passed: two repaired fixtures, zero Ruff diagnostics across 14 files, and pycompile for nine changed files. The prior 94 passing fixtures retain revision-scoped credit; this is not a fresh 96-test run. Evidence: engine `target/native-migration-corrected-verify.md`. Historical focused-test/check reports are not a fresh current-tree gate. Normal desktop GUI remains unresolved; source-gate success would not complete the whole workflow.

### Measured jobs12 compile — October 10, 2026

Reported Cargo timing: **117.5 s**, optimized test-profile `--lib` + `--test integration`, revision `d80ee1b7f5fc0aed8e868c593dc84c71ca3ef817`. Library: **60.3 s** (frontend **17.09 s**, codegen **43.21 s**); distinct library-test harness: **104.3 s**; integration: **52.92 s**. Concurrent unit durations are not additive wall phases. Prior **125.2 s integration-only** measured different work/source; no normalized speedup or measured optimization is claimed.

Cargo job limit **12**, observed peak **8 concurrent Cargo units**; cgroup ceiling **12 CPUs**, consumption **985.701681 CPU-s** (~**8.39 CPUs coarse average** over 117.5 s), memory peak ~**13.45 GiB**. Process samples are partial: their elapsed clock has its own monotonic origin, with no established Cargo-start offset or compiler-phase attribution. These observations do not establish saturation or a bottleneck.

Toolchain label: **reported timing-HTML rustc 1.99.0**, not independent Rustc/ABI proof or hermetic dependency provenance. See the [existing compile brief](rust-integration-test-target-size-brief.md) and sanitized timing summary and hash receipts (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/jobs12-map-display-2026-10-10/summary.json`). Native goal remains open; this retention adds no acceptance gate.

### Mists trace compile — separate jobs12 observation

Timestamped Cargo HTML summary (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/jobs12-mists-trace-2026-10-10/summary.json`), start October10 at22:22:48UTC, independently admits **148.2s wall**, **737 units /728 fresh /9 dirty**, and a **130.25s library** (69.05s frontend +61.20s codegen). Seven final targets overlap after library completion; peak compiler-unit concurrency is **7** with jobs12. Benchmark-named bins record compilation, not benchmark execution.

The 299 CPU samples average53.1513 and peak78.5714 on Cargo's report scale; CPU-core denominator and core utilization remain unknown. Compiler version1.99.0 is HTML-recorded metadata. This HTML-only admission establishes neither invocation/source endpoints/exit status nor a controlled jobs12 speedup; earlier build evidence remains separate. Retention hash (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/jobs12-mists-trace-2026-10-10/hash-manifest.json`).

### Five-profile saved compile receipts — jobs12, different workloads

Independent compiler-message report (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/jobs12-five-profile-2026-10-10/report.md`) admits each profile's **663 artifact records:655 fresh/8 nonfresh**. Eight nonfresh targets are one library, **six binaries**, and one integration test; benchmark-named binaries were compiled, not benchmarked. Submission-to-compile-end wall seconds: Wrath190.922430, Mists106.577779, Era128.349182, Anniversary142.407461, Forever73.417071. Compile exits0; six dependency manifest deprecations each.

Features differ (including Mists prefork and Forever capabilities); recorded revisions also differ. Source/artifact admission and ordinary runtime proof remain separate. These intervals establish no CPU attribution, matched cache state, controlled speedup or whole-profile acceptance. Report hash (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/jobs12-five-profile-2026-10-10/hash-manifest.json`).

### Required unit2 builds — measured cgroup CPU window

Seven-profile cost/resource evidence (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/unit2-jobs12-2026-10-10/final-report.md`) retains already-required jobs12 builds: each663artifact records/655fresh/8nonfresh, one library+sixbins+integration. Compile intervals sum552.436541s; features/revisions/cache states differ, no controlled speedup comparison.

Actual cgroup counters yield5.70–6.45 coarse logical CPU equivalents per compile window under a12-CPU quota, including compiler/worker stream handling, not frontend/codegen or exclusive-rustc attribution. Recorded memory limit16GiB; cumulative unit peak reaches about16GiB after PTR, not per-profile peaks or proof of OOM. Throttling counters have no assigned cause. No resource-limit change or extra build experiment.

### Remaining currency profiles — bounded jobs12 observation

Saved retry2 packet (removed evidence tree; recover with `git show c011c1d95:data/patch-api/evidence/currency-seven-profile-2026-10-11/README.md#compilation-observation`) records already-required Era/Anniversary/Forever builds:131.890/135.727/143.911s submission-to-compile-end, each665 artifacts/656fresh/9nonfresh (build script, library, six bins, integration). Six dependency manifest deprecations per lane remain. These are different profile/cache workloads, not a controlled speedup comparison.

A completed19-snapshot sampler observes90.178s across late Era/early Anniversary:241.883cgroupCPU-s,2.682CPU equivalents and maximum4rustc processes sampled. Interval includes worker/linker/test work; peak is a lower bound, not actual concurrency maximum. No whole-build utilization, twelve-busy-core exclusion or causal bottleneck claim. Earlier aligned unit2/timing-HTML evidence remains separate; no extra rebuild was submitted for sampling.

### Approved dev-only generation boundary — bounded saved proof

The [harness contract](specs/prefork-test-harness.md#dev-only-automatic-harness-generation-approved-2026-10-11-verification-pending) requires automatic integration/prefork generation in an internal dev-only crate, with no test generation/watches in the root production build script. This changes cache invalidation, not native host selection or Cargo's underlying six-binary integration selection; no unsupported CLI exclusion flag is part of the change.

Source `256e54ef1` extracts generation/watches into unpublished dev-dependency `crates/test-harness`, leaving production responsibilities in root `build.rs`. Two item macros populate integration/prefork module trees; an expression macro supplies the Retail registry. Explicit workspace builds may select the helper; Cargo.lock retains its root watch.

Retained local evidence (removed evidence tree; recover with `git show c011c1d95:data/test-perf/evidence/dev-only-harness-2026-10-11/README.md`) admits Retail/Mists compile/list parity, 13 selected cases, two original Retail prefork bodies, generated-inner-byte preservation, format exit 0 and default-profile check exit 0 with existing warnings. The existing-test timestamp trial keeps the root library and six binaries fresh, rebuilding only helper library and integration; native output snapshots are unchanged.

A separate local temporary-marker discovery/execution/cleanup control passes, and cached Retail stock startup reports zero Lua errors with audio diagnostics. These results do not establish desktop cache invalidation or native-client acceptance. Changed revisions/cache graphs prohibit normalized speedup or CPU-saturation claims. Historical Mists cast-bar RED, full-suite failures, desktop GUI failure and broader handoff gaps remain open.

## Asynchronous full suite

`python3 tools/full_suite.py submit [REF] --profile PROFILE --target-dir SLOT --build-jobs 1` starts an asynchronous worker. Profiles are `retail` (default), `ptr`, `wrath`, `mists`, `wowforever`, `era`, and `anniversary`. `run` executes the worker synchronously. Both default to `origin/master`; the worker resolves REF after fetching, so pass a full SHA for revision-bound runs.

The suite flock serializes runs. Each SHA uses a detached worktree at `~/.worktrees/wow-ui-sim-fullsuite-<sha12>`. The worker rejects a mismatched or dirty worktree. It admits the explicitly selected slot through `capacity.sh`, then claims `.owner` exclusively. After the run, it moves the claim to `~/.local/state/wow-ui-sim/handoff/full-suite/<sha12>-<profile>/`. If the build unit's state remains unknown after three checks, it retains the claim, records a failure, and exits nonzero for reconciliation.

The build uses `scripts/slot-build.py` and `cargo test --no-run --all-targets --locked --offline --message-format=json`, with the selected profile features, and `prefork-full-ui` for Retail and Mists. The slot guard supplies the stable source mount, admission, artifact certification, and receipt. Only a successful service and receipt admit test execution. The integration and library binaries run for every profile; `prefork_full_ui` runs for Retail and Mists. Other profiles record it as not applicable. Test services bind the same source mount and use isolated CVar data. Build services use `MemoryMax=9G` and `MemorySwapMax=0`. Each test attempt has a private `agents-fullsuite-<id>.slice` under capacity-accounted `agents.slice`. `--test-cpus` and `--test-mem-gib` request and enforce the aggregate CPU/RAM ceilings, defaulting to 16 CPUs and 24 GiB; only lower positive overrides are supported. Swap is disabled. Capacity must report ADD both before claiming the build slot and before starting the test slice. This gate is not an exclusive host-RAM reservation. Ordinary target services retain a 9 GiB ceiling, limited further by a smaller aggregate budget.

`--build-jobs` defaults to 1. `full_suite.py` passes the number to the launcher as `slot-build.py --jobs N`, which sets exactly N Cargo jobs; a `-j` in the Cargo arguments of a lane build keeps the lane limits. `scripts/release.py --build-jobs N` passes the number on. The build has no memory limit of its own. The suite waits for the build with `slot-build.py --status`. If `capacity.sh` refuses after the build, the suite asks again for 30 minutes. `FULL_SUITE_JOBS` defaults to 16 test threads. The `wow-sim` bin test target is capped at three threads (or a lower requested `FULL_SUITE_JOBS`): its full-UI cases reached the 9G cgroup limit at 16 threads in the measured warm run.

Retail integration uses one shared work queue for the names of all `integration_NN` binaries: the lanes and the memory limit are the total for the eight, a batch uses one binary, and the result has one step `integration`. A test name in two binaries is an error. Stable `--list --format=terse` discovery supplies exact test names; the timeout re-execution conformance module runs first and alone, because its capacity fixtures acquire the exclusive workload gate and competing shared holders caused measured waits of 180–296 seconds. Remaining names are ordered by `tools/integration-costs.json` from the frozen checkout, and new tests have unit weight. Each lane pulls a small cost-bounded batch (target 20 measured seconds, at most 25 names) until the queue is empty, instead of receiving a fixed partition. Lanes therefore reuse capacity freed by a fast batch; measured static partitions left six of sixteen workers idle for hundreds of seconds.

A batch is one `systemd-run` service that executes `tools/full_suite_worker.py`. By default the whole batch runs in one native process with `--test-threads=1 --format=pretty --color=never --exact NAME...` (stable libtest; no unstable flags), and each case's wall time comes from its own completed `test NAME ... ok` line. Per-name CPU is apportioned from the batch's wait4 CPU by wall share and labelled `batch_share`. One native process per case instead costs about 0.3 s of harness startup and linking per case: a measured attempt with 11,986 launches used 2,892 extra CPU-seconds (+33%) and took longer overall, so process isolation is reserved for cases where it pays. Cases whose saved cost is at least 5 seconds, or that have a reserved memory envelope, run alone and record their own wait4 CPU and kernel memory peak (`isolated`).

`tools/grouped-fixture-families.json` lists the families verified for shared-forked fixtures. For those families the Blizzard addon harness builds the fixture once per process and runs each case's unchanged assertions in a forked child, with the bytecode cache read-only in the child. Each fixture is built on its own thread, which also forks its children: the XML template registries are thread-local and libtest runs each test on a new thread. The runner passes the list to every integration batch service as `WOW_SIM_GROUPED_FIXTURE_FAMILIES`, named with `--setenv` because `systemd-run` forwards no other caller variable. A listed family is neither isolated nor split by saved per-name cost, because each saved cost includes a fixture build: up to 60 of its unguarded names share one process. A family that is not listed builds its fixture in-process exactly as before, and `WOW_SIM_GROUPED_FIXTURE_REPORT` records each such fallback by test name. Only families with identical per-name outcomes forward, reversed and ungrouped, and a measured CPU saving, belong in that file.

`tools/integration-timeout-tests.json` marks known timeout-wrapper consumers. A guarded case may block on the global permit semaphore, so at most `min(timeout child slots, lanes − 1)` guarded batches run at once, leaving lanes for ordinary work. `WOW_SIM_TIMEOUT_CHILD_SLOTS` is set to min(6, floor(6 × CPUs / 16), floor(6 × GiB / 24)), with a minimum of two, and outside the runner the test harness uses the same rule with the processors and the free memory of the machine. The semaphore itself is unchanged and shared by all lanes.

Batch records are written to the attempt's `-timings.json` artifact; `tools/refresh_integration_costs.py` merges them into `tools/integration-costs.json` in a separate source-identified data commit. A batch that reports no outcome for a selected name is a failure, not a silent pass; `ignored, reason` lines count as ignored.

Library, prefork, and the other certified test targets run in one overlapping thread rather than after integration. While tail work is pending, integration lanes are reduced to `min(shards, floor((memory − 9 GiB) / 1.5 GiB), CPUs − 1)` and the tail thread uses the remaining CPUs; otherwise integration runs at the full worker count. Measured integration CPU was about 9.6 of 16 cores, so the reduced lane count still covers its CPU demand while the tail's measured 192 seconds disappear from the critical path.

Memory admission uses the 1.5 GiB worker share for unmeasured names and a measured envelope (plus configured headroom) once a case is recorded; the enforced aggregate slice remains the hard ceiling. Each batch service keeps the previous per-unit `MemoryMax` cap: its largest assigned measured envelope plus headroom, rounded up to GiB, with the conservative 5 GiB floor. Tail services keep the 9 GiB unit cap. The floor is required in practice: an isolated case measured at 632 MB and capped at 1 GiB was OOM-killed because it bootstraps a second full environment. `tools/integration-memory-peaks.json` stores the measured envelopes, including retained same-process context and the two observed 3 GiB OOM limits. Unknown cases therefore admit at the same 16-worker/24 GiB density as before instead of reserving every unit's 5 GiB ceiling. A budget too small for a measured single-case envelope fails explicitly before that phase starts. There is no automatic retry at a lower density: a slice or unit OOM is reported with the recorded per-name and per-batch peaks.

All metadata comes from the frozen checkout and does not add an installed runtime dependency. Result JSON records the requested budget, configured permit/lane counts, private slice, per-batch caps and final slice CPU/memory measurements.

Other profiles retain `FULL_SUITE_INTEGRATION_JOBS` (default 3): concurrent full Blizzard-UI tests (~1.1–1.5 GiB each) exceeded the 9G unit at 16 and at 6 threads and were cgroup-OOM-killed (2026-11-03). The [runtime contract](specs/necessary-suite-runtime.md) tracks the 600-second proof separately from runner unit tests. Each run records phase commands, exits, durations, failures, and `WOW_SIM_TIMEOUT_FIXTURE_CAPACITY` in an attempt receipt `~/Projects/wow/full-suite-results/<sha>-<profile>-attempt-<timestamp>.json`, with a matching log. A non-PASSED attempt exits nonzero. Pre-claim failures and an unwritable receipt store can prevent a receipt.

Only a PASSED attempt promotes `~/Projects/wow/full-suite-results/<sha>-<profile>.json`; master runs also promote the matching profile baseline. The worker stages and fsyncs both files, backs up existing files, then renames the baseline before the canonical result. The canonical rename is the commit point. A rename failure triggers rollback; a process or machine crash between the two renames is not covered by rollback. `status [REF]` displays canonical profile results, any legacy Retail result, and the latest attempt for the selected SHA. The attempt includes its status, finish timestamp, and phase inferred from recorded steps. Without REF, status selects the newest attempt, or the newest canonical result when no attempt exists; it also displays the newest PASSED canonical result if it belongs to another SHA.

For a source-bound lane inventory, set `WOW_SIM_TIMEOUT_INVENTORY` to a fresh writable file path on the integration test processes. The default is off: no output or inventory file changes. Enabled parent timeout entries append one UTF-8 test name per line, with no arguments or payloads; guarded re-exec children and nested guards do not duplicate entries. File errors fail explicitly. Regeneration intersects the observed names with stable integration discovery, sorts/deduplicates them, and records the run identity in a separate data commit; the source-outline inventory misses Rust macros and is not authoritative.

The Python tests use fake launchers and do not establish real systemd or suite behavior. Submit each profile separately against a coordinated approved slot.

Main deploys with `./deploy.sh` from the repository root (a Python installer,
not Bash). It installs only `tools/full_suite.py` as executable
`~/bin/full-suite`; no simulator build, service restart or suite submission.
Tracked edits alone do not update the installed entrypoint.

## Client tests on GitHub

The workflow `client-tests.yml` builds and runs all tests of Retail, PTR and Wrath on GitHub's machines. It starts by hand, on a push to a branch `ci/NAME`, and each Monday. These three clients need no game installation for their UI files.

`python3 tools/client_tests.py CLIENT --release --out FOLDER` does the same work here, as the gate of a release. Without `--release` the script needs the names of the tests: `python3 tools/client_tests.py CLIENT NAME... --out FOLDER`. It calls Cargo directly, so the slot rules above are not applied. `--sync` downloads the UI files first, and for Retail and PTR the [dungeon score colours](specs/dungeon-score-rarity.md). The tests get an empty data folder, so the CVars of the user do not change a result. On a machine without game fonts, set `WOW_SIM_FALLBACK_FONT` to a font as narrow as the game font, as the workflow does with Liberation Sans: the first system font can lack Latin letters, and then widths are not whole pixels.

[`tests/known-reds.tsv`](../tests/known-reds.tsv) names each test that is red now, with its client and the reason. The run is red for a red test that is not in the list, and for a line whose test passes or no longer exists. The report also names tests that say that they skipped work: they are no proof. A test that needs the pictures or fonts of a game client starts with `texture::game_client_found()`: without a client it prints `skipped, no game client` and returns, and with one it runs and can fail.

## Related

- [Build-host contract](specs/build-host.md)
- [Agent commands](../AGENTS.md#development-buildrun)
