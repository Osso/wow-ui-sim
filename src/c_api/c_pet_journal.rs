//! State-backed C_PetJournal queries used by legacy pet-journal consumers.
// C_PetJournal.GetOwnedPetIDs: PetJournalInfoDocumentation.lua:107.

use super::collection_name_search::CollectionNameSearch;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
use crate::lua_api::methods::{create_string_static, create_table, table_set};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::PetData;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
#[cfg(any(
    feature = "client-retail",
    feature = "retail-12-1-0",
    feature = "client-wowforever"
))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(feature = "client-retail")]
pub(super) mod abilities;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) mod mutations;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod summon;

#[cfg(feature = "client-retail")]
pub(crate) fn activate_owned_pet(state: &mut LuaState, guid: String) -> LuaResult<bool> {
    // INFERRED R88h231: a placed action activates the owned GUID; repeat policy is unknown.
    summon::request_owned_pet(state, guid, false)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_PetJournal")?;
    table_set_rust_fn_static(state, namespace, "GetOwnedPetIDs", get_owned_pet_ids)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsCurrentlySummoned",
        is_currently_summoned,
    )?;
    mutations::register_collection(state, namespace)?;
    #[cfg(feature = "client-retail")]
    register_retail_journal(state, namespace)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_journal(state, namespace)?;
    summon::register(state, namespace)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_journal(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    mutations::register_ownership_filters(state, namespace)?;
    // Forever PetJournalInfoDocumentation.lua:15–17,219–225.
    table_set_rust_fn_static(state, namespace, "GetSearchFilter", search_filter)?;
    table_set_rust_fn_static(state, namespace, "ClearSearchFilter", clear_search_filter)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetBattlePetLink",
        forever_battle_pet_link,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetNonBattlePetLinkByIndex",
        companion_link_at_index,
    )
}

#[cfg(feature = "client-retail")]
fn register_retail_journal(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    abilities::register(state)?;
    mutations::register(state, namespace)?;
    for (name, producer) in [
        ("PetCanBeReleased", pet_can_be_released as rilua::RustFn),
        ("GetSearchFilter", search_filter),
        // PetJournalInfoDocumentation.lua:15.
        ("ClearSearchFilter", clear_search_filter),
        ("GetOwnedBattlePetString", owned_pet_string),
        ("GetBattlePetLink", retail_battle_pet_link),
        ("GetNonBattlePetLinkByIndex", companion_link_at_index),
    ] {
        table_set_rust_fn_static(state, namespace, name, producer)?;
    }
    Ok(())
}

pub(crate) fn displayed_pets(sim: &SimState) -> impl Iterator<Item = &PetData> {
    let pets = sim
        .world
        .pets
        .iter()
        .filter(|pet| sim.pet_journal_search.matches(&pet.name))
        .filter(|pet| matches_collection_filters(sim, pet));
    #[cfg(feature = "client-retail")]
    {
        let mut pets: Vec<_> = pets.collect();
        sort_pets(&mut pets, sim.world.pet_journal_state.sort_parameter);
        pets.into_iter()
    }
    #[cfg(not(feature = "client-retail"))]
    pets
}

#[cfg(feature = "client-retail")]
fn sort_pets(pets: &mut [&PetData], parameter: i32) {
    pets.sort_by(|a, b| match parameter {
        1 => a.name.cmp(&b.name),
        2 => b.level.cmp(&a.level),
        3 => b.quality.cmp(&a.quality),
        4 => a.pet_type.cmp(&b.pet_type),
        _ => std::cmp::Ordering::Equal,
    });
}

// VERIFIED: PetJournalInfoDocumentation.lua:305–312,391–393 declares the
// setter and list update; the original journal redraws on that event.
// INFERRED (R88h147): changing the normalized term dispatches the list update.
pub(crate) fn set_search_filter(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let term = val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("SetSearchFilter: expected a search string"))?;
    apply_search_filter(state, CollectionNameSearch::new(&term))
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn clear_search_filter(state: &mut LuaState) -> LuaResult<u32> {
    apply_search_filter(state, CollectionNameSearch::default())
}

fn apply_search_filter(state: &mut LuaState, search: CollectionNameSearch) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet_journal_search == search {
            return Ok(0);
        }
        sim.pet_journal_search = search;
    }
    fire_named_event_state(state, "PET_JOURNAL_LIST_UPDATE", &[]);
    Ok(0)
}

