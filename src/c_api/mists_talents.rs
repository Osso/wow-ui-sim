//! The talents of Mists: six rows of three, one choice for each row (docs/specs/mists-talents.md).

use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const COLUMNS: u8 = 3;

/// The character level that opens each row.
const ROW_LEVELS: [i32; 6] = [15, 30, 45, 60, 75, 90];

/// The learned talent ID of each row.
#[derive(Default)]
pub struct LearnedTalents([Option<u32>; ROW_LEVELS.len()]);

impl LearnedTalents {
    fn in_row(&self, tier: u8) -> Option<&'static MistsTalentInfo> {
        self.0[usize::from(tier) - 1].and_then(talent_by_id)
    }

    fn has(&self, talent: &MistsTalentInfo) -> bool {
        self.0[talent.row()] == Some(talent.talent_id)
    }

    pub(crate) fn unlearn_all(&mut self) {
        *self = Self::default();
    }
}

struct MistsTalentInfo {
    talent_id: u32,
    name: &'static str,
    icon: u32,
    spell_id: u32,
    tier: u8,
    column: u8,
}

const MISTS_TALENTS: &[MistsTalentInfo] = &[
    MistsTalentInfo {
        talent_id: 17565,
        name: "Speed of Light",
        icon: 571558,
        spell_id: 85499,
        tier: 1,
        column: 1,
    },
    MistsTalentInfo {
        talent_id: 17567,
        name: "Long Arm of the Law",
        icon: 571557,
        spell_id: 87172,
        tier: 1,
        column: 2,
    },
    MistsTalentInfo {
        talent_id: 17569,
        name: "Pursuit of Justice",
        icon: 571559,
        spell_id: 26023,
        tier: 1,
        column: 3,
    },
    MistsTalentInfo {
        talent_id: 17573,
        name: "Fist of Justice",
        icon: 135906,
        spell_id: 105593,
        tier: 2,
        column: 1,
    },
    MistsTalentInfo {
        talent_id: 17575,
        name: "Repentance",
        icon: 135942,
        spell_id: 20066,
        tier: 2,
        column: 2,
    },
    MistsTalentInfo {
        talent_id: 17577,
        name: "Blinding Light",
        icon: 571553,
        spell_id: 115750,
        tier: 2,
        column: 3,
    },
    MistsTalentInfo {
        talent_id: 17581,
        name: "Selfless Healer",
        icon: 135964,
        spell_id: 85804,
        tier: 3,
        column: 1,
    },
    MistsTalentInfo {
        talent_id: 17583,
        name: "Eternal Flame",
        icon: 135433,
        spell_id: 114163,
        tier: 3,
        column: 2,
    },
    MistsTalentInfo {
        talent_id: 17585,
        name: "Sacred Shield",
        icon: 236249,
        spell_id: 20925,
        tier: 3,
        column: 3,
    },
    MistsTalentInfo {
        talent_id: 17589,
        name: "Hand of Purity",
        icon: 135970,
        spell_id: 114039,
        tier: 4,
        column: 1,
    },
    MistsTalentInfo {
        talent_id: 17591,
        name: "Unbreakable Spirit",
        icon: 135984,
        spell_id: 114154,
        tier: 4,
        column: 2,
    },
    MistsTalentInfo {
        talent_id: 17593,
        name: "Clemency",
        icon: 135863,
        spell_id: 105622,
        tier: 4,
        column: 3,
    },
    MistsTalentInfo {
        talent_id: 17597,
        name: "Holy Avenger",
        icon: 571555,
        spell_id: 105809,
        tier: 5,
        column: 1,
    },
    MistsTalentInfo {
        talent_id: 17599,
        name: "Sanctified Wrath",
        icon: 236262,
        spell_id: 53376,
        tier: 5,
        column: 2,
    },
    MistsTalentInfo {
        talent_id: 17601,
        name: "Divine Purpose",
        icon: 135897,
        spell_id: 86172,
        tier: 5,
        column: 3,
    },
    MistsTalentInfo {
        talent_id: 17605,
        name: "Holy Prism",
        icon: 613408,
        spell_id: 114165,
        tier: 6,
        column: 1,
    },
    MistsTalentInfo {
        talent_id: 17607,
        name: "Light's Hammer",
        icon: 613955,
        spell_id: 114158,
        tier: 6,
        column: 2,
    },
    MistsTalentInfo {
        talent_id: 17609,
        name: "Execution Sentence",
        icon: 613954,
        spell_id: 114157,
        tier: 6,
        column: 3,
    },
];

impl MistsTalentInfo {
    fn row(&self) -> usize {
        usize::from(self.tier) - 1
    }
}

/// What one query sees of a talent. The simulator has no talents of an inspected player.
struct TalentView {
    talent: &'static MistsTalentInfo,
    selected: bool,
    available: bool,
}

