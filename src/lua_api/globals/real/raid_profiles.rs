//! Raid frame profiles of the account, which Retail, PTR and Forever still have.
//!
//! Evidence: clean-room answer 651d. The option names are those of the Classic raid frames; their
//! default values and the group of each name are INFERRED.

use crate::c_api::helpers::{usage_number, usage_text};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static, val_to_string,
};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};

const MAX_PROFILES: usize = 5;

#[derive(Clone, Copy, PartialEq)]
enum OptionValue {
    Flag(bool),
    Size(f64),
    /// One of the listed words.
    Choice(&'static str, &'static [&'static str]),
}

use OptionValue::{Choice, Flag, Size};

const SORT_MODES: &[&str] = &["role", "group", "alphabetical"];
const HEALTH_TEXTS: &[&str] = &["none", "health", "losthealth", "perc"];

const OPTIONS: [(&str, OptionValue); 25] = [
    ("locked", Flag(true)),
    ("shown", Flag(true)),
    ("keepGroupsTogether", Flag(false)),
    ("horizontalGroups", Flag(false)),
    ("sortBy", Choice("role", SORT_MODES)),
    ("displayHealPrediction", Flag(true)),
    ("displayPowerBar", Flag(false)),
    ("displayAggroHighlight", Flag(true)),
    ("useClassColors", Flag(false)),
    ("displayPets", Flag(false)),
    ("displayMainTankAndAssist", Flag(true)),
    ("displayBorder", Flag(true)),
    ("displayNonBossDebuffs", Flag(true)),
    ("displayOnlyDispellableDebuffs", Flag(false)),
    ("healthText", Choice("none", HEALTH_TEXTS)),
    ("frameHeight", Size(36.0)),
    ("frameWidth", Size(72.0)),
    ("autoActivate2Players", Flag(false)),
    ("autoActivate3Players", Flag(false)),
    ("autoActivate5Players", Flag(false)),
    ("autoActivate10Players", Flag(false)),
    ("autoActivateSpec1", Flag(false)),
    ("autoActivateSpec2", Flag(false)),
    ("autoActivatePvP", Flag(false)),
    ("autoActivatePvE", Flag(false)),
];

type OptionValues = [OptionValue; OPTIONS.len()];

#[derive(Clone)]
struct SavedPosition {
    dynamic: bool,
    /// The top, bottom and left points with their distances.
    points: [(String, u16); 3],
}

#[derive(Clone)]
struct RaidProfile {
    name: String,
    options: OptionValues,
    position: SavedPosition,
}

impl RaidProfile {
    fn new(name: String) -> Self {
        let point = |name: &str| (name.to_owned(), 0);
        Self {
            name,
            options: OPTIONS.map(|(_, value)| value),
            position: SavedPosition {
                dynamic: true,
                points: [point("TOP"), point("BOTTOM"), point("LEFT")],
            },
        }
    }
}

#[derive(Default)]
pub(crate) struct RaidProfiles {
    profiles: Vec<RaidProfile>,
    /// The profile name and options of `SaveRaidProfileCopy`.
    saved_copy: Option<(String, OptionValues)>,
}

impl RaidProfiles {
    fn find(&self, name: &str) -> Option<&RaidProfile> {
        self.profiles.iter().find(|profile| profile.name == name)
    }

    fn find_mut(&mut self, name: &str) -> Option<&mut RaidProfile> {
        self.profiles
            .iter_mut()
            .find(|profile| profile.name == name)
    }

    fn create(&mut self, name: String, base: Option<&str>) -> Result<(), &'static str> {
        if self.find(&name).is_some() {
            return Err("A raid profile with that name already exists");
        }
        if self.profiles.len() >= MAX_PROFILES {
            return Err("The maximum number of raid profiles exists");
        }
        let base = base.and_then(|base| self.find(base)).cloned();
        let mut profile = base.unwrap_or_else(|| RaidProfile::new(String::new()));
        profile.name = name;
        self.profiles.push(profile);
        Ok(())
    }

    fn has_unsaved_changes(&self) -> bool {
        self.saved_copy.as_ref().is_some_and(|(name, options)| {
            self.find(name)
                .is_some_and(|profile| profile.options != *options)
        })
    }
}

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("CreateNewRaidProfile", create_profile),
    ("DeleteRaidProfile", delete_profile),
    ("GetMaxNumCUFProfiles", |state| {
        push(state, Val::Num(MAX_PROFILES as f64))
    }),
    ("GetNumRaidProfiles", |state| {
        let count = borrow_state(state)?.raid_profiles.profiles.len();
        push(state, Val::Num(count as f64))
    }),
    ("GetRaidProfileFlattenedOptions", flattened_options),
    ("GetRaidProfileName", profile_name),
    ("GetRaidProfileOption", profile_option),
    ("GetRaidProfileSavedPosition", saved_position),
    // INFERRED: the profiles arrive with the login.
    ("HasLoadedCUFProfiles", |state| {
        let loaded = borrow_state(state)?.is_logged_in;
        push(state, Val::Bool(loaded))
    }),
    ("RaidProfileExists", profile_exists),
    ("RaidProfileHasUnsavedChanges", |state| {
        let changed = borrow_state(state)?.raid_profiles.has_unsaved_changes();
        push(state, Val::Bool(changed))
    }),
    ("RestoreRaidProfileFromCopy", restore_copy),
    ("SaveRaidProfileCopy", save_copy),
    ("SetRaidProfileOption", set_option),
    ("SetRaidProfileSavedPosition", set_saved_position),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

fn push(state: &mut LuaState, value: Val) -> LuaResult<u32> {
    state.push(value);
    Ok(1)
}

fn option_index(name: &str) -> LuaResult<usize> {
    OPTIONS
        .iter()
        .position(|(option, _)| *option == name)
        .ok_or_else(|| runtime_error(format!("Unknown raid profile option: {name}")))
}

fn push_option(state: &mut LuaState, value: OptionValue) -> Val {
    match value {
        Flag(flag) => Val::Bool(flag),
        Size(size) => Val::Num(size),
        Choice(word, _) => create_string(state, word),
    }
}

fn create_profile(state: &mut LuaState) -> LuaResult<u32> {
    let name = usage_text(
        state,
        1,
        "Usage: CreateNewRaidProfile(name [, baseOnProfile])",
    )?;
    let base = val_to_string(state, stack_val(state, 2));
    let created = borrow_state_mut(state)?
        .raid_profiles
        .create(name, base.as_deref());
    created.map_err(runtime_error)?;
    Ok(0)
}

fn delete_profile(state: &mut LuaState) -> LuaResult<u32> {
    let name = usage_text(state, 1, "Usage: DeleteRaidProfile(profile)")?;
    let mut sim = borrow_state_mut(state)?;
    sim.raid_profiles
        .profiles
        .retain(|profile| profile.name != name);
    Ok(0)
}

fn flattened_options(state: &mut LuaState) -> LuaResult<u32> {
    let name = usage_text(state, 1, "Usage: GetRaidProfileFlattenedOptions(profile)")?;
    let profile = borrow_state(state)?.raid_profiles.find(&name).cloned();
    let Some(profile) = profile else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    for ((option, _), value) in OPTIONS.iter().zip(profile.options) {
        // INFERRED: the option group that the client leaves out.
        if !option.starts_with("autoActivate") {
            let value = push_option(state, value);
            table_set_static(state, table, option, value);
        }
    }
    Ok(1)
}

fn profile_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = usage_number(state, 1, "Usage: GetRaidProfileName(index)")? as usize;
    let name = {
        let sim = borrow_state(state)?;
        let profile = index
            .checked_sub(1)
            .and_then(|index| sim.raid_profiles.profiles.get(index));
        profile.map(|profile| profile.name.clone())
    };
    let Some(name) = name else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    push(state, name)
}

