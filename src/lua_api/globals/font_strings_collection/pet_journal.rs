//! C_PetJournal namespace.

use crate::c_api::c_pet_journal::PET_MAX_XP;
use crate::c_api::c_pet_journal::PET_XP;
use crate::c_api::c_pet_journal::custom_name_val;
use crate::c_api::c_pet_journal::find_pet_by_pet_id;
use crate::c_api::c_pet_journal::find_pet_by_species_id;
use crate::c_api::c_pet_journal::journal_trade_flags;
use crate::c_api::c_pet_journal::set_search_filter;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::state_types::PetData;
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::find_forever_pet_by_id;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::find_pet_by_index;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::pet_get_model_scene_info_by_species_id;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::pet_index_from_stack;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::push_species_name_icon_type;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_count_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_default_filter_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_fanfare_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_journal_state_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_loadout_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_mutation_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_predicate_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_summon_stubs;
use sim_frames::lua_api::globals::font_strings_collection::pet_journal::register_pet_type_source_filter_stubs;

use super::set_global_val;

fn push_pet_info_by_index(state: &mut LuaState, pet: &PetData) -> u32 {
    let pet_id =
        if pet.pet_id.is_empty() || (cfg!(feature = "client-wowforever") && !pet.is_collected) {
            Val::Nil
        } else {
            create_string(state, &pet.pet_id)
        };
    let custom_name = custom_name_val(state, pet);
    state.push(pet_id);
    state.push(Val::Num(pet.species_id as f64));
    state.push(Val::Bool(pet.is_collected));
    state.push(custom_name);
    state.push(Val::Num(pet.level as f64));
    state.push(Val::Bool(pet.is_favorite));
    state.push(Val::Bool(false));
    if cfg!(feature = "client-wowforever") {
        return 7 + push_forever_species(state, pet, pet.is_collected);
    }
    push_species_name_icon_type(state, pet);
    10
}

fn push_forever_species(state: &mut LuaState, pet: &PetData, owned: bool) -> u32 {
    // INFERRED: a zero species key models a found instance without a species row.
    if pet.species_id == 0 {
        return 0;
    }
    push_species_name_icon_type(state, pet);
    state.push(Val::Num(pet.species_id as f64));
    // VERIFIED base texts for 39 and 40 are empty. Other Forever texts and
    // flags are UNKNOWN; retain the supplied scenario defaults, not Retail rows.
    push_species_text_and_flags(state, pet, None, owned);
    state.push(Val::Bool(true));
    11
}

fn push_species_text_and_flags(
    state: &mut LuaState,
    pet: &PetData,
    metadata: Option<&crate::c_api::c_pet_item::PetItem>,
    owned: bool,
) {
    let (source, description) = metadata.map_or(("", ""), |row| {
        (row.source.as_str(), row.description.as_str())
    });
    let (tradeable, unique) = journal_trade_flags(state, pet, metadata, owned);
    let source = create_string(state, source);
    let description = create_string(state, description);
    state.push(source);
    state.push(description);
    for value in [false, pet.quality > 0, tradeable, unique] {
        state.push(Val::Bool(value));
    }
}

fn push_pet_info_by_pet_id(state: &mut LuaState, pet: &PetData) -> u32 {
    use crate::c_api::c_pet_item::species_metadata;
    let metadata = species_metadata(pet.species_id);
    let custom_name = custom_name_val(state, pet);
    state.push(Val::Num(pet.species_id as f64));
    state.push(custom_name);
    state.push(Val::Num(pet.level as f64));
    state.push(Val::Num(PET_XP));
    state.push(Val::Num(PET_MAX_XP));
    let display = pet.journal_display_id();
    state.push(display.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    state.push(Val::Bool(pet.is_favorite));
    if cfg!(feature = "client-wowforever") {
        return 7 + push_forever_species(state, pet, true);
    }
    push_species_name_icon_type(state, pet);
    state.push(Val::Num(pet.species_id as f64));
    push_species_text_and_flags(state, pet, metadata, true);
    17
}

fn push_pet_info_by_species_id(state: &mut LuaState, pet: &PetData) -> u32 {
    use crate::c_api::c_pet_item::species_metadata;
    let metadata = species_metadata(pet.species_id);
    let name = create_string(state, &pet.name);
    state.push(name);
    state.push(Val::Num(pet.icon as f64));
    state.push(Val::Num(f64::from(pet.pet_type_index())));
    state.push(Val::Num(pet.species_id as f64));
    push_species_text_and_flags(state, pet, metadata, false);
    state.push(Val::Bool(true));
    state.push(Val::Num(pet.species_id as f64));
    12
}

fn pet_get_info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = pet_index_from_stack(state, 1) else {
        return Ok(0);
    };
    let pet = find_pet_by_index(state, index);
    let Some(pet) = pet else {
        return Ok(0);
    };
    Ok(push_pet_info_by_index(state, &pet))
}

