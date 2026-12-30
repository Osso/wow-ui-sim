//! `C_ZoneAbility` probe surface backed by a small mutable state table.
//!
//! Blizzard's ZoneAbility UI only needs two pieces of data in the sim:
//! the current active ability list and an icon lookup for a spell ID.
//! Tests seed the active list in the namespace state registry table.

use super::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{create_table, registry_table_or_create, table_get, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register_zone_ability_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns_ref = ensure_namespace(state, "C_ZoneAbility")?;
    ensure_zone_ability_state(state);
    table_set_rust_fn_static(state, ns_ref, "GetActiveAbilities", get_active_abilities)?;
    crate::c_api::c_zone_ability_icon::register(state)?;
    Ok(())
}

const ZONE_ABILITY_STATE_KEY: &str = "__wow_C_ZoneAbility_state";

fn ensure_zone_ability_state(state: &mut LuaState) -> Val {
    let state_table = registry_table_or_create(state, ZONE_ABILITY_STATE_KEY);
    if !matches!(
        table_get(state, state_table, "activeAbilities"),
        Val::Table(_)
    ) {
        let active_abilities = create_table(state);
        table_set(state, state_table, "activeAbilities", active_abilities);
    }
    state_table
}

fn copy_zone_ability_info(state: &mut LuaState, ability: Val) -> Val {
    let copy = create_table(state);
    for key in [
        "zoneAbilityID",
        "uiPriority",
        "spellID",
        "textureKit",
        "tutorialText",
    ] {
        let value = table_get(state, ability, key);
        if !matches!(value, Val::Nil) {
            table_set(state, copy, key, value);
        }
    }
    copy
}

fn clone_active_abilities(state: &mut LuaState, abilities: Val) -> Val {
    let clone = create_table(state);
    let mut index = 1_i64;
    loop {
        let ability = table_get_int(state, abilities, index as i32);
        if matches!(ability, Val::Nil) {
            break;
        }
        let ability_copy = copy_zone_ability_info(state, ability);
        set_table_array(state, clone, index, ability_copy);
        index += 1;
    }
    clone
}

fn get_active_abilities(state: &mut LuaState) -> LuaResult<u32> {
    let state_table = ensure_zone_ability_state(state);
    let abilities = table_get(state, state_table, "activeAbilities");
    let clone = clone_active_abilities(state, abilities);
    state.push(clone);
    Ok(1)
}

fn table_get_int(state: &LuaState, table: Val, index: i32) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|t| t.get_int(index as i64))
        .unwrap_or(Val::Nil)
}

#[cfg(all(test, not(classic_client_api)))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn active_abilities_default_to_empty_list() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let count: i32 = env
            .eval("local abilities = C_ZoneAbility.GetActiveAbilities(); return #abilities")
            .expect("active abilities should be queryable");

        assert_eq!(count, 0);
    }

    #[test]
    fn active_abilities_return_copied_seed_data() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let (count, spell_id, tutorial_text): (i32, i32, String) = env
            .eval(
                r#"
                debug.getregistry().__wow_C_ZoneAbility_state.activeAbilities = {
                    {
                        zoneAbilityID = 1,
                        uiPriority = 2,
                        spellID = 372610,
                        tutorialText = "Skyward Ascent",
                    },
                }

                local abilities = C_ZoneAbility.GetActiveAbilities()
                return #abilities, abilities[1].spellID, abilities[1].tutorialText
                "#,
            )
            .expect("seeded active abilities should be returned");

        assert_eq!(count, 1);
        assert_eq!(spell_id, 372610);
        assert_eq!(tutorial_text, "Skyward Ascent");
    }
}
