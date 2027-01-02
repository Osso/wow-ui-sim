//! Pinned client-table inputs for the original SharedPetBattleTemplates.lua parser.
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

type Effect = HashMap<String, i32>;
type Turn = HashMap<u32, Effect>;
type Ability = HashMap<u32, Turn>;

#[derive(serde::Deserialize)]
struct Catalog {
    effect_names: Vec<String>,
    effects: HashMap<u32, Ability>,
    turn_counts: HashMap<u32, u32>,
    proc_indices: HashMap<u32, HashMap<u32, i32>>,
    state_ids: BTreeMap<String, u32>,
    state_modifications: HashMap<u32, HashMap<u32, i32>>,
}

#[cfg(feature = "client-retail")]
const EFFECTS_JSON: &str =
    include_str!("../../../../data/blizzard/db2/retail-12.1.5.70783/pet-ability-effects.json");
#[cfg(feature = "client-ptr")]
const EFFECTS_JSON: &str =
    include_str!("../../../../data/blizzard/db2/ptr-12.1.7.70493/pet-ability-effects.json");
#[cfg(feature = "client-mists")]
const EFFECTS_JSON: &str =
    include_str!("../../../../data/blizzard/db2/mists-5.5.4.70268/pet-ability-effects.json");
/// VERIFIED: the pet ability tables of Forever (1.60.1.71139) and Era (1.15.9.70576) have no rows.
#[cfg(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
))]
const EFFECTS_JSON: &str = r#"{"effect_names":[],"effects":{},"turn_counts":{},"proc_indices":{},"state_ids":{},"state_modifications":{}}"#;

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
    serde_json::from_str(EFFECTS_JSON).expect("pinned pet battle effects must be valid")
});

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // SharedPetBattleTemplates.lua:361–373,381–395,498. There are no generated declarations.
    table_set_rust_fn_static(state, ns, "GetAbilityEffectInfo", ability_effect_info)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetAbilityStateModification",
        ability_state_modification,
    )
}

pub(super) fn effect_names() -> &'static [String] {
    &CATALOG.effect_names
}

pub(super) fn state_ids() -> &'static BTreeMap<String, u32> {
    &CATALOG.state_ids
}

pub(super) fn turn_count(id: i32) -> Val {
    let count = u32::try_from(id)
        .ok()
        .and_then(|id| CATALOG.turn_counts.get(&id));
    count.map_or(Val::Nil, |&count| Val::Num(count.into()))
}

pub(super) fn proc_turn_index(id: i32, event: i32) -> Option<i32> {
    let ability = u32::try_from(id).ok()?;
    let event = u32::try_from(event).ok()?;
    CATALOG.proc_indices.get(&ability)?.get(&event).copied()
}

fn ability_effect_info(state: &mut LuaState) -> LuaResult<u32> {
    let ability = u32::from_stack(state, 1)?;
    let turn = i32::from_stack(state, 2)?;
    let effect = i32::from_stack(state, 3)?;
    let label = String::from_stack(state, 4)?;
    // VERIFIED (R88h157): one-based indices and signed parameter values.
    if turn <= 0 || effect <= 0 {
        return Ok(0);
    }
    // INFERRED R88h258: shared catalog order with the proc selector; absent parameters return nil.
    let parameters = CATALOG
        .effects
        .get(&ability)
        .and_then(|turns| turns.get(&(turn as u32)))
        .and_then(|effects| effects.get(&(effect as u32)));
    let value = parameters.and_then(|params| params.get(&label));
    state.push(value.map_or(Val::Nil, |&number| Val::Num(number.into())));
    Ok(1)
}

fn ability_state_modification(state: &mut LuaState) -> LuaResult<u32> {
    let ability = u32::from_stack(state, 1)?;
    let stat = u32::from_stack(state, 2)?;
    let mods = CATALOG.state_modifications.get(&ability);
    let value = mods.and_then(|mods| mods.get(&stat)).copied();
    // VERIFIED (R88h157): a missing state modification publishes numeric zero.
    state.push(Val::Num(value.unwrap_or_default().into()));
    Ok(1)
}
