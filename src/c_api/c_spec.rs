#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "client-wowforever",
    feature = "retail-12-1-5",
    modern_retail_api
))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_spec::PvpTalentInfoRecord;
pub use sim_base::c_api::c_spec::PvpTalentState;
#[cfg(modern_retail_api)]
use sim_combat::c_api::c_spec::combat_config_for_spec_group;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_combat::c_api::c_spec::get_all_selected_pvp_talent_ids;
#[cfg(feature = "client-wowforever")]
use sim_combat::c_api::c_spec::get_forever_pvp_talent_unlock_level;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_combat::c_api::c_spec::get_inspect_selected_pvp_talent;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use sim_combat::c_api::c_spec::get_pvp_talent_slot_unlock_level;
#[cfg(feature = "retail-12-1-5")]
use sim_combat::c_api::c_spec::get_pvp_talent_unlock_level;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use sim_combat::c_api::c_spec::is_pvp_talent_locked;
#[cfg(modern_retail_api)]
use sim_combat::c_api::c_spec::learn_pvp_talent;
pub use sim_combat::c_api::c_spec::player_get_timerunning_season_id;
pub use sim_combat::c_api::c_spec::player_is_timerunning;
#[cfg(feature = "retail-12-1-5")]
use sim_combat::c_api::c_spec::pvp_talent_alert_status;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_spec::register_admin;
#[cfg(modern_retail_api)]
use sim_combat::c_api::c_spec::register_c_specialization_info_class_ids;
use sim_combat::c_api::c_spec::register_c_specialization_info_inspect_method;
use sim_combat::c_api::c_spec::register_c_specialization_info_methods;
#[cfg(modern_retail_api)]
use sim_combat::c_api::c_spec::register_c_specialization_info_ptr_talent_point;
use sim_combat::c_api::c_spec::register_c_specialization_info_pvp_availability_methods;
#[cfg(modern_retail_api)]
use sim_combat::c_api::c_spec::register_c_specialization_info_selection_methods;
#[cfg(any(modern_retail_api, vanilla_client_api))]
use sim_combat::c_api::c_spec::register_c_specialization_info_talent_info;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_combat::c_api::c_spec::set_has_earned_talent_point;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
use sim_combat::c_api::c_spec::set_pvp_talent_locked;

use super::helpers::ensure_namespace;

pub fn register_c_specialization_info(state: &mut LuaState) -> LuaResult<()> {
    // Reuse the existing global table if a workaround bootstrap already created
    // it, so its gap-filler shims (pvp talents) are not clobbered by replacing
    // the table with a fresh one.
    let t_ref = ensure_namespace(state, "C_SpecializationInfo")?;
    register_c_specialization_info_methods(state, t_ref)?;
    register_c_specialization_info_profile_methods(state, t_ref)?;
    Ok(())
}

fn register_c_specialization_info_profile_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_c_specialization_info_forever_methods(state, t_ref)?;
    }
    #[cfg(any(modern_retail_api, vanilla_client_api))]
    register_c_specialization_info_talent_info(state, t_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_c_specialization_info_pvp_selection_methods(state, t_ref)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, state.global, "LearnPvpTalent", learn_pvp_talent)?;
    #[cfg(feature = "retail-12-1-5")]
    register_c_specialization_info_retail_pvp_methods(state, t_ref)?;
    register_c_specialization_info_inspect_method(state, t_ref)?;
    #[cfg(modern_retail_api)]
    register_c_specialization_info_class_ids(state, t_ref)?;
    register_c_specialization_info_pvp_availability_methods(state, t_ref)?;
    #[cfg(modern_retail_api)]
    register_c_specialization_info_selection_methods(state, t_ref)?;
    #[cfg(modern_retail_api)]
    register_c_specialization_info_ptr_talent_point(state, t_ref)?;
    Ok(())
}

#[cfg(modern_retail_api)]
pub(crate) mod forever_groups;

