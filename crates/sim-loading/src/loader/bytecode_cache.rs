//! Lua bytecode cache for faster subsequent loads.
//!
//! Stores compiled Lua 5.1 bytecode on disk, keyed by content hash. Warm
//! startup can then skip reparsing and recompiling loader chunks entirely.
//!
//! Memory holds only an index of the pack. A hit reads its entry from the pack
//! file that this process opened, which stays readable when another process
//! replaces the pack. Entries that this process stored stay in memory.
//!
//! Pack headers validate both the locked Rilua compiler revision and the
//! simulator's slot/whitelist ABI. Compiler updates invalidate persisted code
//! automatically, including corrections that leave the bytecode format unchanged.
//! Unknown-compiler loose files and legacy cache keys are never imported.

#[cfg(test)]
use crate::lua_api::hot_literals::WHITELIST_VERSION;
use sim_base::loader::bytecode_cache::BYTECODE_CACHE_MODE;
use sim_base::loader::bytecode_cache::CacheMode;
use sim_base::loader::bytecode_cache::CacheState;
#[cfg(test)]
use sim_base::loader::bytecode_cache::EntryLocation;
#[cfg(test)]
use sim_base::loader::bytecode_cache::MAX_PACK_SIZE;
#[cfg(test)]
use sim_base::loader::bytecode_cache::PACK_ENTRY_HEADER_LEN;
#[cfg(test)]
use sim_base::loader::bytecode_cache::PACK_FILE;
#[cfg(test)]
use sim_base::loader::bytecode_cache::PACK_HEADER_LEN;
#[cfg(test)]
use sim_base::loader::bytecode_cache::PACK_MAGIC;
#[cfg(test)]
use sim_base::loader::bytecode_cache::PackIndex;
pub use sim_base::loader::bytecode_cache::PutResult;
#[cfg(test)]
use sim_base::loader::bytecode_cache::RILUA_COMPILER_REVISION;
#[cfg(test)]
use sim_base::loader::bytecode_cache::append_entry_bytes;
use sim_base::loader::bytecode_cache::cache_state;
pub use sim_base::loader::bytecode_cache::content_hash;
#[cfg(test)]
use sim_base::loader::bytecode_cache::content_hash_for_compiler;
#[cfg(test)]
use sim_base::loader::bytecode_cache::empty_pack;
#[cfg(test)]
use sim_base::loader::bytecode_cache::ensure_loaded;
#[cfg(test)]
use sim_base::loader::bytecode_cache::index_pack;
pub use sim_base::loader::bytecode_cache::is_disabled;
#[cfg(test)]
use sim_base::loader::bytecode_cache::load_pack_from_path;
#[cfg(test)]
use sim_base::loader::bytecode_cache::load_pack_from_path_with_max;
use sim_base::loader::bytecode_cache::pack_path;
pub use sim_base::loader::bytecode_cache::put;
#[cfg(test)]
use sim_base::loader::bytecode_cache::store_entry_at_path_with_max;
pub use sim_base::loader::bytecode_cache::with_cached_bytecode;
#[cfg(test)]
use sim_base::loader::bytecode_cache::with_cached_bytecode_from_state;
#[cfg(test)]
use sim_base::loader::bytecode_cache::write_pack_entry;
#[cfg(test)]
use std::io::Write;
#[cfg(test)]
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub(crate) fn enter_parent_bypass_mode() {
    BYTECODE_CACHE_MODE.store(CacheMode::PARENT_BYPASS, Ordering::Release);
}

pub(crate) fn enter_read_only_mode() {
    BYTECODE_CACHE_MODE.store(CacheMode::READ_ONLY, Ordering::Release);
}

pub(crate) fn release_prefork_parent_memory() -> Result<usize, String> {
    if is_disabled() {
        return Ok(0);
    }

    let mut state = cache_state()
        .lock()
        .map_err(|_| "release prefork bytecode cache memory: cache lock poisoned".to_string())?;
    if CacheMode::current() == CacheMode::ParentBypass {
        return seal_parent_bypass_state(&mut state);
    }
    release_loaded_pack_memory(&mut state)
}