impl TalentView {
    fn new(sim: &SimState, talent: &'static MistsTalentInfo, is_inspect: bool) -> Self {
        let selected = !is_inspect && sim.mists_talents.has(talent);
        let row_is_free = is_inspect || sim.mists_talents.in_row(talent.tier).is_none();
        Self {
            talent,
            selected,
            available: selected || row_is_free,
        }
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumUnspentTalents", get_num_unspent_talents)?;
    LuaApiMut::register_function(lua, "GetTalentTierInfo", get_talent_tier_info)?;
    LuaApiMut::register_function(lua, "GetTalentInfoByID", get_talent_info_by_id)?;
    LuaApiMut::register_function(lua, "GetTalentLink", get_talent_link)?;
    LuaApiMut::register_function(lua, "LearnTalent", learn_talent)?;
    LuaApiMut::register_function(lua, "LearnTalents", learn_talents)?;
    LuaApiMut::register_function(lua, "RemoveTalent", remove_talent)
}

/// `C_SpecializationInfo.GetTalentInfo(query)`.
pub fn get_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    let query = stack_val(state, 1);
    let is_inspect = matches!(table_get(state, query, "isInspect"), Val::Bool(true));
    let info = match queried_talent(state, query) {
        Some(talent) => {
            let view = TalentView::new(&*borrow_state(state)?, talent, is_inspect);
            talent_info_table(state, &view)
        }
        None => Val::Nil,
    };
    state.push(info);
    Ok(1)
}

/// The query names a tier and a column, or a talent index that counts row by row as the stock
/// `GetTalentInfo` of `Deprecated_Specialization_Mists.lua` does.
fn queried_talent(state: &mut LuaState, query: Val) -> Option<&'static MistsTalentInfo> {
    let index = table_number(state, query, "talentIndex");
    let (tier, column) = if index > 0 {
        ((index - 1) / COLUMNS + 1, (index - 1) % COLUMNS + 1)
    } else {
        let tier = table_number(state, query, "tier");
        (tier, table_number(state, query, "column"))
    };
    MISTS_TALENTS
        .iter()
        .find(|talent| talent.tier == tier && talent.column == column)
}

fn table_number(state: &mut LuaState, table: Val, key: &str) -> u8 {
    match table_get(state, table, key) {
        Val::Num(value) => value as u8,
        _ => 0,
    }
}

pub(super) fn is_talent_spell(spell_id: u32) -> bool {
    MISTS_TALENTS
        .iter()
        .any(|talent| talent.spell_id == spell_id)
}

/// `GameTooltip:SetTalent` gets the talent ID that `GetTalentInfo` gives.
pub(crate) fn talent_spell(talent_id: u32) -> Option<u32> {
    talent_by_id(talent_id).map(|talent| talent.spell_id)
}

fn talent_by_id(talent_id: u32) -> Option<&'static MistsTalentInfo> {
    MISTS_TALENTS
        .iter()
        .find(|talent| talent.talent_id == talent_id)
}

fn talent_argument(state: &LuaState, index: i32) -> Option<&'static MistsTalentInfo> {
    match stack_val(state, index) {
        Val::Num(id) => talent_by_id(id as u32),
        _ => None,
    }
}

fn talent_info_table(state: &mut LuaState, view: &TalentView) -> Val {
    let talent = view.talent;
    let info = create_table(state);
    let name = create_string(state, talent.name);
    // The ranks and prerequisites are fields of the older trees. The stock comment in
    // `Deprecated_Specialization_Mists.lua` says that they have only default values here.
    let fields = [
        ("talentID", number(talent.talent_id)),
        ("name", name),
        ("icon", number(talent.icon)),
        ("selected", Val::Bool(view.selected)),
        ("available", Val::Bool(view.available)),
        ("spellID", number(talent.spell_id)),
        ("tier", number(talent.tier)),
        ("column", number(talent.column)),
        ("known", Val::Bool(view.selected)),
        ("rank", Val::Num(0.0)),
        ("maxRank", Val::Num(0.0)),
        ("previewRank", Val::Num(0.0)),
        ("meetsPrereq", Val::Bool(false)),
        ("meetsPreviewPrereq", Val::Bool(false)),
        ("isExceptional", Val::Bool(false)),
        ("hasGoldBorder", Val::Bool(false)),
        ("isPVPTalentUnlocked", Val::Bool(false)),
        ("grantedByAura", Val::Bool(false)),
    ];
    for (key, value) in fields {
        table_set(state, info, key, value);
    }
    info
}

