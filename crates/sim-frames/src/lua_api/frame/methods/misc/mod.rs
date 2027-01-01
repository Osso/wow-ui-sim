//! rilua RustFn equivalents of the miscellaneous frame methods in `methods_misc.rs`.
//!
//! Each function signature is `pub fn name(state: &mut LuaState) -> LuaResult<u32>`
//! where the return value is the number of results pushed onto the stack.
//!
//! Methods that require mlua table/function support (frame_fields, resolve_and_extract,
//! SetToDefaults) are stubbed with a `// TODO` comment.

pub mod alpha_gradient;
pub mod attribute_stubs;
pub mod bounds;
pub mod drag_input;
pub mod draw_layer;
pub mod frame_buffer;
pub mod frame_level;
pub mod gamepad;
pub mod group_timer;
pub mod highlight;
#[cfg(not(feature = "client-wrath"))]
pub mod off_screen;
pub mod propagation;
pub mod render_layers;
pub mod secret;
