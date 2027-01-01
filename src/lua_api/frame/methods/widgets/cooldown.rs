//! Cooldown widget methods.

pub(super) use sim_frames::lua_api::frame::methods::widgets::cooldown::register_cooldown;
#[cfg(community_api)]
mod countdown_formatter;
#[cfg(community_api)]
pub(crate) use countdown_formatter::tick_countdown_formatters;
mod timing;
pub(crate) use timing::tick_cooldowns;
