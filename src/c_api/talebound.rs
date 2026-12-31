//! The Talebound game mode of PTR: scribe classes, tale runs, the experience bar and the stats.
//! See `docs/specs/talebound.md`.

use super::crafting_input::{integer, read_array};
use super::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use std::collections::BTreeMap;

/// The first specialization of the class Traveler, which has no scribe class.
const NO_CLASS: i32 = 1492;

/// A row of `ChrSpecialization` (12.1.7) of the class Traveler.
struct ScribeClass {
    id: i32,
    name: &'static str,
    description: &'static str,
    /// INFERRED from the names of the art.
    atlas: &'static str,
    /// The three trees of trait system 42. INFERRED: their order.
    tree_id: i32,
}

const SCRIBE_CLASSES: [ScribeClass; 3] = [
    ScribeClass {
        id: 1496,
        name: "Witch",
        description: "Wear a crown of moonlight and speak forgotten names. Nature bends to those who dance the crooked path.",
        atlas: "talebound-vendor-scribe-background-witch",
        tree_id: 1169,
    },
    ScribeClass {
        id: 1497,
        name: "Slayer",
        description: "Take up your rifle, your pistol, your blades. As the poets say: a hunter must hunt.",
        atlas: "talebound-vendor-scribe-background-slayer",
        tree_id: 1170,
    },
    ScribeClass {
        id: 1498,
        name: "Inquisitor",
        description: "Wield your words like weapons, and keep the cleansing fires tended. They will be needed in the dark.",
        atlas: "talebound-vendor-scribe-background-inquisitor",
        tree_id: 1171,
    },
];

#[derive(Debug, Default)]
struct Experience {
    level: i32,
    current: i32,
    maximum: i32,
}

#[derive(Clone, Debug)]
struct TaleProgress {
    quest_id: i32,
    description: String,
    completed: bool,
}

