//! Arguments, returns, links and crafting events of the two profession windows.

use crate::c_api::classic_professions;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Open the window of a modeled profession. Vanilla and TBC show enchanting in
/// the craft window.
pub(crate) fn open_window(state: &mut LuaState, skill_line: u32) -> LuaResult<()> {
    let has_craft_window = cfg!(any(feature = "client-era", feature = "client-anniversary"));
    let craft = has_craft_window && skill_line == classic_professions::ENCHANTING;
    {
        let mut sim = borrow_state_mut(state)?;
        let professions = &mut sim.classic_professions;
        let (line, window) = if craft {
            (&mut professions.craft_line, &mut professions.craft)
        } else {
            (&mut professions.trade_line, &mut professions.trade)
        };
        if *line != Some(skill_line) {
            *window = Default::default();
        }
        *line = Some(skill_line);
    }
    if craft {
        fire_named_event_state(state, "CRAFT_SHOW", &[]);
    } else {
        // VERIFIED on Mists (clean room request 635): the update comes first. An open stock frame
        // ignores SHOW and takes the rows of the other profession from the update.
        fire_named_event_state(state, "TRADE_SKILL_UPDATE", &[]);
        fire_named_event_state(state, "TRADE_SKILL_SHOW", &[]);
    }
    Ok(())
}
