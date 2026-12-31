//! The action slot argument of the `C_ActionBar` queries (clean room answers 224 and 234).
//! See `docs/specs/action-count-outputs.md`.

use super::action_button_hover::read_converted_slot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The number of action slots. VERIFIED on Retail, PTR, Forever and Mists; INFERRED on Era,
/// Anniversary and Wrath.
pub(crate) const ACTION_SLOT_COUNT: u32 = match ACTIVE {
    ClientProfile::Ptr | ClientProfile::WowForever => 408,
    _ => 228,
};

/// The texts in the argument errors of one query.
pub(crate) struct SlotQuery {
    /// `?` for a query that the client runs in a protected call (INFERRED).
    name: &'static str,
    usage: &'static str,
}

// VERIFIED: the usage texts on Retail, PTR, Forever and Mists (clean room answers 224 and 234).
// INFERRED on Era and Anniversary.
pub(crate) const DISPLAY_COUNT: SlotQuery = SlotQuery {
    name: "?",
    usage: "Usage: local displayCount = C_ActionBar.GetActionDisplayCount(actionID [, maxDisplayCount, replacementString])",
};
#[cfg(feature = "client-ptr")]
pub(crate) const TYPE_RESTRICTION: SlotQuery = SlotQuery {
    name: "GetSpellTypeRestrictionForAction",
    usage: "Usage: local restrictionType = C_ActionBar.GetSpellTypeRestrictionForAction(actionID)",
};
pub(crate) const USE_COUNT: SlotQuery = SlotQuery {
    name: "GetActionUseCount",
    usage: "Usage: local count = C_ActionBar.GetActionUseCount(actionID)",
};
// INFERRED: the texts, from the documentation of the client and the queries above.
pub(crate) const CONSUMABLE: SlotQuery = SlotQuery {
    name: "IsConsumableAction",
    usage: "Usage: local isConsumableAction = C_ActionBar.IsConsumableAction(actionID)",
};
pub(crate) const STACKABLE: SlotQuery = SlotQuery {
    name: "IsStackableAction",
    usage: "Usage: local isStackableAction = C_ActionBar.IsStackableAction(actionID)",
};
pub(crate) const COOLDOWN: SlotQuery = SlotQuery {
    name: "?",
    usage: "Usage: local cooldownInfo = C_ActionBar.GetActionCooldown(actionID)",
};
pub(crate) const CHARGES: SlotQuery = SlotQuery {
    name: "?",
    usage: "Usage: local chargeInfo = C_ActionBar.GetActionCharges(actionID)",
};
pub(crate) const LOSS_OF_CONTROL: SlotQuery = SlotQuery {
    name: "?",
    usage: "Usage: local lossOfControlInfo = C_ActionBar.GetActionLossOfControlCooldownInfo(actionID)",
};
pub(crate) const USABLE: SlotQuery = SlotQuery {
    name: "IsUsableAction",
    usage: "Usage: local isUsable, isLackingResources = C_ActionBar.IsUsableAction(actionID)",
};
pub(crate) const TEXTURE: SlotQuery = SlotQuery {
    name: "GetActionTexture",
    usage: "Usage: local textureFileID = C_ActionBar.GetActionTexture(actionID)",
};
pub(crate) const HAS_ACTION: SlotQuery = SlotQuery {
    name: "HasAction",
    usage: "Usage: local hasAction = C_ActionBar.HasAction(actionID)",
};
#[cfg(not(feature = "client-wrath"))]
pub(crate) const RANGE_CHECK: SlotQuery = SlotQuery {
    name: "EnableActionRangeCheck",
    usage: "Usage: C_ActionBar.EnableActionRangeCheck(actionID, enable)",
};

/// The slot (from 1) in argument 1. `None` is a slot outside the bars: the query then returns
/// no value. A numeric string is a number (VERIFIED, clean room answer 234).
pub(crate) fn read_action_slot(state: &LuaState, query: &SlotQuery) -> LuaResult<Option<u32>> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(Some(wrath_slot(state)));
    }
    let index = read_converted_slot(state, query.name, query.usage)?;
    Ok(slot_index(index).map(|index| index + 1))
}

/// A converted slot (from 0) that is on the bars.
pub(crate) fn slot_index(converted: i32) -> Option<u32> {
    u32::try_from(converted)
        .ok()
        .filter(|index| *index < ACTION_SLOT_COUNT)
}

/// The Wrath client has no `C_ActionBar`; the global `IsUsableAction` of the simulator uses it.
/// An argument that is no slot reads as slot 0, which is always empty.
fn wrath_slot(state: &LuaState) -> u32 {
    match stack_val(state, 1) {
        Val::Num(number) => number as u32,
        _ => 0,
    }
}