fn seal_parent_bypass_state(state: &mut CacheState) -> Result<usize, String> {
    if state.initialized || state.holds_entries() {
        return Err(
            "release prefork bytecode cache memory: parent bypass started after cache use"
                .to_string(),
        );
    }

    state.initialized = true;
    state.pack_exists = pack_path().is_some_and(|path| path.is_file());
    Ok(0)
}

fn release_loaded_pack_memory(state: &mut CacheState) -> Result<usize, String> {
    if !state.initialized {
        return Err("release prefork bytecode cache memory: cache is not initialized".to_string());
    }
    if !state.pack_exists {
        return Err("release prefork bytecode cache memory: pack is not loaded".to_string());
    }
    if !state.holds_entries() {
        return Err(
            "release prefork bytecode cache memory: in-memory pack was already released"
                .to_string(),
        );
    }

    let released_bytes = state.memory_len();
    *state = CacheState {
        initialized: true,
        pack_exists: true,
        ..CacheState::default()
    };
    Ok(released_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Arbitrary sentinel hash used in the load-path tests. Any u64 will
    /// do; the value only exists so we can assert the entry landed at
    /// the expected offset/length in the in-memory cache state.
    const SENTINEL_HASH: u64 = 0xdead_beef_cafe_babe;

    fn synth_pack_bytes(magic: &[u8; 8], version: u32, entries: &[(u64, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(magic);
        buf.extend_from_slice(&version.to_le_bytes());
        buf.extend_from_slice(RILUA_COMPILER_REVISION.as_bytes());
        for (hash, bytecode) in entries {
            buf.extend_from_slice(&hash.to_le_bytes());
            buf.extend_from_slice(&(bytecode.len() as u32).to_le_bytes());
            buf.extend_from_slice(bytecode);
        }
        buf
    }

    fn pack_header_bytes() -> Vec<u8> {
        synth_pack_bytes(PACK_MAGIC, WHITELIST_VERSION, &[])
    }

    fn serialized_pack_len(entries: &[&[u8]]) -> u64 {
        (PACK_HEADER_LEN
            + entries
                .iter()
                .map(|entry| PACK_ENTRY_HEADER_LEN + entry.len())
                .sum::<usize>()) as u64
    }

    fn assert_cached_bytes(state: &mut CacheState, hash: u64, expected: &[u8]) {
        let equal = with_cached_bytecode_from_state(state, hash, |bytes| bytes == expected);
        assert_eq!(equal, Some(true), "cached bytes of {hash:x}");
    }

    fn index_bytes(bytes: &[u8]) -> Option<PackIndex> {
        index_pack(std::io::Cursor::new(bytes), bytes.len() as u64).expect("read pack bytes")
    }

    /// The state of a process that starts with the pack at `path`.
    fn open_state(path: &Path, mode: CacheMode) -> CacheState {
        let mut state = CacheState::default();
        ensure_loaded(&mut state, mode, Some(path));
        assert!(state.pack_exists);
        state
    }

    fn store(state: &mut CacheState, path: &Path, max: u64, hash: u64, bytes: &[u8]) -> PutResult {
        store_entry_at_path_with_max(state, path, max, CacheMode::Writable, hash, bytes)
    }

    fn compile_cache_fixture(value: &str) -> Vec<u8> {
        use rilua::LuaApiMut;
        let mut lua = rilua::Lua::new().unwrap();
        let source = format!("return {value:?}");
        let function = LuaApiMut::load_bytes(&mut lua, source.as_bytes(), "@cache-fixture")
            .expect("compile fixture");
        crate::loader::bytecode::dump_function(lua.state_mut(), &function).unwrap()
    }

    fn replay_cache_fixture(state: &mut CacheState, hash: u64) -> Option<String> {
        use rilua::LuaApiMut;
        with_cached_bytecode_from_state(state, hash, |bytes| {
            let mut lua = rilua::Lua::new().unwrap();
            let function = LuaApiMut::load_bytes(&mut lua, bytes, "@cache-fixture").unwrap();
            let values = lua.call_function(&function, &[]).unwrap();
            String::from_utf8(lua.val_as_bytes(values[0]).unwrap().to_vec()).unwrap()
        })
    }

    fn single_entry_pack(hash: u64, bytecode: &[u8]) -> Vec<u8> {
        let mut pack = empty_pack();
        write_pack_entry(&mut pack, hash, bytecode).unwrap();
        pack
    }

    #[test]
    fn compiler_identity_rejects_unversioned_pack_without_replay_or_readonly_mutation() {
        let (_dir, path) = temp_pack_path("compiler-unversioned");
        let bytecode = compile_cache_fixture("stale compiler executed");
        let hash = content_hash(b"fixture", "@cache-fixture");
        let mut old_pack = b"WOWBC002".to_vec();
        old_pack.extend_from_slice(&WHITELIST_VERSION.to_le_bytes());
        append_entry_bytes(&mut old_pack, hash, &bytecode);
        std::fs::write(&path, old_pack).unwrap();
        let before = snapshot_file(&path);

        let mut reopened = CacheState::default();
        let loaded = load_pack_from_path(&mut reopened, &path, CacheMode::ReadOnly);
        let replay = loaded
            .then(|| replay_cache_fixture(&mut reopened, hash))
            .flatten();
        assert_eq!(replay, None, "unknown compiler bytecode must never execute");
        assert!(!loaded);
        assert_eq!(snapshot_file(&path), before);
    }

    #[test]
    fn compiler_identity_rejects_different_compiler_on_reopen_and_replaces_on_write() {
        let (_dir, path) = temp_pack_path("compiler-mismatch");
        let hash = content_hash(b"fixture", "@cache-fixture");
        let stale = compile_cache_fixture("stale compiler executed");
        let mut pack = single_entry_pack(hash, &stale);
        // The previous format has no compiler identity; it must also miss.
        pack[PACK_MAGIC.len() + 4..PACK_HEADER_LEN].fill(b'0');
        std::fs::write(&path, pack).unwrap();
        let before = snapshot_file(&path);

        let mut readonly = CacheState::default();
        let loaded = load_pack_from_path(&mut readonly, &path, CacheMode::ReadOnly);
        let replay = loaded
            .then(|| replay_cache_fixture(&mut readonly, hash))
            .flatten();
        assert_eq!(replay, None, "foreign compiler chunk must not execute");
        assert_eq!(snapshot_file(&path), before);

        let mut writable = CacheState::default();
        assert!(!load_pack_from_path(
            &mut writable,
            &path,
            CacheMode::Writable
        ));
        let fresh = compile_cache_fixture("fresh compiler executed");
        assert_eq!(
            store_entry_at_path_with_max(
                &mut writable,
                &path,
                4096,
                CacheMode::Writable,
                hash,
                &fresh
            ),
            PutResult::Stored
        );
        let mut reopened = CacheState::default();
        assert!(load_pack_from_path(
            &mut reopened,
            &path,
            CacheMode::ReadOnly
        ));
        assert_eq!(
            replay_cache_fixture(&mut reopened, hash).as_deref(),
            Some("fresh compiler executed")
        );
    }

    #[test]
    fn compiler_identity_same_compiler_warm_reopen_preserves_stored_bytes() {
        let (_dir, path) = temp_pack_path("compiler-warm");
        let hash = content_hash(b"fixture", "@cache-fixture");
        let bytecode = compile_cache_fixture("same compiler warm hit");
        let mut writer = CacheState::default();
        assert_eq!(
            store_entry_at_path_with_max(
                &mut writer,
                &path,
                4096,
                CacheMode::Writable,
                hash,
                &bytecode
            ),
            PutResult::Stored
        );
        let before = snapshot_file(&path);
        let mut reader = CacheState::default();
        assert!(load_pack_from_path(&mut reader, &path, CacheMode::ReadOnly));
        assert_cached_bytes(&mut reader, hash, &bytecode);
        assert_eq!(
            replay_cache_fixture(&mut reader, hash).as_deref(),
            Some("same compiler warm hit")
        );
        assert_eq!(snapshot_file(&path), before);
    }

    #[test]
    fn compiler_identity_ignores_unversioned_loose_bytecode() {
        let (dir, path) = temp_pack_path("compiler-loose");
        let hash = content_hash(b"fixture", "@cache-fixture");
        let loose = dir.path().join(format!("{hash:016x}.luac"));
        std::fs::write(&loose, compile_cache_fixture("unversioned loose chunk")).unwrap();
        let before = snapshot_file(&loose);
        let mut reader = CacheState::default();
        ensure_loaded(&mut reader, CacheMode::ReadOnly, Some(&path));
        assert_eq!(replay_cache_fixture(&mut reader, hash), None);
        assert_eq!(snapshot_file(&loose), before);
        assert!(!path.exists());
    }

    #[test]
    fn index_pack_finds_payloads_and_keeps_no_bytes() {
        let bytes = synth_pack_bytes(
            PACK_MAGIC,
            WHITELIST_VERSION,
            &[(1, b"first"), (SENTINEL_HASH, b"xyz")],
        );
        let index = index_bytes(&bytes).expect("current header");
        assert_eq!(index.valid_len, bytes.len() as u64);
        assert_eq!(index.entries.len(), 2);
        let EntryLocation { offset, len } = index.entries[&SENTINEL_HASH];
        let offset = offset as usize;
        assert_eq!(&bytes[offset..offset + len as usize], b"xyz");

        let (_dir, path) = temp_pack_path("index-memory");
        std::fs::write(&path, single_entry_pack(1, &[7; 1 << 20])).unwrap();
        let state = open_state(&path, CacheMode::ReadOnly);
        assert!(state.memory_len() < 1024, "{}", state.memory_len());
    }

    #[test]
    fn index_pack_rejects_foreign_headers() {
        let stale_version = WHITELIST_VERSION.wrapping_add(1);
        let entries: &[(u64, &[u8])] = &[(1, b"z")];
        assert!(index_bytes(&synth_pack_bytes(PACK_MAGIC, stale_version, entries)).is_none());
        assert!(index_bytes(&synth_pack_bytes(b"WOWBC001", WHITELIST_VERSION, entries)).is_none());
        assert!(index_bytes(&pack_header_bytes()[..PACK_HEADER_LEN - 1]).is_none());
    }

    #[test]
    fn index_pack_keeps_valid_prefix_before_torn_entry() {
        let mut bytes = synth_pack_bytes(PACK_MAGIC, WHITELIST_VERSION, &[(SENTINEL_HASH, b"xyz")]);
        let complete_len = bytes.len() as u64;
        bytes.extend_from_slice(&2_u64.to_le_bytes());
        bytes.extend_from_slice(&16_u32.to_le_bytes());
        bytes.extend_from_slice(b"partial");

        let index = index_bytes(&bytes).expect("current header");
        assert_eq!(index.valid_len, complete_len);
        assert_eq!(
            index.entries.keys().copied().collect::<Vec<_>>(),
            [SENTINEL_HASH]
        );
    }

    #[test]
    fn bounded_store_rejects_oversized_pack_before_payload_read() {
        let (_temp_dir, path) = temp_pack_path("oversized-preflight");
        let mut file = std::fs::File::create(&path).expect("create sparse pack");
        file.write_all(&pack_header_bytes())
            .expect("write valid pack header");
        file.set_len(65)
            .expect("extend sparse pack beyond test limit");

        let mut state = CacheState::default();
        assert!(!load_pack_from_path_with_max(
            &mut state,
            &path,
            64,
            CacheMode::Writable
        ));
        assert!(!state.holds_entries());
        assert!(!path.exists());
    }

    #[test]
    fn bounded_store_compacts_stale_entries_before_adding_new_entry() {
        let stale_hash = 1;
        let retained_hash = 2;
        let new_hash = 3;
        let bytes = synth_pack_bytes(
            PACK_MAGIC,
            WHITELIST_VERSION,
            &[
                (stale_hash, b"stale-value"),
                (stale_hash, b"fresh-value"),
                (retained_hash, b"retained"),
            ],
        );
        let (_temp_dir, path) = temp_pack_path("bounded-compact");
        std::fs::write(&path, &bytes).expect("write stale pack");
        let mut state = open_state(&path, CacheMode::Writable);

        let max = serialized_pack_len(&[
            b"fresh-value".as_slice(),
            b"retained".as_slice(),
            b"new".as_slice(),
        ]);
        assert_eq!(
            store_entry_at_path_with_max(
                &mut state,
                &path,
                max,
                CacheMode::Writable,
                new_hash,
                b"new",
            ),
            PutResult::Stored
        );

        assert_eq!(std::fs::metadata(&path).unwrap().len(), max);
        for mut state in [state, open_state(&path, CacheMode::ReadOnly)] {
            assert_cached_bytes(&mut state, stale_hash, b"fresh-value");
            assert_cached_bytes(&mut state, retained_hash, b"retained");
            assert_cached_bytes(&mut state, new_hash, b"new");
        }
    }

    #[test]
    fn bounded_store_rebuilds_with_only_new_entry_when_unique_set_exceeds_limit() {
        let bytes = synth_pack_bytes(
            PACK_MAGIC,
            WHITELIST_VERSION,
            &[(1, b"first-value"), (2, b"second-value")],
        );
        let (_temp_dir, path) = temp_pack_path("bounded-rebuild");
        std::fs::write(&path, &bytes).expect("write existing pack");
        let mut state = open_state(&path, CacheMode::Writable);

        let max = serialized_pack_len(&[b"new-value".as_slice()]);
        assert_eq!(
            store_entry_at_path_with_max(
                &mut state,
                &path,
                max,
                CacheMode::Writable,
                3,
                b"new-value",
            ),
            PutResult::Stored
        );

        assert_eq!(std::fs::metadata(&path).unwrap().len(), max);
        let mut reopened = open_state(&path, CacheMode::ReadOnly);
        assert_eq!(reopened.index.len(), 1);
        assert_cached_bytes(&mut reopened, 3, b"new-value");
        // The process still reads the entries of the pack that it opened.
        assert_cached_bytes(&mut state, 1, b"first-value");
        assert_cached_bytes(&mut state, 3, b"new-value");
    }

    #[test]
    fn bounded_store_rejects_entry_larger_than_pack_limit() {
        let bytes = synth_pack_bytes(PACK_MAGIC, WHITELIST_VERSION, &[(1, b"old")]);
        let (_temp_dir, path) = temp_pack_path("bounded-oversized-entry");
        std::fs::write(&path, &bytes).expect("write existing pack");
        let mut state = open_state(&path, CacheMode::Writable);

        let max = (PACK_HEADER_LEN + PACK_ENTRY_HEADER_LEN + b"oversized".len() - 1) as u64;
        assert_eq!(
            store_entry_at_path_with_max(
                &mut state,
                &path,
                max,
                CacheMode::Writable,
                2,
                b"oversized",
            ),
            PutResult::Failed
        );

        assert_eq!(std::fs::read(&path).unwrap(), pack_header_bytes());
        assert!(state.stored.is_empty());
        assert!(state.pack_exists);
    }

    #[test]
    fn bounded_store_failed_append_leaves_in_memory_state_unchanged() {
        let (dir, path) = temp_pack_path("failed-append");
        std::fs::write(&path, single_entry_pack(1, b"old")).unwrap();
        let mut state = open_state(&path, CacheMode::Writable);

        assert_eq!(
            store(&mut state, dir.path(), 1024, 2, b"new"),
            PutResult::Failed
        );

        assert_cached_bytes(&mut state, 1, b"old");
        assert!(state.stored.is_empty());
        assert!(state.pack_exists);
    }

    #[test]
    fn independent_writers_preserve_complete_cache_entries() {
        let (_dir, path) = temp_pack_path("parallel-writers");
        std::fs::write(&path, empty_pack()).unwrap();
        let barrier = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            for writer in 0..4 {
                let path = &path;
                let barrier = &barrier;
                scope.spawn(move || append_cache_fixture(path, barrier, writer));
            }
        });
        let mut reopened = CacheState::default();
        assert!(load_pack_from_path(
            &mut reopened,
            &path,
            CacheMode::ReadOnly
        ));
        for writer in 0..4 {
            for entry in 0..100 {
                assert_cached_bytes(&mut reopened, writer * 100 + entry, &[writer as u8; 512]);
            }
        }
    }

    #[test]
    fn rewrite_at_the_limit_keeps_entries_of_other_writers() {
        let (_dir, path) = temp_pack_path("rewrite-other-writer");
        std::fs::write(
            &path,
            synth_pack_bytes(
                PACK_MAGIC,
                WHITELIST_VERSION,
                &[(1, b"start"), (1, b"start")],
            ),
        )
        .unwrap();
        let mut first = open_state(&path, CacheMode::Writable);
        let mut second = open_state(&path, CacheMode::Writable);
        assert_eq!(
            store(&mut second, &path, 4096, 2, b"second"),
            PutResult::Stored
        );

        let max = serialized_pack_len(&[b"start", b"second", b"first"]);
        assert_eq!(
            store(&mut first, &path, max, 3, b"first"),
            PutResult::Stored
        );

        assert_eq!(std::fs::metadata(&path).unwrap().len(), max);
        let expected: [(u64, &[u8]); 3] = [(1, b"start"), (2, b"second"), (3, b"first")];
        let mut reopened = open_state(&path, CacheMode::ReadOnly);
        for (hash, bytes) in expected {
            assert_cached_bytes(&mut reopened, hash, bytes);
        }
        // The writer whose pack was replaced reads its open file and its own entry.
        assert_cached_bytes(&mut second, 1, b"start");
        assert_cached_bytes(&mut second, 2, b"second");
    }

    #[test]
    fn a_file_that_changes_at_each_start_does_not_grow_the_pack_without_limit() {
        let (_dir, path) = temp_pack_path("changed-file");
        std::fs::write(&path, empty_pack()).unwrap();
        let max = 8 * 1024;
        for version in 0..100_u8 {
            let mut state = open_state(&path, CacheMode::Writable);
            let hash = content_hash(&[version], "@changed.lua");
            assert_eq!(
                store(&mut state, &path, max, hash, &[version; 512]),
                PutResult::Stored
            );
            assert!(std::fs::metadata(&path).unwrap().len() <= max);
            let mut next = open_state(&path, CacheMode::ReadOnly);
            assert_cached_bytes(&mut next, hash, &[version; 512]);
        }
    }

    #[test]
    fn release_drops_the_index_the_file_and_the_stored_entries() {
        let (_dir, path) = temp_pack_path("release");
        std::fs::write(&path, single_entry_pack(1, b"start")).unwrap();
        let mut state = open_state(&path, CacheMode::Writable);
        assert_eq!(
            store(&mut state, &path, 4096, 2, b"stored"),
            PutResult::Stored
        );

        assert!(release_loaded_pack_memory(&mut state).unwrap() > 0);
        assert!(!state.holds_entries());
        assert!(with_cached_bytecode_from_state(&mut state, 1, |_| ()).is_none());
        assert!(release_loaded_pack_memory(&mut state).is_err());
    }

    fn append_cache_fixture(path: &Path, barrier: &std::sync::Barrier, writer: u64) {
        let mut state = CacheState::default();
        state.pack_exists = load_pack_from_path(&mut state, path, CacheMode::Writable);
        barrier.wait();
        for entry in 0..100 {
            let result = store_entry_at_path_with_max(
                &mut state,
                path,
                MAX_PACK_SIZE,
                CacheMode::Writable,
                writer * 100 + entry,
                &[writer as u8; 512],
            );
            assert_eq!(result, PutResult::Stored);
        }
    }

    fn temp_pack_path(test_name: &str) -> (tempfile::TempDir, PathBuf) {
        let temp_dir = tempfile::Builder::new()
            .prefix(&format!("wow-ui-sim-{test_name}-"))
            .tempdir()
            .expect("create temporary pack directory");
        let path = temp_dir.path().join(PACK_FILE);
        (temp_dir, path)
    }

    #[derive(Debug, PartialEq, Eq)]
    struct FileSnapshot {
        bytes: Vec<u8>,
        len: u64,
        modified: std::time::SystemTime,
        readonly: bool,
    }

    fn snapshot_file(path: &Path) -> FileSnapshot {
        let metadata = std::fs::metadata(path).expect("read cache file metadata");
        FileSnapshot {
            bytes: std::fs::read(path).expect("read cache file bytes"),
            len: metadata.len(),
            modified: metadata
                .modified()
                .expect("read cache file modification time"),
            readonly: metadata.permissions().readonly(),
        }
    }

    fn directory_entry_names(path: &Path) -> Vec<std::ffi::OsString> {
        let mut names = std::fs::read_dir(path)
            .expect("read cache directory")
            .map(|entry| entry.expect("read cache directory entry").file_name())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn read_only_invalid_pack_is_not_removed() {
        let (_temp_dir, path) = temp_pack_path("read-only-invalid");
        std::fs::write(&path, b"invalid-pack").expect("write invalid pack");
        let before = snapshot_file(&path);
        let entries_before = directory_entry_names(path.parent().unwrap());
        let mut state = CacheState::default();

        assert!(!load_pack_from_path_with_max(
            &mut state,
            &path,
            64,
            CacheMode::ReadOnly,
        ));

        assert_eq!(snapshot_file(&path), before);
        assert_eq!(
            directory_entry_names(path.parent().unwrap()),
            entries_before
        );
    }

    #[test]
    fn read_only_oversized_pack_is_not_removed() {
        let (_temp_dir, path) = temp_pack_path("read-only-oversized");
        let mut file = std::fs::File::create(&path).expect("create oversized pack");
        file.write_all(&pack_header_bytes())
            .expect("write pack header");
        file.set_len(65).expect("extend pack beyond test limit");
        drop(file);
        let before = snapshot_file(&path);
        let entries_before = directory_entry_names(path.parent().unwrap());
        let mut state = CacheState::default();

        assert!(!load_pack_from_path_with_max(
            &mut state,
            &path,
            64,
            CacheMode::ReadOnly,
        ));

        assert_eq!(snapshot_file(&path), before);
        assert_eq!(
            directory_entry_names(path.parent().unwrap()),
            entries_before
        );
    }

    #[test]
    fn read_only_torn_pack_is_not_truncated() {
        let mut bytes = synth_pack_bytes(PACK_MAGIC, WHITELIST_VERSION, &[(1, b"complete")]);
        bytes.extend_from_slice(&2_u64.to_le_bytes());
        bytes.extend_from_slice(&16_u32.to_le_bytes());
        bytes.extend_from_slice(b"partial");
        let (_temp_dir, path) = temp_pack_path("read-only-torn");
        std::fs::write(&path, &bytes).expect("write torn pack");
        let before = snapshot_file(&path);
        let mut state = CacheState::default();

        assert!(load_pack_from_path_with_max(
            &mut state,
            &path,
            1024,
            CacheMode::ReadOnly,
        ));

        assert_cached_bytes(&mut state, 1, b"complete");
        assert_eq!(snapshot_file(&path), before);
    }

    #[test]
    fn compiler_identity_foreign_keys_in_current_pack_never_replay_or_promote() {
        let current_hash = content_hash(b"fixture", "@cache-fixture");
        let foreign_hash = content_hash_for_compiler(b"fixture", "@cache-fixture", &"0".repeat(40));
        assert_ne!(current_hash, foreign_hash);
        let stale = compile_cache_fixture("foreign compiler key executed");
        let bytes = single_entry_pack(foreign_hash, &stale);
        let (_dir, path) = temp_pack_path("compiler-foreign-key");
        std::fs::write(&path, bytes).unwrap();
        let before = snapshot_file(&path);
        for mode in [CacheMode::ReadOnly, CacheMode::Writable] {
            let mut state = CacheState::default();
            ensure_loaded(&mut state, mode, Some(&path));
            assert_eq!(replay_cache_fixture(&mut state, current_hash), None);
            assert!(!state.index.contains_key(&current_hash));
            assert_eq!(snapshot_file(&path), before);
        }
    }

    #[test]
    fn read_only_legacy_files_are_not_migrated() {
        let (temp_dir, pack) = temp_pack_path("read-only-legacy-migration");
        let legacy = temp_dir.path().join("0000000000000001.luac");
        std::fs::write(&legacy, b"legacy-bytecode").expect("write legacy cache entry");
        let legacy_before = snapshot_file(&legacy);
        let entries_before = directory_entry_names(temp_dir.path());
        let mut state = CacheState::default();

        ensure_loaded(&mut state, CacheMode::ReadOnly, Some(&pack));

        assert!(!pack.exists());
        assert_eq!(snapshot_file(&legacy), legacy_before);
        assert_eq!(directory_entry_names(temp_dir.path()), entries_before);
        assert!(state.index.is_empty());
        assert!(!state.pack_exists);
    }

    #[test]
    fn read_only_store_skips_append_replacement_and_temp_paths() {
        let (_missing_dir, missing_path) = temp_pack_path("read-only-missing-store");
        let missing_entries = directory_entry_names(missing_path.parent().unwrap());
        let mut missing_state = CacheState::default();
        assert_eq!(
            store_entry_at_path_with_max(
                &mut missing_state,
                &missing_path,
                1024,
                CacheMode::ReadOnly,
                1,
                b"new",
            ),
            PutResult::Skipped
        );
        assert!(!missing_path.exists());
        assert_eq!(
            directory_entry_names(missing_path.parent().unwrap()),
            missing_entries
        );

        let existing_bytes = synth_pack_bytes(PACK_MAGIC, WHITELIST_VERSION, &[(1, b"old")]);
        let (_existing_dir, existing_path) = temp_pack_path("read-only-existing-store");
        std::fs::write(&existing_path, &existing_bytes).expect("write existing pack");
        let existing_before = snapshot_file(&existing_path);
        let existing_entries = directory_entry_names(existing_path.parent().unwrap());
        let mut existing_state = open_state(&existing_path, CacheMode::ReadOnly);

        assert_eq!(
            store_entry_at_path_with_max(
                &mut existing_state,
                &existing_path,
                serialized_pack_len(&[b"replacement".as_slice()]),
                CacheMode::ReadOnly,
                2,
                b"replacement",
            ),
            PutResult::Skipped
        );
        assert_eq!(snapshot_file(&existing_path), existing_before);
        assert_eq!(
            directory_entry_names(existing_path.parent().unwrap()),
            existing_entries
        );
        assert_cached_bytes(&mut existing_state, 1, b"old");
        assert!(existing_state.stored.is_empty());
    }

    #[test]
    fn put_reports_stored_and_unchanged_entries() {
        let (_dir, path) = temp_pack_path("unchanged-entry");
        let hash = content_hash(b"source", "=@put-test");
        let mut state = CacheState::default();
        assert_eq!(
            store_entry_at_path_with_max(
                &mut state,
                &path,
                1024,
                CacheMode::Writable,
                hash,
                b"compiled"
            ),
            PutResult::Stored
        );
        let before = snapshot_file(&path);
        assert_eq!(
            store_entry_at_path_with_max(
                &mut state,
                &path,
                1024,
                CacheMode::Writable,
                hash,
                b"compiled"
            ),
            PutResult::Unchanged
        );
        assert_eq!(snapshot_file(&path), before);
    }
}
