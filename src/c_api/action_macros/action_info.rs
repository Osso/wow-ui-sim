//! The `GetActionInfo` values of a macro on the clients that share the Retail API.
//! VERIFIED in clean room answer 242 section 7. See `docs/specs/macro-action-showtooltip.md`.

use super::{MacroTarget, macro_at_action_slot, resolve_macro};
use crate::c_api::item_spell::selected_use_spell;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The second and the third value after `"macro"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MacroActionInfo {
    pub(crate) id: u32,
    pub(crate) subtype: &'static str,
}

/// What the macro shows, with or without `#showtooltip`. All other macros give their index
/// and an empty subtype.
pub(crate) fn macro_action_info(
    state: &mut LuaState,
    slot: u32,
    macro_index: u32,
) -> LuaResult<MacroActionInfo> {
    let body = macro_at_action_slot(&*borrow_state(state)?, slot).map(|entry| entry.body.clone());
    let target = match body {
        Some(body) => resolve_macro(state, &body)?.target(),
        None => None,
    };
    let sim = borrow_state(state)?;
    let shown = target.and_then(|target| shown_values(&sim, slot, target));
    Ok(shown.unwrap_or(MacroActionInfo {
        id: macro_index,
        subtype: "",
    }))
}

/// The native value of an item or a mount is the zero-based slot, not its ID.
fn shown_values(sim: &SimState, slot: u32, target: MacroTarget) -> Option<MacroActionInfo> {
    let (id, subtype) = match target {
        MacroTarget::Spell(spell) if is_mount_spell(sim, spell) => (slot - 1, "MOUNT"),
        MacroTarget::Spell(spell) => (spell, "spell"),
        MacroTarget::Item(item) => {
            selected_use_spell(item)?;
            (slot - 1, "item")
        }
        MacroTarget::EquipmentSet(_) => return None,
    };
    Some(MacroActionInfo { id, subtype })
}

fn is_mount_spell(sim: &SimState, spell: u32) -> bool {
    sim.world.mounts.iter().any(|mount| mount.spell_id == spell)
}