#[derive(Debug, Default)]
pub struct TaleboundState {
    /// `None` is the class without a scribe class.
    scribe_class: Option<i32>,
    experience: Experience,
    has_active_tale: bool,
    progress: Vec<TaleProgress>,
    stat_points: BTreeMap<i32, f64>,
    visual_kits: Vec<i32>,
    /// Percent; negative when attackers hit the player less often.
    melee_hit_chance_taken: f64,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&'static str, &'static str, RustFn); 11] = [
        ("C_ScribeUI", "GetClassInfoFromClassID", class_info),
        ("C_ScribeUI", "GetCurrClassID", current_class),
        ("C_ScribeUI", "SetCurrClassID", set_current_class),
        ("C_GameModeExpBar", "GetCurrentLevel", current_level),
        ("C_GameModeExpBar", "GetCurrentXP", current_xp),
        ("C_GameModeExpBar", "GetMaxXPForLevel", max_xp),
        ("C_DelvesUI", "HasActiveTale", has_active_tale),
        ("C_DelvesUI", "RequestClearActiveTale", clear_active_tale),
        (
            "C_DelvesUI",
            "GetActiveTieredEntranceProgress",
            active_progress,
        ),
        (
            "C_WoWHackAppearance",
            "GetPlayerAuraSpellVisualKitIDs",
            visual_kits,
        ),
        (
            "C_WoWHackCharacterStats",
            "GetStatPointsBySpellID",
            stat_points,
        ),
    ];
    for (namespace, name, function) in functions {
        let namespace = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// INFERRED: an ID without a scribe class gives nil, also `None`.
fn class_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let Some(class) = SCRIBE_CLASSES.iter().find(|class| class.id == id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table(state);
    state.push(info);
    for (key, text) in [
        ("className", class.name),
        ("classDescription", class.description),
        ("classTextureAtlasName", class.atlas),
    ] {
        let text = create_string(state, text);
        table_set_static(state, info, key, text);
    }
    table_set_static(state, info, "traitTreeID", number(class.tree_id));
    Ok(1)
}

fn current_class(state: &mut LuaState) -> LuaResult<u32> {
    let class = borrow_state(state)?.talebound.scribe_class;
    state.push(number(class.unwrap_or(NO_CLASS)));
    Ok(1)
}

/// The client casts the spell that activates the specialization. INFERRED: the simulator changes
/// the class at once, and an unknown or equal class changes nothing.
fn set_current_class(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let class = (id != NO_CLASS).then_some(id);
    let is_known = class.is_none() || SCRIBE_CLASSES.iter().any(|class| class.id == id);
    if !is_known || borrow_state(state)?.talebound.scribe_class == class {
        return Ok(0);
    }
    borrow_state_mut(state)?.talebound.scribe_class = class;
    dispatch_event_now(state, "SCRIBE_CLASS_CHANGED", &[number(id)])?;
    Ok(0)
}

fn current_level(state: &mut LuaState) -> LuaResult<u32> {
    push_experience(state, |experience| experience.level)
}

fn current_xp(state: &mut LuaState) -> LuaResult<u32> {
    push_experience(state, |experience| experience.current)
}

fn max_xp(state: &mut LuaState) -> LuaResult<u32> {
    push_experience(state, |experience| experience.maximum)
}

fn push_experience(state: &mut LuaState, read: fn(&Experience) -> i32) -> LuaResult<u32> {
    let value = read(&borrow_state(state)?.talebound.experience);
    state.push(number(value));
    Ok(1)
}

fn has_active_tale(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.talebound.has_active_tale;
    state.push(Val::Bool(active));
    Ok(1)
}

/// The API documentation names the event. INFERRED: a request without a run does not succeed.
fn clear_active_tale(state: &mut LuaState) -> LuaResult<u32> {
    let success = end_tale(&mut borrow_state_mut(state)?.talebound);
    dispatch_event_now(state, "TALE_RUN_CLEAR_RESULT", &[Val::Bool(success)])?;
    Ok(0)
}

fn end_tale(talebound: &mut TaleboundState) -> bool {
    talebound.progress.clear();
    std::mem::take(&mut talebound.has_active_tale)
}

fn active_progress(state: &mut LuaState) -> LuaResult<u32> {
    let progress = borrow_state(state)?.talebound.progress.clone();
    let list = create_table(state);
    state.push(list);
    let Val::Table(rows) = list else {
        unreachable!()
    };
    for (index, entry) in progress.iter().enumerate() {
        let row = create_table(state);
        table_set_num(state, rows, (index + 1) as f64, row);
        table_set_static(state, row, "questID", number(entry.quest_id));
        table_set_static(state, row, "completed", Val::Bool(entry.completed));
        let description = create_string(state, &entry.description);
        table_set_static(state, row, "description", description);
    }
    Ok(1)
}

fn visual_kits(state: &mut LuaState) -> LuaResult<u32> {
    let kits = borrow_state(state)?.talebound.visual_kits.clone();
    let list = create_table(state);
    state.push(list);
    let Val::Table(rows) = list else {
        unreachable!()
    };
    for (index, kit) in kits.into_iter().enumerate() {
        table_set_num(state, rows, (index + 1) as f64, number(kit));
    }
    Ok(1)
}

fn stat_points(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = i32::from_stack(state, 1)?;
    let points = borrow_state(state)?
        .talebound
        .stat_points
        .get(&spell_id)
        .copied();
    state.push(Val::Num(points.unwrap_or(0.0)));
    Ok(1)
}

/// `GetMeleeHitChanceTakenModifier()`, secret while the unit stats are.
pub(crate) fn hit_chance_taken(state: &mut LuaState) -> LuaResult<u32> {
    let modifier = borrow_state(state)?.talebound.melee_hit_chance_taken;
    super::c_secrets::push_stat_number(state, modifier)?;
    Ok(1)
}

fn number(value: i32) -> Val {
    Val::Num(f64::from(value))
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetGameModeExperience", supply_experience)?
        .set_function("SetActiveTale", supply_active_tale)?
        .set_function("AddTaleProgress", supply_progress)?
        .set_function("SetWoWHackStatPoints", supply_stat_points)?
        .set_function("SetWoWHackVisualKits", supply_visual_kits)?
        .set_function("SetMeleeHitChanceTaken", supply_hit_chance_taken)
}

/// `A_Admin.SetGameModeExperience(level, xp, maxXP)`.
fn supply_experience(state: &mut LuaState) -> LuaResult<u32> {
    let experience = Experience {
        level: i32::from_stack(state, 1)?,
        current: i32::from_stack(state, 2)?,
        maximum: i32::from_stack(state, 3)?,
    };
    borrow_state_mut(state)?.talebound.experience = experience;
    dispatch_event_now(state, "GAME_MODE_EXP_BAR_DATA_UPDATED", &[])?;
    Ok(0)
}

/// `A_Admin.SetActiveTale(active)`: a new run and an ended run have no progress.
fn supply_active_tale(state: &mut LuaState) -> LuaResult<u32> {
    let active = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    end_tale(&mut sim.talebound);
    sim.talebound.has_active_tale = active;
    Ok(0)
}

/// `A_Admin.AddTaleProgress(questID, description, completed)`.
fn supply_progress(state: &mut LuaState) -> LuaResult<u32> {
    let entry = TaleProgress {
        quest_id: i32::from_stack(state, 1)?,
        description: String::from_stack(state, 2)?,
        completed: bool::from_stack(state, 3)?,
    };
    borrow_state_mut(state)?.talebound.progress.push(entry);
    Ok(0)
}

/// `A_Admin.SetWoWHackStatPoints(spellID, points)`.
fn supply_stat_points(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = i32::from_stack(state, 1)?;
    let points = f64::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .talebound
        .stat_points
        .insert(spell_id, points);
    Ok(0)
}

/// `A_Admin.SetWoWHackVisualKits({spellVisualKitID, ...})`.
fn supply_visual_kits(state: &mut LuaState) -> LuaResult<u32> {
    let list = Val::from_stack(state, 1)?;
    let kits = read_array(state, list)?
        .into_iter()
        .map(|kit| integer(kit, "spell visual kit ID", 1))
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?.talebound.visual_kits = kits;
    Ok(0)
}

/// `A_Admin.SetMeleeHitChanceTaken(percent)`.
fn supply_hit_chance_taken(state: &mut LuaState) -> LuaResult<u32> {
    let modifier = f64::from_stack(state, 1)?;
    borrow_state_mut(state)?.talebound.melee_hit_chance_taken = modifier;
    Ok(0)
}
