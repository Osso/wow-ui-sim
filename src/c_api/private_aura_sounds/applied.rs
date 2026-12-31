//! `C_UnitAurasPrivate.GetAuraAppliedSoundsForSpell`: the sounds that the stock private aura
//! code of the classic clients plays for an added aura.

use super::AuraSoundRegistration;
use super::playback::TRIGGER_ADDED;
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_set_static, val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = crate::c_api::ensure_namespace(state, "C_UnitAurasPrivate")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAuraAppliedSoundsForSpell",
        applied_sounds_for_spell,
    )
}

/// INFERRED from the stock caller: one table for each registered sound, in order of registration.
fn applied_sounds_for_spell(state: &mut LuaState) -> LuaResult<u32> {
    let unit = stack_val(state, 1);
    let unit = val_to_string(state, unit).unwrap_or_default();
    let spell = stack_val(state, 2);
    let list = create_table(state);
    state.push(list);
    for (index, sound) in registered_sounds(state, &unit, spell)?.iter().enumerate() {
        let record = sound_record(state, sound);
        set_table_array(state, list, index as i64 + 1, record);
    }
    Ok(1)
}

fn registered_sounds(
    state: &LuaState,
    unit: &str,
    spell: Val,
) -> LuaResult<Vec<AuraSoundRegistration>> {
    let sim = borrow_state(state)?;
    let mut sounds: Vec<_> = sim
        .private_aura_sound_registrations
        .registrations
        .iter()
        .filter(|(_, sound)| sound.trigger == TRIGGER_ADDED && sound.unit_token == unit)
        .filter(|(_, sound)| spell == Val::Num(f64::from(sound.spell_id)))
        .collect();
    sounds.sort_unstable_by_key(|(id, _)| **id);
    Ok(sounds.into_iter().map(|(_, sound)| sound.clone()).collect())
}

fn sound_record(state: &mut LuaState, sound: &AuraSoundRegistration) -> Val {
    let record = create_table(state);
    if let Some(name) = &sound.sound_file_name {
        let name = create_string(state, name);
        table_set_static(state, record, "soundFileName", name);
    }
    if let Some(id) = sound.sound_file_id {
        table_set_static(state, record, "soundFileID", Val::Num(f64::from(id)));
    }
    if let Some(channel) = &sound.output_channel {
        let channel = create_string(state, channel);
        table_set_static(state, record, "outputChannel", channel);
    }
    record
}
