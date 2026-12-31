//! The Talebound game mode of PTR: scribe classes, tale runs, the experience bar and the stats.
//! See `docs/specs/talebound.md`.

use super::crafting_input::{integer, read_array};
use super::helpers::ensure_namespace;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use crate::specializations;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use std::collections::BTreeMap;

/// The first specialization of the class Traveler: `Enum.ScribeClassID.None`.
const NO_CLASS: i32 = 1492;

/// A row of `ChrSpecialization` (12.1.7) of the class Traveler.
struct ScribeClass {
    id: i32,
    name: &'static str,
    description: &'static str,
}

const SCRIBE_CLASSES: [ScribeClass; 4] = [
    ScribeClass {
        id: NO_CLASS,
        name: "Traveler",
        description: "",
    },
    ScribeClass {
        id: 1496,
        name: "Witch",
        description: "Wear a crown of moonlight and speak forgotten names. Nature bends to those who dance the crooked path.",
    },
    ScribeClass {
        id: 1497,
        name: "Slayer",
        description: "Take up your rifle, your pistol, your blades. As the poets say: a hunter must hunt.",
    },
    ScribeClass {
        id: 1498,
        name: "Inquisitor",
        description: "Wield your words like weapons, and keep the cleansing fires tended. They will be needed in the dark.",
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
    /// `None` until the first change.
    scribe_class: Option<i32>,
    /// The class of a request that the server did not answer yet.
    requested_class: Option<i32>,
    clear_requested: bool,
    experience: Experience,
    has_active_tale: bool,
    progress: Vec<TaleProgress>,
    stat_points: BTreeMap<i32, f64>,
    visual_kits: Vec<i32>,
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

/// VERIFIED (answer 646): each row of `ChrSpecialization` has an answer; the atlas and the tree are
/// fixed for the Witch and the Slayer, and all other rows have those of the Inquisitor.
fn class_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let Some((name, description)) = specialization_texts(id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let (art, tree_id) = match id {
        1496 => ("Witch", 1167),
        1497 => ("Slayer", 1171),
        _ => ("Inquisitor", 1172),
    };
    let atlas = format!("Talebound-Vendor-Scribe-Background-{art}");
    let info = create_table(state);
    state.push(info);
    for (key, text) in [
        ("className", name),
        ("classDescription", description),
        ("classTextureAtlasName", &atlas),
    ] {
        let text = create_string(state, text);
        table_set_static(state, info, key, text);
    }
    table_set_static(state, info, "traitTreeID", number(tree_id));
    Ok(1)
}

fn specialization_texts(id: i32) -> Option<(&'static str, &'static str)> {
    let scribe = SCRIBE_CLASSES.iter().find(|class| class.id == id);
    scribe
        .map(|class| (class.name, class.description))
        .or_else(|| {
            let spec = specializations::spec_by_id(u32::try_from(id).ok()?)?;
            Some((spec.name, spec.description))
        })
}

fn current_class(state: &mut LuaState) -> LuaResult<u32> {
    let class = scribe_class(&*borrow_state(state)?);
    state.push(number(class));
    Ok(1)
}

/// The value starts at 0 (VERIFIED). INFERRED: in WoW Hack it is the specialization of the player.
fn scribe_class(sim: &SimState) -> i32 {
    let start = if sim.game_rules.is_wowhack() {
        NO_CLASS
    } else {
        0
    };
    sim.talebound.scribe_class.unwrap_or(start)
}

/// The client asks for a specialization change; the class changes with the answer. INFERRED: outside
/// WoW Hack the server does not answer.
fn set_current_class(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    if !SCRIBE_CLASSES.iter().any(|class| class.id == id) {
        return Err(rilua::runtime_error(
            "Usage: C_ScribeUI.SetCurrClassID(classID)",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.game_rules.is_wowhack() && scribe_class(&sim) != id {
        sim.talebound.requested_class = Some(id);
    }
    Ok(0)
}

/// The answers of the server to the requests before this call.
pub(super) fn deliver_replies(state: &mut LuaState) -> LuaResult<()> {
    let (class, cleared) = {
        let mut sim = borrow_state_mut(state)?;
        let talebound = &mut sim.talebound;
        let class = talebound.requested_class.take();
        talebound.scribe_class = class.or(talebound.scribe_class);
        let cleared = std::mem::take(&mut talebound.clear_requested);
        if cleared {
            end_tale(talebound);
        }
        (class, cleared)
    };
    if let Some(class) = class {
        dispatch_event_now(state, "SCRIBE_CLASS_CHANGED", &[number(class)])?;
    }
    if cleared {
        dispatch_event_now(state, "TALE_RUN_CLEAR_RESULT", &[Val::Bool(true)])?;
    }
    Ok(())
}

fn current_level(state: &mut LuaState) -> LuaResult<u32> {
    push_experience(state, |experience| experience.level)
}

fn current_xp(state: &mut LuaState) -> LuaResult<u32> {
    push_experience(state, |experience| experience.current)
}

/// VERIFIED (answer 646): at least 1, and 1 at level 0.
fn max_xp(state: &mut LuaState) -> LuaResult<u32> {
    push_experience(state, |experience| {
        if experience.level > 0 {
            experience.maximum.max(1)
        } else {
            1
        }
    })
}

/// Only WoW Hack uses the supplied values.
fn push_experience(state: &mut LuaState, read: fn(&Experience) -> i32) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        if sim.game_rules.is_wowhack() {
            read(&sim.talebound.experience)
        } else {
            read(&Experience::default())
        }
    };
    state.push(number(value));
    Ok(1)
}

fn has_active_tale(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.talebound.has_active_tale;
    state.push(Val::Bool(active));
    Ok(1)
}

/// VERIFIED (answer 646): without a run nothing is sent, and the run stays until the server answers.
/// INFERRED: the server ends it. The client also needs an open entrance, which is not modeled.
fn clear_active_tale(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.talebound.clear_requested = sim.talebound.has_active_tale;
    Ok(0)
}

fn end_tale(talebound: &mut TaleboundState) {
    talebound.progress.clear();
    talebound.has_active_tale = false;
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
    let kits = {
        let sim = borrow_state(state)?;
        let shown = sim.game_rules.is_wowhack();
        sim.talebound
            .visual_kits
            .iter()
            .copied()
            .filter(|_| shown)
            .collect::<Vec<_>>()
    };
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

/// The first effect point of the aura with that spell, as a whole number, only in WoW Hack.
fn stat_points(state: &mut LuaState) -> LuaResult<u32> {
    const LIMIT: f64 = 2_000_000_000.0;
    let spell_id = i32::from_stack(state, 1)?;
    let points = {
        let sim = borrow_state(state)?;
        let points = sim.talebound.stat_points.get(&spell_id).copied();
        points.filter(|_| sim.game_rules.is_wowhack())
    };
    let points = points.unwrap_or(0.0).clamp(-LIMIT, LIMIT).trunc();
    state.push(Val::Num(points));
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