fn profile_option(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: GetRaidProfileOption(profile, option)";
    let name = usage_text(state, 1, USAGE)?;
    let option = usage_text(state, 2, USAGE)?;
    let options = {
        let sim = borrow_state(state)?;
        sim.raid_profiles.find(&name).map(|found| found.options)
    };
    let Some(options) = options else {
        return Ok(0);
    };
    let value = push_option(state, options[option_index(&option)?]);
    push(state, value)
}

fn saved_position(state: &mut LuaState) -> LuaResult<u32> {
    let name = usage_text(state, 1, "Usage: GetRaidProfileSavedPosition(profile)")?;
    let position = {
        let sim = borrow_state(state)?;
        let profile = sim.raid_profiles.find(&name);
        profile.map(|profile| profile.position.clone())
    };
    let Some(position) = position else {
        return Ok(0);
    };
    state.push(Val::Bool(position.dynamic));
    for (point, distance) in &position.points {
        let point = create_string(state, point);
        state.push(point);
        state.push(Val::Num(f64::from(*distance)));
    }
    Ok(7)
}

fn profile_exists(state: &mut LuaState) -> LuaResult<u32> {
    let name = usage_text(state, 1, "Usage: RaidProfileExists(profile)")?;
    let exists = borrow_state(state)?.raid_profiles.find(&name).is_some();
    push(state, Val::Bool(exists))
}