// PetJournalInfoDocumentation.lua:219–225; the housing editor caches and restores the text.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn search_filter(state: &mut LuaState) -> LuaResult<u32> {
    let term = borrow_state(state)?.pet_journal_search.term().to_owned();
    let value = create_string(state, &term);
    state.push(value);
    Ok(1)
}

// R88h116: original Retail PetCollection.lua:940 uses the result for menu membership.
// INFERRED: an owned pet must have explicit supplied release eligibility.
#[cfg(feature = "client-retail")]
fn pet_can_be_released(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = val_to_string(state, stack_val(state, 1))
        .and_then(|guid| find_pet_by_pet_id(state, &guid))
        .is_some_and(|pet| pet.is_collected && pet.release_allowed);
    state.push(Val::Bool(allowed));
    Ok(1)
}

#[cfg(feature = "client-retail")]
pub(crate) fn register_release_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder
        .set_function("SetPetReleaseAllowed", set_pet_release_allowed)?
        .set_function("SetPetSpeciesLimit", set_species_limit)
}

#[cfg(feature = "client-retail")]
fn set_species_limit(state: &mut LuaState) -> LuaResult<u32> {
    let species = u32::from_stack(state, 1)?;
    let limit = u32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if limit == 0 || !sim.world.pets.iter().any(|p| p.species_id == species) {
        return Err(rilua::runtime_error(
            "SetPetSpeciesLimit: expected a known species and positive limit",
        ));
    }
    sim.world
        .pet_journal_state
        .species_limits
        .insert(species, limit);
    Ok(0)
}

