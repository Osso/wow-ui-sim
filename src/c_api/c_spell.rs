use super::helpers::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
pub use sim_base::c_api::c_spell::SpellTargeting;
use sim_combat::c_api::c_spell::SPELL_BOOLEAN_METHODS;
use sim_combat::c_api::c_spell::SPELL_QUERY_METHODS;
use sim_combat::c_api::c_spell::get_visibility_info;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::c_api::c_spell::is_ranged_auto_attack_spell;
pub(crate) use sim_combat::c_api::c_spell::push_present_spell_cooldown;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_spell::read_strict_spell_argument;
use sim_combat::c_api::c_spell::register_legacy_spell_queries;
use sim_combat::c_api::c_spell::register_optional_spell_queries;
use sim_combat::c_api::c_spell::register_spell_methods;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_spell::register_ui_flags_admin;

pub(crate) fn register_c_spell_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_Spell")?;
    register_optional_spell_queries(state, ns)?;
    register_spell_methods(state, ns, SPELL_QUERY_METHODS)?;
    register_spell_methods(state, ns, SPELL_BOOLEAN_METHODS)?;
    register_ranged_attack_and_visibility(state, ns)?;
    #[cfg(feature = "spell-classification-queries")]
    super::c_spell_classification::register(state)?;
    register_legacy_spell_queries(state)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod range_check;

fn register_ranged_attack_and_visibility(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        ns,
        "IsRangedAutoAttackSpell",
        is_ranged_auto_attack_spell,
    )?;
    #[cfg(ptr_forever_api)]
    table_set_rust_fn_static(
        state,
        ns,
        "PlaceTargetingSpellAtCursor",
        crate::lua_api::globals::combat_verbs::targeting_cursor::place_at_cursor,
    )?;
    // The supplied visibility query compiles independently; publication
    // retains the historical epoch for Retail/PTR and the matching Forever pin.
    use crate::client_profile::{ACTIVE, ClientProfile};
    let publishes_visibility = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => cfg!(feature = "retail-12-1-5"),
        ClientProfile::WowForever => true,
        _ => false,
    };
    if publishes_visibility {
        // PTR 70493 :657–673 and Forever 70707 :640–656 in their generated
        // SpellDocumentation.lua declare this query. Sharing inputs is INFERRED.
        table_set_rust_fn_static(state, ns, "GetVisibilityInfo", get_visibility_info)?;
    }
    Ok(())
}
