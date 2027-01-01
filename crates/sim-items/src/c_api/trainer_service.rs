#[cfg(ptr_forever_api)]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
#[cfg(ptr_forever_api)]
use crate::lua_api::methods::{create_table, table_get, table_set, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::FromStack;
#[cfg(ptr_forever_api)]
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
#[cfg(ptr_forever_api)]
use rilua::LuaApiMut;
use rilua::LuaResult;
#[cfg(ptr_forever_api)]
use rilua::Val;
use rilua::vm::state::LuaState;
#[cfg(ptr_forever_api)]
use rilua::vm::{gc::arena::GcRef, table::Table};
#[cfg(ptr_forever_api)]
pub use sim_base::c_api::trainer_service::TrainerAbilityRequirement;
pub use sim_base::c_api::trainer_service::TrainerService;
pub use sim_base::c_api::trainer_service::TrainerServiceType;
#[cfg(ptr_forever_api)]
pub use sim_base::c_api::trainer_service::TrainerSkillRequirement;
pub use sim_base::c_api::trainer_service::TrainerType;

/// `GetTrainerGreetingText()`.
pub fn get_greeting(state: &mut LuaState) -> LuaResult<u32> {
    let text = borrow_state(state)?.trainer.greeting.clone();
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

/// `A_Admin.SetTrainerGreeting(text)`.
pub fn set_greeting(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.trainer.greeting = text;
    fire_named_event_state(state, "TRAINER_UPDATE", &[]);
    Ok(0)
}

#[cfg(ptr_forever_api)]
const TRAINER_FUNCTION: &str = "A_Admin.SetTrainerServices";

#[cfg(ptr_forever_api)]
/// `A_Admin.SetTrainerServices(rows)` (Forever only) replaces the
/// host-supplied trainer rows behind the legacy trainer globals. Row
/// fields follow the consumer reads in Blizzard_TrainerUI: `spellID`,
/// `name` (required), `subText`, `serviceType`, `icon`, `cost`,
/// `requiredLevel`, `category`, `isProfession`, and optional
/// `requiredSkill` / `abilityRequirements` requirement rows. Invalid
/// fields raise `A_Admin.SetTrainerServices: invalid <field>` before any
/// change. Fires `TRAINER_UPDATE` only when the trainer frame is open.
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTrainerServices", set_trainer_services_fn)
}

#[cfg(ptr_forever_api)]
fn set_trainer_services_fn(state: &mut LuaState) -> LuaResult<u32> {
    let services = read_trainer_services(state, stack_val(state, 1))?;
    {
        let model = &mut borrow_state_mut(state)?.trainer;
        model.services = services;
        model.selected_service_index = None;
    }
    if trainer_frame_open(state) {
        dispatch_event_now(state, "TRAINER_UPDATE", &[])?;
    }
    Ok(0)
}

#[cfg(ptr_forever_api)]
fn trainer_frame_open(state: &mut LuaState) -> bool {
    // Frame methods live in the attached metatable index, so a raw table
    // read cannot observe `IsShown`. The loaded frame global is the
    // open check: `ClassTrainerFrame_OnEvent` is registered only after
    // the LoD addon loads, and a hidden frame ignores the update.
    matches!(
        LuaApiMut::get_global_val(state, "ClassTrainerFrame"),
        Val::Table(_)
    )
}

#[cfg(ptr_forever_api)]
fn read_trainer_services(state: &mut LuaState, value: Val) -> LuaResult<Vec<TrainerService>> {
    let Val::Table(array) = value else {
        return Err(rilua::runtime_error(format!(
            "{TRAINER_FUNCTION}: expected an array of trainer service rows"
        )));
    };
    let length = state
        .gc
        .tables
        .get(array)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    let mut services = Vec::with_capacity(length);
    for index in 1..=length {
        let row = state
            .gc
            .tables
            .get(array)
            .map_or(Val::Nil, |table| table.get_int(index as i64));
        services.push(read_trainer_service(state, row)?);
    }
    Ok(services)
}

#[cfg(ptr_forever_api)]
fn read_trainer_service(state: &mut LuaState, value: Val) -> LuaResult<TrainerService> {
    let Val::Table(_) = value else {
        return Err(rilua::runtime_error(format!(
            "{TRAINER_FUNCTION}: expected a trainer service table"
        )));
    };
    Ok(TrainerService {
        spell_id: read_trainer_u32_opt(state, value, "spellID")?,
        name: read_trainer_text_req(state, value, "name")?,
        sub_text: read_trainer_text_opt(state, value, "subText")?,
        service_type: read_trainer_type(state, value)?,
        icon: read_trainer_u32_opt(state, value, "icon")?,
        cost: read_trainer_u64_opt(state, value, "cost")?,
        required_level: read_trainer_level_opt(state, value)?,
        required_skill: read_trainer_skill_req(state, value)?,
        ability_requirements: read_trainer_ability_reqs(state, value)?,
        is_profession: read_trainer_bool(state, value, "isProfession")?,
        category: read_trainer_category(state, value)?,
    })
}

#[cfg(ptr_forever_api)]
fn read_trainer_skill_req(
    state: &mut LuaState,
    row: Val,
) -> LuaResult<Option<TrainerSkillRequirement>> {
    match table_get(state, row, "requiredSkill") {
        Val::Nil => Ok(None),
        req @ Val::Table(_) => Ok(Some(TrainerSkillRequirement {
            name: read_trainer_text_req(state, req, "name")?,
            rank: read_trainer_u32_opt(state, req, "rank")?,
            met: read_trainer_bool(state, req, "met")?,
        })),
        _ => Err(trainer_invalid("requiredSkill")),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_ability_reqs(
    state: &mut LuaState,
    row: Val,
) -> LuaResult<Vec<TrainerAbilityRequirement>> {
    let Val::Table(array) = table_get(state, row, "abilityRequirements") else {
        return match table_get(state, row, "abilityRequirements") {
            Val::Nil => Ok(Vec::new()),
            _ => Err(trainer_invalid("abilityRequirements")),
        };
    };
    let length = state
        .gc
        .tables
        .get(array)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    let mut reqs = Vec::with_capacity(length);
    for index in 1..=length {
        reqs.push(read_trainer_ability_req(state, array, index)?);
    }
    Ok(reqs)
}

#[cfg(ptr_forever_api)]
fn read_trainer_ability_req(
    state: &mut LuaState,
    array: rilua::vm::gc::arena::GcRef<Table>,
    index: usize,
) -> LuaResult<TrainerAbilityRequirement> {
    let Val::Table(_) = state
        .gc
        .tables
        .get(array)
        .map_or(Val::Nil, |table| table.get_int(index as i64))
    else {
        return Err(trainer_invalid("abilityRequirements"));
    };
    let item = state
        .gc
        .tables
        .get(array)
        .map_or(Val::Nil, |table| table.get_int(index as i64));
    Ok(TrainerAbilityRequirement {
        name: read_trainer_text_req(state, item, "name")?,
        met: read_trainer_bool(state, item, "met")?,
    })
}

#[cfg(ptr_forever_api)]
fn read_trainer_category(state: &mut LuaState, row: Val) -> LuaResult<Option<String>> {
    match table_get(state, row, "category") {
        Val::Nil => Ok(None),
        value @ Val::Str(_) => {
            let text = val_to_string(state, value).ok_or_else(|| trainer_invalid("category"))?;
            if text.is_empty() {
                Err(trainer_invalid("category"))
            } else {
                Ok(Some(text))
            }
        }
        _ => Err(trainer_invalid("category")),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_type(state: &mut LuaState, row: Val) -> LuaResult<TrainerServiceType> {
    match table_get(state, row, "serviceType") {
        Val::Nil => Ok(TrainerServiceType::Available),
        value @ Val::Str(_) => match val_to_string(state, value).as_deref() {
            Some("available") => Ok(TrainerServiceType::Available),
            Some("unavailable") => Ok(TrainerServiceType::Unavailable),
            Some("used") => Ok(TrainerServiceType::Used),
            _ => Err(trainer_invalid("serviceType")),
        },
        _ => Err(trainer_invalid("serviceType")),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_level_opt(state: &mut LuaState, row: Val) -> LuaResult<Option<u32>> {
    match table_get(state, row, "requiredLevel") {
        Val::Nil => Ok(None),
        Val::Num(v) if v.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&v) && v >= 1.0 => {
            Ok(Some(v as u32))
        }
        _ => Err(trainer_invalid("requiredLevel")),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_text_req(state: &mut LuaState, row: Val, key: &str) -> LuaResult<String> {
    match table_get(state, row, key) {
        value @ Val::Str(_) => {
            let text = val_to_string(state, value).ok_or_else(|| trainer_invalid(key))?;
            if text.is_empty() {
                Err(trainer_invalid(key))
            } else {
                Ok(text)
            }
        }
        _ => Err(trainer_invalid(key)),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_text_opt(state: &mut LuaState, row: Val, key: &str) -> LuaResult<String> {
    match table_get(state, row, key) {
        Val::Nil => Ok(String::new()),
        value @ Val::Str(_) => val_to_string(state, value).ok_or_else(|| trainer_invalid(key)),
        _ => Err(trainer_invalid(key)),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_bool(state: &mut LuaState, row: Val, key: &str) -> LuaResult<bool> {
    match table_get(state, row, key) {
        Val::Nil => Ok(false),
        Val::Bool(v) => Ok(v),
        _ => Err(trainer_invalid(key)),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_u32_opt(state: &mut LuaState, row: Val, key: &str) -> LuaResult<u32> {
    match table_get(state, row, key) {
        Val::Nil => Ok(0),
        Val::Num(v) if v.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&v) => Ok(v as u32),
        _ => Err(trainer_invalid(key)),
    }
}

#[cfg(ptr_forever_api)]
fn read_trainer_u64_opt(state: &mut LuaState, row: Val, key: &str) -> LuaResult<u64> {
    match table_get(state, row, key) {
        Val::Nil => Ok(0),
        Val::Num(v) if v.fract() == 0.0 && v >= 0.0 && v <= 1.8446744073709552e19 => Ok(v as u64),
        _ => Err(trainer_invalid(key)),
    }
}

#[cfg(ptr_forever_api)]
fn trainer_invalid(key: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("{TRAINER_FUNCTION}: invalid {key}"))
}

// Forever TrainerDocumentation.lua:7-44 declares these C_Trainer methods;
// TrainerConstantsDocumentation.lua:5-18 defines TrainerType values.
#[cfg(ptr_forever_api)]
pub fn register_trainer_namespace(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    register_trainer_type_enum(state);
    table_set_rust_fn_static(
        state,
        namespace,
        "GetCategorizeTrainerUI",
        get_categorize_trainer_ui,
    )?;
    table_set_rust_fn_static(state, namespace, "GetTrainerType", get_trainer_type)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetCategorizeTrainerUI",
        set_categorize_trainer_ui,
    )
}

#[cfg(ptr_forever_api)]
fn register_trainer_type_enum(state: &mut LuaState) {
    let global = Val::Table(state.global);
    let enum_table = ensure_table_field(state, global, "Enum");
    let trainer_type = ensure_table_field(state, enum_table, "TrainerType");
    table_set(state, trainer_type, "General", Val::Num(0.0));
    table_set(state, trainer_type, "TalentsObsolete", Val::Num(1.0));
    table_set(state, trainer_type, "Tradeskills", Val::Num(2.0));
    table_set(state, trainer_type, "Pet", Val::Num(3.0));
    let metadata = create_table_with_metadata(state);
    table_set(state, enum_table, "TrainerTypeMeta", metadata);
}

#[cfg(ptr_forever_api)]
fn ensure_table_field(state: &mut LuaState, parent: Val, key: &str) -> Val {
    let existing = table_get(state, parent, key);
    if matches!(existing, Val::Table(_)) {
        return existing;
    }
    let created = create_table(state);
    table_set(state, parent, key, created);
    created
}

#[cfg(ptr_forever_api)]
fn create_table_with_metadata(state: &mut LuaState) -> Val {
    let metadata = create_table(state);
    table_set(state, metadata, "MinValue", Val::Num(0.0));
    table_set(state, metadata, "MaxValue", Val::Num(3.0));
    table_set(state, metadata, "NumValues", Val::Num(4.0));
    metadata
}

#[cfg(ptr_forever_api)]
fn get_categorize_trainer_ui(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.trainer.categorize_ui;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn get_trainer_type(state: &mut LuaState) -> LuaResult<u32> {
    let trainer_type = borrow_state(state)?.trainer.trainer_type.enum_value();
    state.push(Val::Num(trainer_type));
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn set_categorize_trainer_ui(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.trainer.categorize_ui = enabled;
    Ok(0)
}

pub const TRAINER_SERVICE_USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetTrainerService(serviceIndex)";