#[cfg(modern_retail_api)]
fn register_c_specialization_info_forever_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    // Forever SpecializationInfoDocumentation.lua:90–103,394–404.
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetCombatConfigIDForSpecGroup",
        combat_config_for_spec_group,
    )?;
    forever_groups::register(state, t_ref)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_c_specialization_info_pvp_selection_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetAllSelectedPvpTalentIDs",
        get_all_selected_pvp_talent_ids,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetInspectSelectedPvpTalent",
        get_inspect_selected_pvp_talent,
    )?;
    #[cfg(feature = "client-wowforever")]
    register_forever_pvp_methods(state, t_ref)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_pvp_methods(state: &mut LuaState, t_ref: GcRef<Table>) -> LuaResult<()> {
    super::c_tooltip_info_pvp_talent::register_slot_info(state, t_ref)?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentSlotUnlockLevel",
        get_pvp_talent_slot_unlock_level,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentUnlockLevel",
        get_forever_pvp_talent_unlock_level,
    )?;
    table_set_rust_fn_static(state, t_ref, "IsPvpTalentLocked", is_pvp_talent_locked)?;
    table_set_rust_fn_static(state, t_ref, "SetPvpTalentLocked", set_pvp_talent_locked)
}

#[cfg(feature = "retail-12-1-5")]
fn register_c_specialization_info_retail_pvp_methods(
    state: &mut LuaState,
    t_ref: GcRef<Table>,
) -> LuaResult<()> {
    super::c_tooltip_info_pvp_talent::register_slot_info(state, t_ref)?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentSlotUnlockLevel",
        get_pvp_talent_slot_unlock_level,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentAlertStatus",
        pvp_talent_alert_status,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetPvpTalentUnlockLevel",
        get_pvp_talent_unlock_level,
    )?;
    table_set_rust_fn_static(state, t_ref, "IsPvpTalentLocked", is_pvp_talent_locked)?;
    table_set_rust_fn_static(state, t_ref, "SetPvpTalentLocked", set_pvp_talent_locked)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    /// Mastery spells come from the modeled ChrSpecialization data: for the
    /// default Paladin player, spec index 2 is Protection whose mastery is
    /// Divine Bulwark (76671).
    #[test]
    fn get_specialization_mastery_spells_returns_real_spell_ids() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        if cfg!(feature = "client-wowforever") {
            // Camelot ChrSpecialization.csv: Paladin (1486) and Mage (1482)
            // have no mastery spell IDs, unlike Retail Protection.
            env.exec(
                r#"
                for _, row in ipairs({{2, 1486}, {8, 1482}}) do
                    A_Admin.SetPlayerClass(row[1])
                    assert(C_SpecializationInfo.GetSpecializationInfo(1) == row[2])
                    local spells = C_SpecializationInfo.GetSpecializationMasterySpells(1)
                    assert(type(spells) == 'table' and #spells == 0)
                end
            "#,
            )
            .unwrap();
            return;
        }

        let (count, first): (i32, i32) = env
            .eval(
                r#"
                local spells = C_SpecializationInfo.GetSpecializationMasterySpells(2)
                return #spells, spells[1]
                "#,
            )
            .expect("mastery spells should be queryable");

        assert_eq!(count, 1);
        assert_eq!(first, 76671);
    }

    /// Registering the C_SpecializationInfo namespace must merge into the
    /// existing global table rather than replace it, or the gap-filler shims
    /// installed by workaround bootstraps (pvp talents) are
    /// clobbered and Blizzard code that calls them errors at runtime.
    #[test]
    fn register_preserves_existing_specialization_info_shims() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            C_SpecializationInfo = C_SpecializationInfo or {}
            function C_SpecializationInfo.SentinelShim()
                return "kept"
            end
            "#,
        )
        .expect("install sentinel shim");

        {
            let mut lua = env.rilua_mut();
            super::register_c_specialization_info(lua.state_mut())
                .expect("register C_SpecializationInfo");
        }

        let kept: String = env
            .eval(
                r#"return (C_SpecializationInfo.SentinelShim and C_SpecializationInfo.SentinelShim()) or "lost""#,
            )
            .expect("sentinel shim should remain callable");
        assert_eq!(
            kept, "kept",
            "c_api registration clobbered a namespace shim"
        );

        let has_getspec: String = env
            .eval(r#"return type(C_SpecializationInfo.GetSpecialization)"#)
            .expect("GetSpecialization query");
        assert_eq!(
            has_getspec, "function",
            "c_api method missing after registration"
        );
    }
}
