pub(crate) use sim_base::lua_api::globals::real::interaction_dialogs::Arg;
use sim_base::lua_api::globals::real::interaction_dialogs::HAS_FULL_PAGE;
pub(crate) use sim_base::lua_api::globals::real::interaction_dialogs::fire;
pub(crate) use sim_base::lua_api::globals::real::interaction_dialogs::push_optional_string;
pub mod item_text;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use item_text::ItemText;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use item_text::{open_copied_letter, receive_letter};
