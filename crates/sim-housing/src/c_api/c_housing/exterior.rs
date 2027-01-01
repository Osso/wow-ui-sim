//! Explicit exterior selections and placements; native acquisition remains unmodeled.

pub use sim_base::c_api::c_housing::exterior::ExteriorCoreFixture;
pub use sim_base::c_api::c_housing::exterior::ExteriorCoreFixtureOption;
pub use sim_base::c_api::c_housing::exterior::ExteriorFixtureOption;
pub use sim_base::c_api::c_housing::exterior::ExteriorFixturePoint;
pub use sim_base::c_api::c_housing::exterior::ExteriorSizeOption;
pub use sim_base::c_api::c_housing::exterior::ExteriorTypeOption;
pub use sim_base::c_api::c_housing::exterior::HouseExteriorState;
#[path = "exterior/runtime.rs"]
mod runtime;

pub(super) const EXTERIOR_CUSTOMIZATION_MODE: i32 = 6;

pub(crate) const MODELED: bool = cfg!(feature = "house-exterior-model");

pub(super) fn register(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    #[cfg(feature = "housing-host-state")]
    {
        let ns = crate::c_api::ensure_namespace(state, "C_HousingCustomizeMode")?;
        crate::lua_bridge::table_set_rust_fn_static(
            state,
            ns,
            "IsHouseExteriorDoorHovered",
            |s| {
                let hovered = crate::lua_api::methods::borrow_state(s)?
                    .housing
                    .exterior
                    .entry_door_hovered;
                s.push(rilua::Val::Bool(hovered));
                Ok(1)
            },
        )?;
    }
    if MODELED {
        runtime::register(state)
    } else {
        Ok(())
    }
}
