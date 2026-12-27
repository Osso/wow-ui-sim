//! Addon source identity: file and chunk names, module names, and which file
//! a Lua caller came from.
//!
//! The host owns Lua values and GC roots, selects the client profile, and
//! publishes the `import` function.

mod caller;
mod import;
mod names;
mod registry;

pub use import::{ImportError, ModuleIdentity};
pub use names::{
    addon_chunk_name, addon_virtual_path, normalize_virtual_path, xml_file_chunk_name,
};
pub use registry::{ModuleEnvironment, ModuleRegistry, ModuleToken, import_error};
