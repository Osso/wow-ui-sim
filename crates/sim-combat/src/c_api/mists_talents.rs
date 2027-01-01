use crate::c_api::talent_clear;
use crate::lua_api::SimState;
use crate::lua_api::globals::admin::{
    change_and_compare_bars, notify_classic_spells_changed, publish_learned_spell,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub use sim_base::c_api::mists_talents::MistsTalentInfo;
use sim_base::c_api::mists_talents::ROWS;
use sim_base::c_api::mists_talents::talent_by_id;
use sim_base::c_api::mists_talents::talents;
use std::collections::BTreeSet;
const COLUMNS: u8 = 3;
const DEATH_KNIGHT: i32 = 6;

/// The character level that opens each row, `CLASS_TALENT_LEVELS` of the stock files.
fn row_levels(sim: &SimState) -> [i32; ROWS] {
    if sim.player.class_index == DEATH_KNIGHT {
        [56, 57, 58, 60, 75, 90]
    } else {
        [15, 30, 45, 60, 75, 90]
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

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    // The talents of Mists have tiers and no trees. INFERRED: the query of the trees gives 0.
    LuaApiMut::register_function(lua, "GetNumTalentTabs", |state| {
        state.push(Val::Num(0.0));
        Ok(1)
    })?;
    LuaApiMut::register_function(lua, "GetNumUnspentTalents", get_num_unspent_talents)?;
    LuaApiMut::register_function(lua, "GetTalentTierInfo", get_talent_tier_info)?;
    LuaApiMut::register_function(lua, "GetTalentInfoByID", get_talent_info_by_id)?;
    LuaApiMut::register_function(lua, "GetTalentLink", get_talent_link)?;
    LuaApiMut::register_function(lua, "LearnTalent", learn_talent)?;
    LuaApiMut::register_function(lua, "LearnTalents", learn_talents)?;
    LuaApiMut::register_function(lua, "RemoveTalent", remove_talent)?;
    LuaApiMut::register_function(
        lua,
        "GetTalentClearInfo",
        talent_clear::get_talent_clear_info,
    )
}

/// `C_SpecializationInfo.GetTalentInfo(query)`.
pub fn get_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    let query = stack_val(state, 1);
    let is_inspect = matches!(table_get(state, query, "isInspect"), Val::Bool(true));
    let class_id = borrow_state(state)?.player.class_index;
    let info = match queried_talent(state, query, class_id) {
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
fn queried_talent(
    state: &mut LuaState,
    query: Val,
    class_id: i32,
) -> Option<&'static MistsTalentInfo> {
    let index = table_number(state, query, "talentIndex");
    let (tier, column) = if index > 0 {
        ((index - 1) / COLUMNS + 1, (index - 1) % COLUMNS + 1)
    } else {
        let tier = table_number(state, query, "tier");
        (tier, table_number(state, query, "column"))
    };
    let mut of_class = talents()
        .iter()
        .filter(|talent| talent.class_id == class_id);
    of_class.find(|talent| talent.tier == tier && talent.column == column)
}

fn table_number(state: &mut LuaState, table: Val, key: &str) -> u8 {
    match table_get(state, table, key) {
        Val::Num(value) => value as u8,
        _ => 0,
    }
}

pub(super) fn is_talent_spell(spell_id: u32) -> bool {
    talents().iter().any(|talent| talent.spell_id == spell_id)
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
    let name = create_string(state, talent.name());
    // The ranks and prerequisites are fields of the older trees. The stock comment in
    // `Deprecated_Specialization_Mists.lua` says that they have only default values here.
    let fields = [
        ("talentID", number(talent.talent_id)),
        ("name", name),
        ("icon", number(talent.icon())),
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
    let name = create_string(state, talent.name());
    let results = [
        number(talent.talent_id),
        name,
        number(talent.icon()),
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
    let levels = row_levels(&*borrow_state(state)?);
    let row = usize::from(tier).checked_sub(1);
    let (is_open, column, level) = match row.and_then(|row| levels.get(row).copied()) {
        Some(level) => {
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
    let unspent = unspent_talents(&*borrow_state(state)?);
    state.push(Val::Num(f64::from(unspent)));
    Ok(1)
}

/// The open talent rows without a choice.
pub fn unspent_talents(sim: &SimState) -> u32 {
    let rows = row_levels(sim).into_iter().zip(&sim.mists_talents.rows);
    rows.filter(|(level, learned)| sim.player.level >= *level && learned.is_none())
        .count() as u32
}

/// `GetTalentLink(talentID, isInspect, classID)`.
fn get_talent_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = match talent_argument(state, 1) {
        Some(talent) => {
            let (id, name) = (talent.talent_id, talent.name());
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
    let levels = row_levels(sim);
    let can_learn = |talent: &&MistsTalentInfo| {
        talent.class_id == sim.player.class_index
            && sim.player.level >= levels[talent.row()]
            && sim.mists_talents.in_row(talent.tier).is_none()
    };
    if talents.is_empty() || !talents.iter().all(can_learn) {
        return false;
    }
    for talent in talents {
        sim.mists_talents.rows[talent.row()] = Some(talent.talent_id);
    }
    true
}

/// `RemoveTalent(talentID)`: takes the reagent of `GetTalentClearInfo`. Without it nothing changes.
fn remove_talent(state: &mut LuaState) -> LuaResult<u32> {
    let bags = match talent_argument(state, 1) {
        Some(talent) => unlearn(&mut *borrow_state_mut(state)?, talent),
        None => None,
    };
    state.push(Val::Bool(bags.is_some()));
    if let Some(bags) = bags {
        talent_clear::publish(state, bags)?;
        defer_rust_event(state, announce_change, "PLAYER_TALENT_UPDATE")?;
    }
    Ok(1)
}

/// The bags that the reagent came from.
fn unlearn(sim: &mut SimState, talent: &MistsTalentInfo) -> Option<BTreeSet<i32>> {
    if !sim.mists_talents.has(talent) {
        return None;
    }
    let bags = talent_clear::pay_for_talent(sim)?;
    sim.mists_talents.rows[talent.row()] = None;
    Some(bags)
}

/// The reply of the server, after the call returns: the spells of the talents, then the event.
pub(crate) fn announce_change(state: &mut LuaState) -> LuaResult<u32> {
    let (lost, new) = spell_changes(&*borrow_state(state)?);
    for talent in lost {
        let ((), bars) = change_and_compare_bars(state, |sim| {
            sim.mists_talents
                .granted
                .retain(|granted| granted.talent_id != talent.talent_id);
            sim.unlearn_talent_spell(talent);
        })?;
        notify_classic_spells_changed(state, &bars)?;
    }
    for talent in new {
        let (placed, bars) = change_and_compare_bars(state, |sim| {
            sim.mists_talents.granted.push(talent);
            sim.learn_talent_spell(talent)
        })?;
        publish_learned_spell(state, talent.spell_id, &bars, &placed)?;
    }
    dispatch_event_now(state, "PLAYER_TALENT_UPDATE", &[])?;
    Ok(0)
}

type Talents = Vec<&'static MistsTalentInfo>;

/// The talents whose spells the player still has, and those whose spells he does not have yet.
fn spell_changes(sim: &SimState) -> (Talents, Talents) {
    let state = &sim.mists_talents;
    let learned: Talents = state
        .rows
        .iter()
        .flatten()
        .copied()
        .filter_map(talent_by_id)
        .collect();
    let is_in = |list: &[&MistsTalentInfo], talent: &MistsTalentInfo| {
        list.iter().any(|other| other.talent_id == talent.talent_id)
    };
    let lost = state
        .granted
        .iter()
        .copied()
        .filter(|talent| !is_in(&learned, talent));
    let new = learned
        .iter()
        .copied()
        .filter(|talent| !is_in(&state.granted, talent));
    (lost.collect(), new.collect())
}

fn number(value: impl Into<f64>) -> Val {
    Val::Num(value.into())
}