// INFERRED from BattlePetTooltip.lua:42 and the ITEM_PET_KNOWN formatting in PetBattleUI.lua:1274.
#[cfg(feature = "client-retail")]
fn owned_pet_string(state: &mut LuaState) -> LuaResult<u32> {
    let species = u32::from_stack(state, 1)?;
    let (count, limit) = {
        let sim = borrow_state(state)?;
        let Some(&limit) = sim.world.pet_journal_state.species_limits.get(&species) else {
            return Ok(0);
        };
        let count = sim
            .world
            .pets
            .iter()
            .filter(|p| p.species_id == species && p.is_collected)
            .count();
        (count, limit)
    };
    let template = crate::global_strings::get_global_string("ITEM_PET_KNOWN")
        .ok_or_else(|| rilua::runtime_error("missing ITEM_PET_KNOWN"))?;
    let text = template
        .replacen("%d", &count.to_string(), 1)
        .replacen("%d", &limit.to_string(), 1);
    let value = create_string(state, &text);
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn set_pet_release_allowed(state: &mut LuaState) -> LuaResult<u32> {
    const ERROR: &str = "A_Admin.SetPetReleaseAllowed: expected an existing pet GUID and boolean";
    let guid =
        val_to_string(state, stack_val(state, 1)).ok_or_else(|| rilua::runtime_error(ERROR))?;
    let Val::Bool(allowed) = stack_val(state, 2) else {
        return Err(rilua::runtime_error(ERROR));
    };
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let pet = sim
        .world
        .pets
        .iter_mut()
        .find(|pet| pet.pet_id == guid)
        .ok_or_else(|| rilua::runtime_error(ERROR))?;
    pet.release_allowed = allowed;
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn is_currently_summoned(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let pet_guid = val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("C_PetJournal.IsCurrentlySummoned requires a petID"))?;
    let is_summoned =
        borrow_state(state)?.pet.summoned_battle_pet_guid.as_deref() == Some(pet_guid.as_str());
    state.push(rilua::Val::Bool(is_summoned));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_owned_pet_ids(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{create_string, create_table};
    let ids = borrow_state(state)?
        .world
        .pets
        .iter()
        .filter(|pet| pet.is_collected)
        .map(|pet| pet.pet_id.clone())
        .collect::<Vec<_>>();
    let result = create_table(state);
    for (index, id) in ids.iter().enumerate() {
        let guid = create_string(state, id);
        super::helpers::set_table_array(state, result, index as i64 + 1, guid);
    }
    state.push(result);
    Ok(1)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn owned_pet_ids_follow_collection_membership() {
    // Retail 70783 BattlePetSpecies-pet-icon-subset.csv: Pocopoc is 3247, not 2403.
    let species = if cfg!(feature = "client-retail") {
        3247
    } else {
        2403
    };
    let probe = OWNED_PET_IDS_PROBE.replace("POCOPOC", &species.to_string());
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(&probe)
        .unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
const OWNED_PET_IDS_PROBE: &str = r#"
        A_Admin.CollectPet(POCOPOC)
        local total = C_PetJournal.GetNumPets()
        local wanted
        for i=1,total do
            local id, species = C_PetJournal.GetPetInfoByIndex(i)
            if species == POCOPOC then wanted = id end
        end
        assert(wanted)
        local function hasId(ids)
            for _, id in ipairs(ids) do if id == wanted then return true end end
            return false
        end
        A_Admin.UncollectPet(POCOPOC)
        local initial = #C_PetJournal.GetOwnedPetIDs()
        A_Admin.CollectPet(POCOPOC)
        local ids = C_PetJournal.GetOwnedPetIDs()
        assert(#ids == initial+1 and hasId(ids))
        A_Admin.UncollectPet(POCOPOC)
        ids = C_PetJournal.GetOwnedPetIDs()
        assert(#ids == initial and not hasId(ids))
    "#;

// INFERRED: pet experience is not modeled; every owned pet reports 0/100.
pub(crate) const PET_XP: f64 = 0.0;
pub(crate) const PET_MAX_XP: f64 = 100.0;

pub(crate) fn custom_name_val(state: &mut LuaState, pet: &PetData) -> Val {
    match &pet.custom_name {
        Some(name) => create_string(state, name),
        None => Val::Nil,
    }
}

pub(crate) fn find_pet_by_pet_id(state: &LuaState, pet_id: &str) -> Option<PetData> {
    if pet_id.is_empty() {
        return None;
    }
    let st = borrow_state(state).ok()?;
    st.world
        .pets
        .iter()
        .find(|pet| pet.pet_id == pet_id)
        .cloned()
}

pub(crate) fn find_pet_by_species_id(state: &LuaState, species_id: u32) -> Option<PetData> {
    let st = borrow_state(state).ok()?;
    st.world
        .pets
        .iter()
        .find(|pet| pet.species_id == species_id)
        .cloned()
}

// VERIFIED (native handoff 1062bb1f): the primary species and the owned instance take distinct
// tradability paths. Missing raw flags retain the prior scenario projection.
const SPECIES_NOT_TRADABLE: u32 = 1 << 4;
const SPECIES_UNIQUE: u32 = 1 << 6;
const INSTANCE_NOT_TRADABLE: u32 = (1 << 2) | (1 << 3) | (1 << 9) | (1 << 10);

fn species_trade_flags(
    pet: &PetData,
    metadata: Option<&crate::c_api::c_pet_item::PetItem>,
) -> (bool, bool) {
    match pet.journal_species_flags {
        Some(flags) => (
            flags & SPECIES_NOT_TRADABLE == 0,
            flags & SPECIES_UNIQUE != 0,
        ),
        None => metadata.map_or((false, false), |row| (row.tradeable, row.unique)),
    }
}

fn owned_tradeable(state: &LuaState, pet: &PetData) -> bool {
    let (flags, species_id) = pet
        .journal_owned_flags
        .as_ref()
        .map_or((0, Some(pet.species_id)), |row| {
            (row.instance_flags, row.secondary_species_id)
        });
    if flags & INSTANCE_NOT_TRADABLE != 0 {
        return false;
    }
    let Some(secondary) = species_id.and_then(|id| find_pet_by_species_id(state, id)) else {
        return false;
    };
    let metadata = crate::c_api::c_pet_item::species_metadata(secondary.species_id);
    species_trade_flags(&secondary, metadata).0
}

pub(crate) fn journal_trade_flags(
    state: &LuaState,
    pet: &PetData,
    metadata: Option<&crate::c_api::c_pet_item::PetItem>,
    owned: bool,
) -> (bool, bool) {
    let (primary_tradeable, unique) = species_trade_flags(pet, metadata);
    if owned
        && cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        ))
    {
        (owned_tradeable(state, pet), unique)
    } else {
        (primary_tradeable, unique)
    }
}

/// `PetJournalPetInfo` for one pet. Species queries leave the owned-pet
/// fields (customName, petLevel, xp, maxXP, isFavorite, isWild) nil.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn push_pet_info_table(state: &mut LuaState, pet: &PetData, owned: bool) -> u32 {
    let info = create_table(state);
    state.push(info);
    encode_species_fields(state, info, pet);
    if owned {
        encode_owned_fields(state, info, pet);
    }
    1
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn pet_get_info_table_by_species_id(state: &mut LuaState) -> LuaResult<u32> {
    let species_id = u32::from_stack(state, 1)?;
    let Some(pet) = find_pet_by_species_id(state, species_id) else {
        return Ok(0);
    };
    Ok(push_pet_info_table(state, &pet, false))
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn pet_get_info_table_by_pet_id(state: &mut LuaState) -> LuaResult<u32> {
    let pet_id = String::from_stack(state, 1)?;
    let Some(pet) = find_pet_by_pet_id(state, &pet_id) else {
        return Ok(0);
    };
    Ok(push_pet_info_table(state, &pet, true))
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn encode_species_fields(state: &mut LuaState, info: Val, pet: &PetData) {
    let name = create_string(state, &pet.name);
    table_set(state, info, "name", name);
    // INFERRED: no display/creature/source data is modeled; the legacy
    // GetPetInfoByPetID returns use speciesID and empty strings the same way.
    for field in ["sourceText", "description"] {
        let empty = create_string_static(state, "");
        table_set(state, info, field, empty);
    }
    for (field, value) in [
        ("speciesID", f64::from(pet.species_id)),
        ("displayID", f64::from(pet.species_id)),
        ("creatureID", f64::from(pet.species_id)),
        ("icon", f64::from(pet.icon)),
        ("petType", f64::from(pet.pet_type_index())),
    ] {
        table_set(state, info, field, Val::Num(value));
    }
    encode_species_flags(state, info, pet);
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn encode_species_flags(state: &mut LuaState, info: Val, pet: &PetData) {
    for (field, value) in [
        ("canBattle", pet.quality > 0),
        // INFERRED: trade/uniqueness flags are not modeled per species.
        ("tradable", false),
        ("unique", false),
        ("obtainable", true),
        ("canAttachToDecor", pet.can_attach_to_decor),
    ] {
        table_set(state, info, field, Val::Bool(value));
    }
    if let Some(scale) = pet.creature_model_scale {
        table_set(state, info, "creatureModelScale", Val::Num(scale));
    }
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
fn encode_owned_fields(state: &mut LuaState, info: Val, pet: &PetData) {
    let custom_name = custom_name_val(state, pet);
    table_set(state, info, "customName", custom_name);
    for (field, value) in [
        ("petLevel", f64::from(pet.level)),
        ("xp", PET_XP),
        ("maxXP", PET_MAX_XP),
    ] {
        table_set(state, info, field, Val::Num(value));
    }
    table_set(state, info, "isFavorite", Val::Bool(pet.is_favorite));
    // INFERRED: only owned, non-wild pets are modeled.
    table_set(state, info, "isWild", Val::Bool(false));
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) fn register_pet_table_queries(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_PetJournal")?;
    // Forever 70707 PetJournalInfoDocumentation.lua:149,165.
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPetInfoTableBySpeciesID",
        pet_get_info_table_by_species_id,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPetInfoTableByPetID",
        pet_get_info_table_by_pet_id,
    )
}

fn matches_collection_filters(sim: &SimState, pet: &PetData) -> bool {
    #[cfg(feature = "client-retail")]
    return sim.world.pet_journal_state.filters.includes(pet);
    #[cfg(feature = "client-wowforever")]
    return sim.world.forever_pet_filters.includes(pet);
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    {
        let _ = (sim, pet);
        true
    }
}

// Existing simulator stat projection; shared by GetPetStats and companion links.
const BASE_PET_HEALTH: i32 = 100;
const PET_HEALTH_PER_LEVEL: i32 = 20;
const PET_HEALTH_PER_RARITY: i32 = 10;
const BASE_PET_ATTACK: i32 = 10;
const PET_ATTACK_PER_LEVEL: i32 = 2;
const BASE_PET_SPEED: i32 = 10;

pub(crate) fn pet_stats(pet: &PetData) -> (i32, i32, i32, i32) {
    let level = pet.level.max(1);
    let rarity = pet.quality.max(1);
    let max_health =
        BASE_PET_HEALTH + (level * PET_HEALTH_PER_LEVEL) + (rarity * PET_HEALTH_PER_RARITY);
    let attack = BASE_PET_ATTACK + (level * PET_ATTACK_PER_LEVEL) + rarity;
    let speed = BASE_PET_SPEED + level + rarity;
    (max_health, attack, speed, rarity)
}

// VERIFIED (R88h210): the Retail wrapper returns zero values for a missing
// owned pet and formats the creature name and eight fields for a matched row.
#[cfg(feature = "client-retail")]
fn retail_battle_pet_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let Some(pet) = find_pet_by_pet_id(state, &id).filter(|pet| pet.is_collected) else {
        return Ok(0);
    };
    let link = encode_retail_battle_pet_link(&pet);
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn encode_retail_battle_pet_link(pet: &PetData) -> String {
    use crate::lua_api::globals::strings::string_data::game_enums::ITEM_QUALITY_COLORS_DATA;
    let Some(display) = pet.journal_display_id() else {
        return String::new();
    };
    let (health, power, speed, stats_quality) = pet_stats(pet);
    let raw = stats_quality - 1;
    let Some(&(_, _, _, _, color)) = ITEM_QUALITY_COLORS_DATA.iter().find(|row| row.0 == raw)
    else {
        return String::new();
    };
    let PetData {
        species_id,
        level,
        pet_id,
        name,
        ..
    } = pet;
    format!(
        "|c{color}|Hbattlepet:{species_id}:{level}:{raw}:{health}:{power}:{speed}:{pet_id}:{display}|h[{name}]|h|r"
    )
}

// Retail and Forever PetJournalInfoDocumentation.lua:61. VERIFIED R88h239 (Forever): the index selects a species; no pet stats or nickname
// are part of the native nonbattlepet link. The catalog supplies its caption.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn companion_link_at_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        index
            .checked_sub(1)
            .and_then(|slot| displayed_pets(&sim).nth(slot as usize))
            .map(|pet| (pet.species_id, pet.name.clone()))
    };
    let link = row.map_or_else(String::new, |(species, name)| {
        let [a, r, g, b] = normal_font_argb(state);
        format!("|c{a:02x}{r:02x}{g:02x}{b:02x}|Hnonbattlepet:{species}|h[{name}]|h|r")
    });
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn normal_font_argb(state: &mut LuaState) -> [u8; 4] {
    // INFERRED: the Retail companion caption uses the published normal text color.
    let Some((r, g, b, a)) =
        crate::lua_api::global_colors::global_color_rgba(state, "NORMAL_FONT_COLOR")
    else {
        return 0xffff00ff_u32.to_be_bytes();
    };
    [a, r, g, b].map(|channel| (channel * 255.0).round() as u8)
}

#[cfg(feature = "client-wowforever")]
fn normal_font_argb(state: &LuaState) -> [u8; 4] {
    // VERIFIED R88h239: native missing named-color value is opaque magenta.
    const MISSING_NAMED_COLOR: [u8; 4] = 0xffff00ff_u32.to_be_bytes();
    let Ok(sim) = borrow_state(state) else {
        return MISSING_NAMED_COLOR;
    };
    let Some([r, g, b, a]) = sim.supplied_ui_colors.as_ref().and_then(|colors| {
        colors
            .iter()
            .find(|(tag, _)| tag == "NORMAL_FONT_COLOR")
            .map(|(_, rgba)| *rgba)
    }) else {
        return MISSING_NAMED_COLOR;
    };
    [a, r, g, b].map(|channel| (channel * 255.0).round() as u8)
}

// INFERRED: preserve Forever's own companion hyperlink projection.
#[cfg(feature = "client-wowforever")]
fn forever_battle_pet_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let Some(pet) = find_pet_by_pet_id(state, &id).filter(|pet| pet.is_collected) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let link = encode_forever_companion_link(&pet);
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn encode_forever_companion_link(pet: &PetData) -> String {
    let (health, power, speed, rarity) = pet_stats(pet);
    let name = pet.custom_name.as_deref().unwrap_or(&pet.name);
    format!(
        "|Hbattlepet:{}:{}:{rarity}:{health}:{power}:{speed}|h[{name}]|h",
        pet.species_id, pet.level
    )
}
