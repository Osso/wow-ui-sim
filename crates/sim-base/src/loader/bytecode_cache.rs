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

pub const PACK_FILE: &str = "pack.bin";
// Version 3 adds the compiler identity to the existing whitelist ABI header.
pub const PACK_MAGIC: &[u8; 8] = b"WOWBC003";
pub const RILUA_COMPILER_REVISION: &str = env!("WOW_SIM_RILUA_COMPILER_REVISION");
const PACK_VERSION_END: usize = PACK_MAGIC.len() + 4;
pub const PACK_HEADER_LEN: usize = PACK_VERSION_END + RILUA_COMPILER_REVISION.len();
pub const PACK_ENTRY_HEADER_LEN: usize = 8 + 4;
const PACK_READ_BUFFER_LEN: usize = 256 * 1024;
pub const MAX_PACK_SIZE: u64 = 768 * 1024 * 1024;
static NEXT_TEMP_PACK_ID: AtomicU64 = AtomicU64::new(1);
pub static BYTECODE_CACHE_MODE: AtomicU8 = AtomicU8::new(CacheMode::WRITABLE);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheMode {
    Writable,
    ParentBypass,
    ReadOnly,
}

impl CacheMode {
    const WRITABLE: u8 = 0;
    pub const PARENT_BYPASS: u8 = 1;
    pub const READ_ONLY: u8 = 2;

    pub fn current() -> Self {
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

/// Place of the bytecode of one entry in a pack file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryLocation {
    pub offset: u64,
    pub len: u32,
}

pub type EntryIndex = HashMap<u64, EntryLocation>;

#[derive(Default)]
pub struct CacheState {
    pub initialized: bool,
    pub pack_exists: bool,
    /// The pack as this process found it. `index` belongs to this open file,
    /// not to the path, which another process can replace.
    pub pack: Option<File>,
    pub index: EntryIndex,
    /// Entries that this process stored.
    pub stored: HashMap<u64, Box<[u8]>>,
    pub read_buffer: Vec<u8>,
}

impl CacheState {
    pub fn holds_entries(&self) -> bool {
        self.pack.is_some() || !self.stored.is_empty()
    }

    pub fn memory_len(&self) -> usize {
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

pub fn cache_state() -> &'static Mutex<CacheState> {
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

pub fn content_hash_for_compiler(bytes: &[u8], chunk_name: &str, revision: &str) -> u64 {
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

pub fn pack_path() -> Option<PathBuf> {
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

pub fn ensure_loaded(state: &mut CacheState, mode: CacheMode, pack: Option<&Path>) {
    if state.initialized {
        return;
    }
    if let Some(pack) = pack {
        state.pack_exists = load_pack_from_path(state, pack, mode);
    }
    state.initialized = true;
}

pub fn load_pack_from_path(state: &mut CacheState, pack: &Path, mode: CacheMode) -> bool {
    load_pack_from_path_with_max(state, pack, MAX_PACK_SIZE, mode)
}

pub fn load_pack_from_path_with_max(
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

pub struct PackIndex {
    pub entries: EntryIndex,
    /// End of the last complete entry.
    pub valid_len: u64,
}

/// Find the entries of a pack without keeping their bytes. `None`: the header
/// is not the one of this program.
pub fn index_pack(pack: impl Read + Seek, pack_len: u64) -> std::io::Result<Option<PackIndex>> {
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

pub fn with_cached_bytecode_from_state<R>(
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

pub fn store_entry_at_path_with_max(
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

pub fn empty_pack() -> Vec<u8> {
    let mut bytes = Vec::with_capacity(PACK_HEADER_LEN);
    bytes.extend_from_slice(PACK_MAGIC);
    bytes.extend_from_slice(&WHITELIST_VERSION.to_le_bytes());
    bytes.extend_from_slice(RILUA_COMPILER_REVISION.as_bytes());
    bytes
}

pub fn append_entry_bytes(bytes: &mut Vec<u8>, hash: u64, bytecode: &[u8]) {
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

pub fn write_pack_entry(file: &mut impl Write, hash: u64, bytecode: &[u8]) -> std::io::Result<()> {
    let mut entry = Vec::with_capacity(PACK_ENTRY_HEADER_LEN + bytecode.len());
    append_entry_bytes(&mut entry, hash, bytecode);
    file.write_all(&entry)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
