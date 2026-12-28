# Compiler-bound Lua bytecode cache

Persisted loader bytecode belongs to the exact Rilua Git revision resolved in `Cargo.lock`, as well as the simulator's slot/whitelist ABI. A compiler correction must take effect without manually clearing caches or changing a hand-maintained cache version.

## What it must do

- [ ] Rebuild compiler identity automatically when the locked Rilua Git revision changes, even when its package version does not.
- [ ] Reject a persisted pack from another or unidentified compiler before any cached chunk executes.
- [ ] Reopen same-compiler packs and replay the stored bytecode without rewriting them during read-only access.
- [ ] Ignore obsolete loose `.luac` files and unversioned/legacy keys rather than migrating or promoting unknown-compiler artifacts.
- [ ] Preserve whitelist-ABI validation, bounded pack storage, torn-entry recovery, read-only immutability and prefork cache modes.
- [ ] Give the same key to the same XML and Lua files at each start: a generated chunk contains no frame ID, no counter name, no address and no absolute path. Such values are arguments of the chunk.
- [ ] Keep only the index of the pack in memory. A hit reads its entry from the pack file that the process opened; an entry that the process stored itself comes from memory.
- [ ] At the size limit, keep one copy of each entry that is in the file at that time, also the entries of other processes. If they do not fit, keep only the new entry.
- [ ] Concurrent writable cache users must not interleave pack entries or repair a pack while another writer appends to or replaces it.

## How it works

- [`build.rs`](../../build.rs) publishes the compiler identity extracted from the locked package record.
- [`src/loader/bytecode_cache.rs`](../../src/loader/bytecode_cache.rs) owns pack validation, lookup, persistence and cache modes.
- [`src/loader/xml_lua_args.rs`](../../src/loader/xml_lua_args.rs) binds frame IDs and names as arguments of generated chunks.
- The open file stays valid when another process replaces the pack, because a replacement is a new file. No process changes the bytes of a complete entry.
- Packs from before the argument change hold chunks that no program uses again. The next Rilua revision changes the header, and the first writable start then removes the file. There is no separate cleanup.

## Implementation inventory

- `build/locked_rilua.rs` — strict extraction of the resolved Git revision from Cargo-generated lock data; malformed, missing or ambiguous identity fails explicitly.
- `build.rs` — watches `Cargo.lock` and emits the compile-time identity.
- `src/loader/bytecode_cache.rs` — compiler-bound keys/header and exact-key replay only.
- `src/loader/lua_file.rs` — addon-file cache consumer.
- `src/loader/chunk_cache.rs` — generated-chunk cache consumer.

## Tests asserting this spec

- `src/loader/bytecode_cache.rs::tests` — concrete temporary pack/loose-file fixtures, fresh cache states, actual chunk replay, read-only snapshots and existing bounds/prefork regressions.
- `src/loader/tests/generated_chunk_keys.rs` — the same XML at other frame IDs gives the same chunk keys, and the chunks act on their own frames.
- `tests/locked_rilua_identity.rs` — lock-record extraction and explicit rejection of unidentified or ambiguous compilers, in the existing grouped integration target.

## Known gaps (current cycle)

- [ ] A changed Lua or XML file leaves its old entry in the pack until the size limit or the next Rilua revision.
- [ ] Two processes that start at the same time without a cache store each entry twice. The rewrite at the size limit removes the copies.
- [ ] Parent-owned final verification and real warm-cache Ellesmere replay follow targeted implementation proof.

## Out of scope

- Package pin changes, manual deletion of user caches, new parser dependencies, generalized cache infrastructure, or legacy artifact compatibility.
- Builds without a uniquely identified Git-sourced Rilua package in `Cargo.lock`; these must fail rather than reuse unverifiable bytecode.