/// `GetTalentInfoByID(talentID, talentGroup)`: id, name, icon, selected, available, spell ID,
/// PvP talent ID, tier, column, known, granted by an aura.
fn get_talent_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(talent) = talent_argument(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let view = TalentView::new(&*borrow_state(state)?, talent, false);
    let name = create_string(state, talent.name);
    let results = [
        number(talent.talent_id),
        name,
        number(talent.icon),
        Val::Bool(view.selected),
        Val::Bool(view.available),
        number(talent.spell_id),
        Val::Nil,
        number(talent.tier),
        number(talent.column),
        Val::Bool(view.selected),
        Val::Bool(false),
    ];
    for value in results {
        state.push(value);
    }
    Ok(results.len() as u32)
}

/// `GetTalentTierInfo(tier, talentGroup, isInspect, unit)`: row is open, learned column or 0, level.
fn get_talent_tier_info(state: &mut LuaState) -> LuaResult<u32> {
    let tier = match stack_val(state, 1) {
        Val::Num(tier) => tier as u8,
        _ => 0,
    };
    let is_inspect = matches!(stack_val(state, 3), Val::Bool(true));
    let (is_open, column, level) = match tier
        .checked_sub(1)
        .and_then(|row| ROW_LEVELS.get(usize::from(row)))
    {
        Some(&level) => {
            let sim = borrow_state(state)?;
            let learned = sim.mists_talents.in_row(tier).filter(|_| !is_inspect);
            let column = learned.map_or(0, |talent| talent.column);
            (sim.player.level >= level, column, level)
        }
        None => (false, 0, 0),
    };
    state.push(Val::Bool(is_open));
    state.push(number(column));
    state.push(number(level));
    Ok(3)
}

/// The number of open rows without a learned talent.
fn get_num_unspent_talents(state: &mut LuaState) -> LuaResult<u32> {
    let unspent = {
        let sim = borrow_state(state)?;
        let rows = ROW_LEVELS.iter().zip(&sim.mists_talents.0);
        rows.filter(|(level, learned)| sim.player.level >= **level && learned.is_none())
            .count()
    };
    state.push(Val::Num(unspent as f64));
    Ok(1)
}

/// `GetTalentLink(talentID, isInspect, classID)`.
fn get_talent_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = match talent_argument(state, 1) {
        Some(talent) => {
            let (id, name) = (talent.talent_id, talent.name);
            create_string(state, &format!("|cff71d5ff|Htalent:{id}|h[{name}]|h|r"))
        }
        None => Val::Nil,
    };
    state.push(link);
    Ok(1)
}

/// VERIFIED (capture `wow_classic`): the function exists and only gives this error.
fn learn_talent(_state: &mut LuaState) -> LuaResult<u32> {
    Err(runtime_error(
        "Script_LearnTalent: API unsupported in this version of World of Warcraft.",
    ))
}

/// `LearnTalents(talentID, ...)`: true when each talent is learned now. Otherwise nothing changes.
fn learn_talents(state: &mut LuaState) -> LuaResult<u32> {
    let count = state.top.saturating_sub(state.base) as i32;
    let talents: Option<Vec<_>> = (1..=count)
        .map(|index| talent_argument(state, index))
        .collect();
    let learned = match talents {
        Some(talents) => learn(&mut *borrow_state_mut(state)?, &talents),
        None => false,
    };
    if learned {
        defer_rust_event(state, announce_change, "PLAYER_TALENT_UPDATE")?;
    }
    state.push(Val::Bool(learned));
    Ok(1)
}

/// A row must be open and free: the stock window unlearns the other talent first.
fn learn(sim: &mut SimState, talents: &[&'static MistsTalentInfo]) -> bool {
    let level = sim.player.level;
    let can_learn = |talent: &&MistsTalentInfo| {
        level >= ROW_LEVELS[talent.row()] && sim.mists_talents.in_row(talent.tier).is_none()
    };
    if talents.is_empty() || !talents.iter().all(can_learn) {
        return false;
    }
    for talent in talents {
        sim.mists_talents.0[talent.row()] = Some(talent.talent_id);
    }
    true
}

/// `RemoveTalent(talentID)`.
fn remove_talent(state: &mut LuaState) -> LuaResult<u32> {
    let removed = match talent_argument(state, 1) {
        Some(talent) => {
            let mut sim = borrow_state_mut(state)?;
            let is_learned = sim.mists_talents.has(talent);
            if is_learned {
                sim.mists_talents.0[talent.row()] = None;
            }
            is_learned
        }
        None => false,
    };
    if removed {
        defer_rust_event(state, announce_change, "PLAYER_TALENT_UPDATE")?;
    }
    state.push(Val::Bool(removed));
    Ok(1)
}

/// The reply of the server, after the call returns.
fn announce_change(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])?;
    Ok(0)
}

fn number(value: impl Into<f64>) -> Val {
    Val::Num(value.into())
}
