//! Tooltip state data structures.

pub(crate) use sim_base::lua_api::tooltip::COLUMN_GAP;
pub use sim_base::lua_api::tooltip::ShownItem;
pub use sim_base::lua_api::tooltip::TOOLTIP_TEXTURE_ANCHOR_ALL;
pub use sim_base::lua_api::tooltip::TOOLTIP_TEXTURE_REGION_RIGHT;
pub use sim_base::lua_api::tooltip::TooltipAttachment;
pub use sim_base::lua_api::tooltip::TooltipData;
pub use sim_base::lua_api::tooltip::TooltipLine;
pub use sim_base::lua_api::tooltip::TooltipRow;
pub use sim_base::lua_api::tooltip::TooltipRowReservation;
pub(crate) use sim_base::lua_api::tooltip::TooltipWidthRow;
pub use sim_base::lua_api::tooltip::attachment_overflow;
pub use sim_base::lua_api::tooltip::attachment_width_groups;
pub(crate) use sim_base::lua_api::tooltip::build_cursor_anchor;
pub use sim_base::lua_api::tooltip::rows_have_geometry;
pub(crate) use sim_base::lua_api::tooltip::wrath_texture_gap;
pub mod inferred;
