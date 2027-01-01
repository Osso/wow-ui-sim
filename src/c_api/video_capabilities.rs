//! R63 video capability inputs, separate from high-resolution textures.
//!
//! Native answer tasklt-a667#110 verifies all five members in Game and Glue on
//! PTR 70668 and Forever 70707. Retail 70688 registers only spell density; the
//! other four exact members are absent, while dynamic aliases remain UNKNOWN.
//! The inspected image bytes are PTR (0, 0, 0, 0, 1), Forever (1, 1, 1, 1, 1),
//! and Retail spell density 1, in the field order below. Holding those image
//! values as environment defaults is INFERRED policy, not a live capability
//! measurement. Ordinary boolean projections are INFERRED: nonzero except for
//! the inverted outline-disabled byte. Forever's no-argument boolean shape is
//! verified; PTR return tails remain UNKNOWN. Other argument behavior is not
//! claimed. These bytes are neither CVars nor renderer/device probes.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::video_capabilities::MultisampleAntialiasingGroup;
pub use sim_base::c_api::video_capabilities::VideoCapabilityBytes;
use sim_base::c_api::video_capabilities::publishes_capabilities;
use sim_system::c_api::video_capabilities::is_outline_mode_supported;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_system::c_api::video_capabilities::register_admin;
use sim_system::c_api::video_capabilities::register_antialiasing_globals;
use sim_system::c_api::video_capabilities::register_spell_visual_density;
use sim_system::c_api::video_capabilities::register_video_capability_queries;

#[cfg(modern_retail_api)]
mod current_setting;
mod graphics;
pub use graphics::GraphicsCapabilityInputs;

mod monitors;
#[cfg(modern_retail_api)]
mod old_queries;
mod setting_options;
pub use monitors::GraphicsMonitor;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Every client except Wrath has SettingsDefinitions_Shared/Graphics.lua.
    if ACTIVE != ClientProfile::Wrath {
        monitors::register(state)?;
        graphics::register(state)?;
        setting_options::register(state)?;
        register_antialiasing_globals(state)?;
        let namespace = super::ensure_namespace(state, "C_VideoOptions")?;
        register_spell_visual_density(state, namespace)?;
    }
    if ACTIVE.shares_retail_12_api() {
        let globals = state.global;
        table_set_rust_fn_static(
            state,
            globals,
            "IsOutlineModeSupported",
            is_outline_mode_supported,
        )?;
    }
    if !publishes_capabilities() {
        return Ok(());
    }
    #[cfg(modern_retail_api)]
    {
        current_setting::register(state)?;
        old_queries::register(state)?;
    }
    // PTR and Forever keep the four queries that Retail lacks.
    if ACTIVE == ClientProfile::Retail {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_VideoOptions")?;
    register_video_capability_queries(state, namespace)
}
