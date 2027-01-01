use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_unit_aura_classification::AuraSpellClassification;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_UnitAuras")?;
    use crate::client_profile::ClientProfile;
    if matches!(
        crate::client_profile::ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
            | ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            namespace,
            "AuraIsBigDefensive",
            aura_is_big_defensive,
        )?;
    }
    #[cfg(feature = "unit-aura-queries")]
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Mists {
        table_set_rust_fn_static(state, namespace, "AuraIsPrivate", aura_is_private)?;
    }
    Ok(())
}

fn read_spell_classification(
    state: &LuaState,
    api_name: &str,
) -> LuaResult<AuraSpellClassification> {
    let Some(spell_id) = super::c_spell::read_public_spell_identifier_at(state, 1, api_name)?
    else {
        return Ok(AuraSpellClassification::default());
    };
    Ok(borrow_state(state)?
        .aura_spell_classifications
        .spells
        .get(&spell_id)
        .copied()
        .unwrap_or_default())
}

fn aura_is_big_defensive(state: &mut LuaState) -> LuaResult<u32> {
    let classification = read_spell_classification(state, "C_UnitAuras.AuraIsBigDefensive")?;
    state.push(Val::Bool(classification.is_big_defensive));
    Ok(1)
}

#[cfg(feature = "unit-aura-queries")]
fn aura_is_private(state: &mut LuaState) -> LuaResult<u32> {
    let classification = read_spell_classification(state, "C_UnitAuras.AuraIsPrivate")?;
    state.push(Val::Bool(classification.is_private));
    Ok(1)
}
