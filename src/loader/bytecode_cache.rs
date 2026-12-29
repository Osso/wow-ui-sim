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

use crate::lua_api::hot_literals::WHITELIST_VERSION;
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::ffi::OsStr;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{BufReader, BufWriter, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

const PACK_FILE: &str = "pack.bin";
// Version 3 adds the compiler identity to the existing whitelist ABI header.
const PACK_MAGIC: &[u8; 8] = b"WOWBC003";
const RILUA_COMPILER_REVISION: &str = env!("WOW_SIM_RILUA_COMPILER_REVISION");
const PACK_VERSION_END: usize = PACK_MAGIC.len() + 4;
const PACK_HEADER_LEN: usize = PACK_VERSION_END + RILUA_COMPILER_REVISION.len();
const PACK_ENTRY_HEADER_LEN: usize = 8 + 4;
const PACK_READ_BUFFER_LEN: usize = 256 * 1024;
const MAX_PACK_SIZE: u64 = 768 * 1024 * 1024;
static NEXT_TEMP_PACK_ID: AtomicU64 = AtomicU64::new(1);
static BYTECODE_CACHE_MODE: AtomicU8 = AtomicU8::new(CacheMode::WRITABLE);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CacheMode {
    Writable,
    ParentBypass,
    ReadOnly,
}

impl CacheMode {
    const WRITABLE: u8 = 0;
    const PARENT_BYPASS: u8 = 1;
    const READ_ONLY: u8 = 2;

    fn current() -> Self {
        match BYTECODE_CACHE_MODE.load(Ordering::Acquire) {
            Self::WRITABLE => Self::Writable,
            Self::PARENT_BYPASS => Self::ParentBypass,
            Self::READ_ONLY => Self::ReadOnly,
            value => panic!("invalid bytecode cache mode {value}"),
        }
    }

    fn allows_reads(self) -> bool {
        self != Self::ParentBypass
    }

    fn allows_writes(self) -> bool {
        self == Self::Writable
    }
}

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

/// Place of the bytecode of one entry in a pack file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EntryLocation {
    offset: u64,
    len: u32,
}

type EntryIndex = HashMap<u64, EntryLocation>;

#[derive(Default)]
struct CacheState {
    initialized: bool,
    pack_exists: bool,
    /// The pack as this process found it. `index` belongs to this open file,
    /// not to the path, which another process can replace.
    pack: Option<File>,
    index: EntryIndex,
    /// Entries that this process stored.
    stored: HashMap<u64, Box<[u8]>>,
    read_buffer: Vec<u8>,
}

impl CacheState {
    fn holds_entries(&self) -> bool {
        self.pack.is_some() || !self.stored.is_empty()
    }

    fn memory_len(&self) -> usize {
        let stored: usize = self.stored.values().map(|bytes| bytes.len()).sum();
        let index = self.index.len() * size_of::<(u64, EntryLocation)>();
        index + stored + self.read_buffer.capacity()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PutResult {
    Stored,
    Unchanged,
    Skipped,
    Failed,
}

fn cache_state() -> &'static Mutex<CacheState> {
    static STATE: OnceLock<Mutex<CacheState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(CacheState::default()))
}

