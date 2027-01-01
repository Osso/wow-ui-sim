use crate::lua_api::globals::combat_verbs::targeting_cursor::TargetCheck;
use crate::lua_api::globals::combat_verbs::targeting_cursor::cast_waiting;
use crate::lua_api::globals::combat_verbs::targeting_cursor::report_target_error;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::methods::borrow_state;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_quests::lua_api::globals::real::quest_spell_target::button_spell_info;
use sim_quests::lua_api::globals::real::quest_spell_target::can_target_quest;
use sim_quests::lua_api::globals::real::quest_spell_target::click_button;
use sim_quests::lua_api::globals::real::quest_spell_target::is_spell_target;
use sim_quests::lua_api::globals::real::quest_spell_target::is_valid_quest;
use sim_quests::lua_api::globals::real::quest_spell_target::push_bool;
use sim_quests::lua_api::globals::real::quest_spell_target::quest_argument;
pub(crate) use sim_quests::lua_api::globals::real::quest_spell_target::register_admin;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let globals: [(&str, rilua::RustFn); 5] = [
        ("SpellCanTargetQuest", can_target_quest),
        ("GetWorldMapActionButtonSpellInfo", button_spell_info),
        ("ClickWorldMapActionButton", click_button),
        ("IsQuestIDValidSpellTarget", is_valid_quest),
        ("UseWorldMapActionButtonSpellOnQuest", use_spell_on_quest),
    ];
    for (name, function) in globals {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

/// UNKNOWN: what the server does with the quest after the cast, so the quest does not change.
fn use_spell_on_quest(state: &mut LuaState) -> LuaResult<u32> {
    if refused_inside(state, "UseWorldMapActionButtonSpellOnQuest")? {
        return Ok(0);
    }
    let usage = "Usage: UseWorldMapActionButtonSpellOnQuest(questID)";
    let quest_id = quest_argument(state, usage)?;
    if quest_id <= 0 || borrow_state(state)?.world_map_spell.is_none() {
        return push_bool(state, false);
    }
    let valid = is_spell_target(state, quest_id)?;
    if valid {
        cast_waiting(state, None)?;
    } else {
        // INFERRED: the text of the error.
        report_target_error(state, TargetCheck::BadTarget)?;
    }
    push_bool(state, valid)
}
