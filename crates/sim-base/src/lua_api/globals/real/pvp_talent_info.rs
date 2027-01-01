use rilua::Val;
use rilua::vm::state::LuaState;
const PVP_TALENT_INFO_BY_ID_RETURN_COUNT: u32 = 11;

pub fn push_pvp_talent_info_by_id_result(
    state: &mut LuaState,
    record: &crate::c_api::c_spec::PvpTalentInfoRecord,
) -> u32 {
    let name = Val::Str(state.gc.intern_string(record.name.as_bytes()));
    for value in [
        Val::Num(f64::from(record.talent_id)),
        name,
        record
            .icon
            .map_or(Val::Nil, |icon| Val::Num(f64::from(icon))),
        Val::Bool(record.selected),
        Val::Bool(record.available),
        Val::Num(f64::from(record.spell_id)),
        record.unlocked.map_or(Val::Nil, Val::Bool),
        Val::Num(f64::from(record.tier)),
        Val::Num(f64::from(record.column)),
        Val::Bool(record.known),
        Val::Bool(record.granted_by_aura),
    ] {
        state.push(value);
    }
    PVP_TALENT_INFO_BY_ID_RETURN_COUNT
}
