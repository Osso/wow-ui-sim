//! GameTooltip widget methods.

mod attachments;
pub mod compare;
pub mod content;
#[cfg(classic_client_api)]
pub mod engraving;
pub mod health_bar;
pub mod line_data;
pub mod line_frames;
pub mod merchant_loot;
#[cfg(feature = "client-mists")]
pub mod mists_glyphs;
pub mod native_setters;
pub mod owner;
pub mod panel_rows;
pub mod pet_totem;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod profession;
pub mod quest;
mod row_textures;
mod rows;
pub mod shown_item;
mod sizing;
mod template_textures;
pub mod text_markup;
#[cfg(not(modern_retail_api))]
pub mod tracking;
pub(crate) use attachments::release_tooltip_attachments;
pub(crate) use health_bar::find_health_bar;
pub(crate) use health_bar::hide_health_bar;
pub(crate) use line_data::{set_line_secret_origin, sync_tooltip_title};
pub(crate) use owner::clear_tooltip_for_hide;
pub(crate) use sizing::{
    anchor_tooltip_lines, size_tooltip_on_native_trigger, size_wrath_tooltip_on_show,
};
mod wrath;

use self::content::*;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Tooltip side of the shared `SetUnit` name; dispatched by `widgets::set_unit`.
pub(super) fn set_tooltip_unit(state: &mut LuaState) -> LuaResult<u32> {
    set_unit(state)
}