fn save_copy(state: &mut LuaState) -> LuaResult<u32> {
    let name = usage_text(state, 1, "Usage: SaveRaidProfileCopy(profile)")?;
    let profiles = &mut borrow_state_mut(state)?.raid_profiles;
    if let Some(options) = profiles.find(&name).map(|profile| profile.options) {
        profiles.saved_copy = Some((name, options));
    }
    Ok(0)
}

fn restore_copy(state: &mut LuaState) -> LuaResult<u32> {
    let profiles = &mut borrow_state_mut(state)?.raid_profiles;
    if let Some((name, options)) = profiles.saved_copy.clone()
        && let Some(profile) = profiles.find_mut(&name)
    {
        profile.options = options;
    }
    Ok(0)
}

fn set_option(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: SetRaidProfileOption(profile, option, value)";
    let name = usage_text(state, 1, USAGE)?;
    let option = usage_text(state, 2, USAGE)?;
    if borrow_state(state)?.raid_profiles.find(&name).is_none() {
        return Ok(0);
    }
    let index = option_index(&option)?;
    let Some(value) = read_option(state, &option, OPTIONS[index].1)? else {
        return Ok(0);
    };
    if let Some(profile) = borrow_state_mut(state)?.raid_profiles.find_mut(&name) {
        profile.options[index] = value;
    }
    Ok(0)
}

/// The value at argument 3 for an option of the kind of `default`; `None` changes nothing.
fn read_option(
    state: &LuaState,
    option: &str,
    default: OptionValue,
) -> LuaResult<Option<OptionValue>> {
    let argument = stack_val(state, 3);
    Ok(match default {
        Flag(_) => Some(Flag(argument.is_truthy())),
        Size(_) => usage_number(state, 3, "").ok().map(Size),
        Choice(_, words) => {
            let word = val_to_string(state, argument).unwrap_or_default();
            let known = words.iter().find(|known| **known == word);
            let known = known
                .ok_or_else(|| runtime_error(format!("Invalid value for {option}: {word}")))?;
            Some(Choice(known, words))
        }
    })
}

fn set_saved_position(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: SetRaidProfileSavedPosition(profile, isDynamic, topPoint, topOffset, bottomPoint, bottomOffset, leftPoint, leftOffset)";
    let name = usage_text(state, 1, USAGE)?;
    let points = if stack_val(state, 2).is_truthy() {
        None
    } else {
        Some([
            read_point(state, 3, &["TOP", "BOTTOM"], USAGE)?,
            read_point(state, 5, &["TOP", "BOTTOM"], USAGE)?,
            read_point(state, 7, &["ATTACHED", "LEFT", "RIGHT"], USAGE)?,
        ])
    };
    if let Some(profile) = borrow_state_mut(state)?.raid_profiles.find_mut(&name) {
        profile.position.dynamic = points.is_none();
        if let Some(points) = points {
            profile.position.points = points;
        }
    }
    Ok(0)
}

fn read_point(
    state: &LuaState,
    index: i32,
    allowed: &[&str],
    usage: &str,
) -> LuaResult<(String, u16)> {
    let point = usage_text(state, index, usage)?;
    if !allowed.contains(&point.as_str()) {
        return Err(runtime_error(usage));
    }
    Ok((point, usage_number(state, index + 1, usage)? as u16))
}