/// Check if bytecode caching is disabled.
/// Result is cached after first check.
pub fn is_disabled() -> bool {
    static DISABLED: OnceLock<bool> = OnceLock::new();
    *DISABLED.get_or_init(|| {
        if let Ok(enable) = std::env::var("WOW_SIM_ENABLE_BYTECODE_CACHE") {
            return !(enable == "1" || enable.eq_ignore_ascii_case("true"));
        }

        std::env::var("WOW_SIM_DISABLE_BYTECODE_CACHE")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

/// Compute a cache key from file content and chunk name.
pub fn content_hash(bytes: &[u8], chunk_name: &str) -> u64 {
    content_hash_for_compiler(bytes, chunk_name, RILUA_COMPILER_REVISION)
}

fn content_hash_for_compiler(bytes: &[u8], chunk_name: &str, revision: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    chunk_name.hash(&mut hasher);
    WHITELIST_VERSION.hash(&mut hasher);
    revision.hash(&mut hasher);
    hasher.finish()
}

fn cache_dir() -> Option<PathBuf> {
    Some(
        dirs::cache_dir()?
            .join("wow-ui-sim")
            .join("lua-bytecode")
            .join(cache_namespace()),
    )
}

fn cache_namespace() -> String {
    cache_namespace_for_manifest(env!("WOW_UI_SIM_SOURCE_ROOT"))
}

fn cache_namespace_for_manifest(manifest_dir: &str) -> String {
    let mut hasher = DefaultHasher::new();
    manifest_dir.hash(&mut hasher);
    format!("worktree-{:016x}", hasher.finish())
}

fn pack_path() -> Option<PathBuf> {
    Some(cache_dir()?.join(PACK_FILE))
}

/// Load cached bytecode and pass it to a callback.
///
/// Only exact keys of a compiler-validated pack hit.
pub fn with_cached_bytecode<R>(hash: u64, callback: impl FnOnce(&[u8]) -> R) -> Option<R> {
    let mode = CacheMode::current();
    if !mode.allows_reads() {
        return None;
    }

    let mut state = cache_state().lock().ok()?;
    let path = pack_path();
    ensure_loaded(&mut state, mode, path.as_deref());
    with_cached_bytecode_from_state(&mut state, hash, callback)
}

/// Save compiled bytecode to cache.
pub fn put(hash: u64, bytecode: &[u8]) -> PutResult {
    let mode = CacheMode::current();
    if !mode.allows_writes() {
        return PutResult::Skipped;
    }

    let mut state = match cache_state().lock() {
        Ok(state) => state,
        Err(_) => return PutResult::Failed,
    };
    let path = pack_path();
    ensure_loaded(&mut state, mode, path.as_deref());

    let Some(path) = path else {
        return PutResult::Failed;
    };
    store_entry_at_path_with_max(&mut state, &path, MAX_PACK_SIZE, mode, hash, bytecode)
}

fn ensure_loaded(state: &mut CacheState, mode: CacheMode, pack: Option<&Path>) {
    if state.initialized {
        return;
    }
    if let Some(pack) = pack {
        state.pack_exists = load_pack_from_path(state, pack, mode);
    }
    state.initialized = true;
}

fn load_pack_from_path(state: &mut CacheState, pack: &Path, mode: CacheMode) -> bool {
    load_pack_from_path_with_max(state, pack, MAX_PACK_SIZE, mode)
}

fn load_pack_from_path_with_max(
    state: &mut CacheState,
    pack: &Path,
    max_pack_size: u64,
    mode: CacheMode,
) -> bool {
    let _writer_lock = if mode.allows_writes() {
        let Ok(lock) = lock_pack(pack) else {
            return false;
        };
        Some(lock)
    } else {
        None
    };
    load_pack_unlocked(state, pack, max_pack_size, mode)
}

fn load_pack_unlocked(
    state: &mut CacheState,
    path: &Path,
    max_pack_size: u64,
    mode: CacheMode,
) -> bool {
    let Ok((pack, pack_len)) = open_pack(path) else {
        return false;
    };
    let index = if pack_len > max_pack_size {
        Ok(None)
    } else {
        index_pack(&pack, pack_len)
    };
    match index {
        Ok(Some(index)) => {
            if index.valid_len < pack_len && mode.allows_writes() {
                let _ = truncate_pack(path, index.valid_len);
            }
            state.pack = Some(pack);
            state.index = index.entries;
            return true;
        }
        Ok(None) => remove_unusable_pack(pack, path, mode),
        Err(_) => {}
    }
    false
}

/// A pack that is too large, or has another format, slot ABI or compiler
/// revision, is never replayed. The next write starts a clean file.
fn remove_unusable_pack(pack: File, path: &Path, mode: CacheMode) {
    drop(pack);
    if mode.allows_writes() {
        let _ = std::fs::remove_file(path);
    }
}

fn open_pack(pack: &Path) -> std::io::Result<(File, u64)> {
    let file = File::open(pack)?;
    let len = file.metadata()?.len();
    Ok((file, len))
}

struct PackIndex {
    entries: EntryIndex,
    /// End of the last complete entry.
    valid_len: u64,
}

/// Find the entries of a pack without keeping their bytes. `None`: the header
/// is not the one of this program.
fn index_pack(pack: impl Read + Seek, pack_len: u64) -> std::io::Result<Option<PackIndex>> {
    if pack_len < PACK_HEADER_LEN as u64 {
        return Ok(None);
    }
    let mut reader = BufReader::with_capacity(PACK_READ_BUFFER_LEN, pack);
    let mut header = [0; PACK_HEADER_LEN];
    reader.read_exact(&mut header)?;
    if header.as_slice() != empty_pack() {
        return Ok(None);
    }
    index_entries(&mut reader, pack_len).map(Some)
}

fn index_entries(
    reader: &mut BufReader<impl Read + Seek>,
    pack_len: u64,
) -> std::io::Result<PackIndex> {
    let mut entries = EntryIndex::new();
    let mut valid_len = PACK_HEADER_LEN as u64;
    while valid_len + PACK_ENTRY_HEADER_LEN as u64 <= pack_len {
        let (hash, len) = read_entry_header(reader)?;
        let offset = valid_len + PACK_ENTRY_HEADER_LEN as u64;
        let end = offset + u64::from(len);
        if end > pack_len {
            break;
        }
        entries.insert(hash, EntryLocation { offset, len });
        reader.seek_relative(i64::from(len))?;
        valid_len = end;
    }
    Ok(PackIndex { entries, valid_len })
}

fn read_entry_header(reader: &mut impl Read) -> std::io::Result<(u64, u32)> {
    let mut hash = [0; 8];
    let mut len = [0; 4];
    reader.read_exact(&mut hash)?;
    reader.read_exact(&mut len)?;
    Ok((u64::from_le_bytes(hash), u32::from_le_bytes(len)))
}

/// Fill `buffer` from `offset` without use of the file position, which forked
/// processes share.
#[cfg(unix)]
fn read_exact_at(file: &File, buffer: &mut [u8], offset: u64) -> std::io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, buffer, offset)
}

#[cfg(windows)]
fn read_exact_at(file: &File, mut buffer: &mut [u8], mut offset: u64) -> std::io::Result<()> {
    while !buffer.is_empty() {
        let read = std::os::windows::fs::FileExt::seek_read(file, buffer, offset)?;
        if read == 0 {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        buffer = &mut buffer[read..];
        offset += read as u64;
    }
    Ok(())
}

fn with_cached_bytecode_from_state<R>(
    state: &mut CacheState,
    hash: u64,
    callback: impl FnOnce(&[u8]) -> R,
) -> Option<R> {
    if let Some(bytecode) = state.stored.get(&hash) {
        return Some(callback(bytecode));
    }
    let EntryLocation { offset, len } = *state.index.get(&hash)?;
    state.read_buffer.resize(len as usize, 0);
    read_exact_at(state.pack.as_ref()?, &mut state.read_buffer, offset).ok()?;
    Some(callback(&state.read_buffer))
}

fn store_entry_at_path_with_max(
    state: &mut CacheState,
    path: &Path,
    max_pack_size: u64,
    mode: CacheMode,
    hash: u64,
    bytecode: &[u8],
) -> PutResult {
    if !mode.allows_writes() {
        return PutResult::Skipped;
    }
    if cached_bytes_equal(state, hash, bytecode) {
        return PutResult::Unchanged;
    }

    let Ok(_writer_lock) = lock_pack(path) else {
        return PutResult::Failed;
    };
    if !state.pack_exists && path.is_file() {
        state.pack_exists = load_pack_unlocked(state, path, max_pack_size, mode);
    }
    store_entry_unlocked(state, path, max_pack_size, hash, bytecode)
}

fn store_entry_unlocked(
    state: &mut CacheState,
    path: &Path,
    max_pack_size: u64,
    hash: u64,
    bytecode: &[u8],
) -> PutResult {
    let Some(new_pack_len) = single_entry_pack_len(bytecode.len()) else {
        return PutResult::Failed;
    };
    if new_pack_len > max_pack_size {
        return reject_oversized_entry(state, path);
    }

    let written = if state.pack_exists {
        append_or_rewrite_pack(path, max_pack_size, hash, bytecode)
    } else {
        atomic_write_pack(path, |file| {
            file.write_all(&empty_pack())?;
            write_pack_entry(file, hash, bytecode)
        })
    };
    if written.is_err() {
        return PutResult::Failed;
    }
    state.pack_exists = true;
    state.stored.insert(hash, bytecode.into());
    PutResult::Stored
}

fn reject_oversized_entry(state: &mut CacheState, path: &Path) -> PutResult {
    if atomic_write_pack(path, |file| file.write_all(&empty_pack())).is_ok() {
        state.pack_exists = true;
    }
    PutResult::Failed
}

fn append_or_rewrite_pack(
    path: &Path,
    max_pack_size: u64,
    hash: u64,
    bytecode: &[u8],
) -> std::io::Result<()> {
    if read_projected_append_len(path, bytecode.len())? <= max_pack_size {
        return append_pack_entry(path, hash, bytecode);
    }
    rewrite_full_pack_for_entry(path, max_pack_size, hash, bytecode)
}

/// Keep one copy of each entry that is in the file now, which includes the
/// entries of other processes. If they do not fit, keep only the new entry.
fn rewrite_full_pack_for_entry(
    path: &Path,
    max_pack_size: u64,
    hash: u64,
    bytecode: &[u8],
) -> std::io::Result<()> {
    let (pack, pack_len) = open_pack(path)?;
    let mut kept = index_pack(&pack, pack_len)?
        .map(|index| index.entries)
        .unwrap_or_default();
    kept.remove(&hash);
    if compacted_pack_len(&kept, bytecode.len()).is_none_or(|len| len > max_pack_size) {
        kept.clear();
    }
    atomic_write_pack(path, |file| {
        file.write_all(&empty_pack())?;
        copy_entries(&pack, &kept, file)?;
        write_pack_entry(file, hash, bytecode)
    })
}

fn copy_entries(pack: &File, entries: &EntryIndex, out: &mut impl Write) -> std::io::Result<()> {
    let mut entries: Vec<_> = entries.iter().collect();
    entries.sort_unstable_by_key(|(_, location)| location.offset);
    let mut bytecode = Vec::new();
    for (hash, location) in entries {
        bytecode.resize(location.len as usize, 0);
        read_exact_at(pack, &mut bytecode, location.offset)?;
        write_pack_entry(out, *hash, &bytecode)?;
    }
    Ok(())
}

fn cached_bytes_equal(state: &mut CacheState, hash: u64, bytecode: &[u8]) -> bool {
    with_cached_bytecode_from_state(state, hash, |cached| cached == bytecode).unwrap_or(false)
}

fn read_projected_append_len(path: &Path, bytecode_len: usize) -> std::io::Result<u64> {
    let current_len = std::fs::metadata(path)?.len();
    serialized_entry_len(bytecode_len)
        .and_then(|entry_len| current_len.checked_add(entry_len))
        .ok_or_else(|| std::io::Error::other("bytecode cache pack length overflows"))
}

fn single_entry_pack_len(bytecode_len: usize) -> Option<u64> {
    (PACK_HEADER_LEN as u64).checked_add(serialized_entry_len(bytecode_len)?)
}

fn serialized_entry_len(bytecode_len: usize) -> Option<u64> {
    u64::try_from(bytecode_len)
        .ok()?
        .checked_add(PACK_ENTRY_HEADER_LEN as u64)
}

fn compacted_pack_len(kept: &EntryIndex, bytecode_len: usize) -> Option<u64> {
    kept.values()
        .try_fold(single_entry_pack_len(bytecode_len)?, |total, location| {
            total.checked_add(serialized_entry_len(location.len as usize)?)
        })
}

fn append_pack_entry(path: &Path, hash: u64, bytecode: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
    let original_len = file.metadata()?.len();
    let result = write_pack_entry(&mut file, hash, bytecode);
    if result.is_err() {
        drop(file);
        let _ = truncate_pack(path, original_len);
    }
    result
}

fn empty_pack() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(PACK_HEADER_LEN);
    bytes.extend_from_slice(PACK_MAGIC);
    bytes.extend_from_slice(&WHITELIST_VERSION.to_le_bytes());
    bytes.extend_from_slice(RILUA_COMPILER_REVISION.as_bytes());
    bytes
}

fn append_entry_bytes(bytes: &mut Vec<u8>, hash: u64, bytecode: &[u8]) {
    bytes.extend_from_slice(&hash.to_le_bytes());
    bytes.extend_from_slice(&(bytecode.len() as u32).to_le_bytes());
    bytes.extend_from_slice(bytecode);
}

fn atomic_write_pack(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> std::io::Result<()>,
) -> std::io::Result<()> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let temp_id = NEXT_TEMP_PACK_ID.fetch_add(1, Ordering::Relaxed);
    let file_name = path
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or(PACK_FILE);
    let temp_path = parent.join(format!(".{file_name}.tmp-{}-{temp_id}", std::process::id()));

    let result = (|| {
        let mut file = BufWriter::new(File::create_new(&temp_path)?);
        write(&mut file)?;
        file.into_inner()?.sync_all()?;
        std::fs::rename(&temp_path, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp_path);
    }
    result
}

fn truncate_pack(path: &Path, len: u64) -> std::io::Result<()> {
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)?
        .set_len(len)
}

