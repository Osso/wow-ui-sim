use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::GameRuleKey;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

// Enum values: Forever 70707 LFGConstantsDocumentation.lua:126–135.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum PremadeGroupFinderStyle {
    Disabled = 0,
    Mainline = 1,
    Vanilla = 2,
}

impl Default for PremadeGroupFinderStyle {
    fn default() -> Self {
        // INFERRED (R88h94): the supplied Forever scenario uses the selected
        // Camelot Vanilla UI. INFERRED: PTR is a Retail-line client; its
        // Blizzard_Game/Shared/Game.lua:75-88 opens no Group Finder when
        // Disabled. Preserve other profiles' existing service state.
        match crate::client_profile::ACTIVE {
            crate::client_profile::ClientProfile::WowForever => Self::Vanilla,
            crate::client_profile::ClientProfile::Ptr => Self::Mainline,
            _ => Self::Disabled,
        }
    }
}

/// `Enum.GameRule.PremadeGroupFinderStyle`.
pub const STYLE_GAME_RULE: i32 = 93;

/// VERIFIED on Mists 5.5.4 (clean room request 90): the style is game rule 93, Disabled when
/// the rule is absent. INFERRED on Forever, where a live realm sends the rule with 2. The other
/// profiles keep the style field.
pub const STYLE_IS_A_GAME_RULE: bool = matches!(
    crate::client_profile::ACTIVE,
    crate::client_profile::ClientProfile::Mists | crate::client_profile::ClientProfile::WowForever
);

pub fn current_style(state: &LuaState) -> LuaResult<i64> {
    Ok(style_of(&*borrow_state(state)?))
}

pub fn style_of(sim: &SimState) -> i64 {
    if !STYLE_IS_A_GAME_RULE {
        return sim.premade_group_finder_style as i64;
    }
    let rule = sim.game_rules.rules.get(&GameRuleKey::Id(STYLE_GAME_RULE));
    rule.map_or(PremadeGroupFinderStyle::Disabled as i64, |rule| rule.as_int)
}

/// Joined raw inputs for the native backfill classification (R88h197).
#[cfg(group_finder_api)]
#[derive(Debug, Clone, Copy)]
pub struct BackfillDungeonRow {
    pub stored_subtype: i32,
    pub map_instance_type: Option<i32>,
    pub difficulty_flags: Option<u32>,
}

/// Independent host observations read by the active-party Queue Status path.
#[cfg(group_finder_api)]
#[derive(Clone, Copy, Debug, Default)]
pub struct LfgPartyObservations {
    pub teleport_allowed: bool,
    pub complete: bool,
    pub server_backfill: bool,
    /// Pending request direction, separate from instance arrival.
    pub teleport_request: Option<bool>,
    /// Local request (dungeon ID, queue category), not server acceptance.
    pub backfill_request: Option<(i32, i32)>,
}

// VERIFIED R88h167: the same player service publishes a Boolean and a string
// per question. The exact native success string is unknown.
#[derive(Clone)]
pub struct FinderAccess {
    pub allowed: bool,
    pub reason: String,
}