fn pet_get_info_by_pet_id(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(feature = "client-wowforever") {
        return Ok(
            find_forever_pet_by_id(state).map_or(0, |pet| push_pet_info_by_pet_id(state, &pet))
        );
    }
    let value = stack_val(state, 1);
    let pet = match value {
        Val::Str(_) => {
            let Some(pet_id) = val_to_string(state, value) else {
                return Ok(0);
            };
            let species_id = pet_id.parse::<u32>().ok();
            let pet = find_pet_by_pet_id(state, &pet_id);
            pet.or_else(|| {
                species_id.and_then(|species_id| find_pet_by_species_id(state, species_id))
            })
        }
        Val::Num(species_id) => find_pet_by_species_id(state, species_id as u32),
        _ => return Ok(0),
    };
    let Some(pet) = pet else {
        return Ok(0);
    };
    Ok(push_pet_info_by_pet_id(state, &pet))
}

fn pet_get_info_by_species_id(state: &mut LuaState) -> LuaResult<u32> {
    let species_id = u32::from_stack(state, 1)?;
    let pet = find_pet_by_species_id(state, species_id);
    let Some(pet) = pet else {
        return Ok(0);
    };
    Ok(push_pet_info_by_species_id(state, &pet))
}

pub fn register_rilua_pet_journal(lua: &mut rilua::Lua) -> LuaResult<()> {
    let tb = TableBuilder::new(lua.state_mut());
    let tb = register_pet_fanfare_stubs(tb)?;
    let tb = register_pet_filter_stubs(tb)?;
    let tb = register_pet_count_stubs(tb)?;
    let tb = register_pet_info_stubs(tb)?;
    #[cfg(not(feature = "retail-12-1-5"))]
    let tb = tb.set_function("SetAbility", |_state| Ok(0))?;
    let tb = register_pet_loadout_stubs(tb)?;
    let tb = register_pet_summon_stubs(tb)?;
    let tb = register_pet_journal_state_stubs(tb)?;
    let tb = register_pet_mutation_stubs(tb)?;
    let tb = register_pet_predicate_stubs(tb)?;
    #[cfg(not(feature = "client-wrath"))]
    let tb = tb.set_function(
        "PetCanBeReleased",
        crate::c_api::c_pet_journal::pet_can_be_released,
    )?;
    let t = tb.build();

    set_global_val(lua.state_mut(), "C_PetJournal", t);
    crate::c_api::c_pet_journal_hover::register(lua.state_mut())?;
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::c_pet_journal::abilities::register(lua.state_mut())?;
    #[cfg(collections_api)]
    crate::c_api::c_pet_journal::register(lua.state_mut())?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    crate::c_api::c_pet_journal::register_pet_table_queries(lua.state_mut())?;
    crate::c_api::c_pet_item::register(lua.state_mut())
}

fn register_pet_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    let tb = register_pet_default_filter_stubs(tb)?;
    let tb = register_pet_type_source_filter_stubs(tb)?;
    register_pet_misc_filter_stubs(tb)
}

fn register_pet_misc_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsFilterChecked", |state| false.into_stack(state))?
        .set_function("SetFilterChecked", |_state| Ok(0))?
        .set_function("SetSearchFilter", set_search_filter)
}

fn register_pet_info_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let tb = tb.set_function("GetBattlePetLink", |state| {
        state.push(Val::Nil);
        Ok(1)
    })?;
    let tb = tb
        .set_function("GetPetInfoByIndex", pet_get_info_by_index)?
        .set_function("GetPetInfoByPetID", pet_get_info_by_pet_id)?
        .set_function("GetPetInfoBySpeciesID", pet_get_info_by_species_id)?;
    tb.set_function(
        "GetPetModelSceneInfoBySpeciesID",
        pet_get_model_scene_info_by_species_id,
    )
}