// Lock a stable sibling, not the pack inode (compaction replaces that inode).
fn lock_pack(path: &Path) -> std::io::Result<File> {
    if path.is_dir() {
        return Err(std::io::Error::other("cache pack path is a directory"));
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent)?;
    let lock = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(parent.join("pack.lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn write_pack_entry(file: &mut impl Write, hash: u64, bytecode: &[u8]) -> std::io::Result<()> {
    let mut entry = Vec::with_capacity(PACK_ENTRY_HEADER_LEN + bytecode.len());
    append_entry_bytes(&mut entry, hash, bytecode);
    file.write_all(&entry)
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
    fn content_hash_changes_with_whitelist_version() {
        let base = content_hash(b"abc", "=@chunk");
        let mut hasher = DefaultHasher::new();
        b"abc".hash(&mut hasher);
        "=@chunk".hash(&mut hasher);
        WHITELIST_VERSION.wrapping_add(1).hash(&mut hasher);
        let stale = hasher.finish();
        assert_ne!(base, stale);
    }

    #[test]
    fn cache_namespace_distinguishes_parallel_worktrees() {
        let retail = cache_namespace_for_manifest("/syncthing/Sync/Projects/wow/wow-ui-sim");
        let classic =
            cache_namespace_for_manifest("/syncthing/Sync/Projects/wow/wow-ui-sim-classic");

        assert_ne!(retail, classic);
        assert!(retail.starts_with("worktree-"));
        assert!(classic.starts_with("worktree-"));
    }

    #[test]
    fn max_pack_size_allows_full_addon_warm_cache() {
        let full_addon_pack_budget = 512 * 1024 * 1024;

        assert!(
            MAX_PACK_SIZE >= full_addon_pack_budget,
            "a stock Retail start stores 21 MiB; the cap must also hold addons and other clients"
        );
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
