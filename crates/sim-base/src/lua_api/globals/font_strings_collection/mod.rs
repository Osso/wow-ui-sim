//! rilua RustFn equivalents of font_api, strings/mod, and c_collection_api globals.
//!
//! Each section mirrors the mlua original but targets the rilua VM:
//! - Plain `fn(&mut LuaState) -> LuaResult<u32>` (or non-capturing closures that
//!   coerce to that) for state-free helpers.
//! - `borrow_state` / `borrow_state_mut` for SimState access inside RustFns.
//! - `TableBuilder` for namespace tables (C_*).
//! - `LuaApiMut::register_function` for top-level globals.
//!
//! # TODOs
//! - `CopyFontObject`: cycle-safe property copy.
//! - `GetFontInfo`: resolve font object from name or table arg.
//! - `CreateFontFamily`: extract first member's file/height/flags.
//! - Keybinding functions: wire up to `keybindings` module on SimState.
//! - `register_rilua_item_quality_colors`: iterate `ITEM_QUALITY_COLORS_DATA`.
//! - `register_rilua_class_name_tables`: iterate `CLASS_NAMES_DATA`.
//! - `register_rilua_icon_list`: iterate `ICON_LIST_DATA`.
//! - `C_PetJournal::GetPetInfoByPetID / GetPetInfoBySpeciesID`: lookup by ID.

pub mod colors;
pub mod fonts;
pub mod mount_journal;
