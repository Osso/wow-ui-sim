//! Host-supplied 2D tabard vendor presentation; native palettes and 3D are unknown.
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, call_function_state};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};

#[derive(Debug)]
pub(crate) struct TabardVendorState {
    guild: bool,
    can_save: bool,
    emblems: Vec<(u32, u32)>,
    selected: usize,
}

impl Default for TabardVendorState {
    fn default() -> Self {
        // INFERRED R88h128: unsupplied guild-vendor demo has no known
        // palettes or save permission. This is not a native default claim.
        Self {
            guild: true,
            can_save: false,
            emblems: Vec::new(),
            selected: 0,
        }
    }
}

impl TabardVendorState {
    pub(crate) fn reset_selection(&mut self) {
        self.selected = 0;
    }

    /// `Enum.PlayerInteractionType`: `GuildTabardVendor` or `PersonalTabardVendor`.
    pub(crate) fn interaction_type(&self) -> i32 {
        if self.guild { 14 } else { 65 }
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetTabardCreationCost", read_cost)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTabardVendorScenario", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let guild = bool::from_stack(state, 1)?;
    let can_save = bool::from_stack(state, 2)?;
    let upper = u32::from_stack(state, 3)?;
    let lower = u32::from_stack(state, 4)?;
    let mut emblems = vec![(upper, lower)];
    if let (Some(upper), Some(lower)) = (
        Option::<u32>::from_stack(state, 5)?,
        Option::<u32>::from_stack(state, 6)?,
    ) {
        emblems.push((upper, lower));
    }
    borrow_state_mut(state)?.tabard_vendor = TabardVendorState {
        guild,
        can_save,
        emblems,
        selected: 0,
    };
    Ok(0)
}

/// FrameAPITabardModelBaseDocumentation.lua:8–88, Retail. The native method lists of the
/// other clients have these names. Wrath has no list; its `FrameXML/TabardFrame.lua` calls
/// all of them but `IsGuildTabard`.
pub(crate) const TABARD_MODEL_METHODS: &[(&str, rilua::RustFn)] = &[
    ("InitializeTabardColors", initialize),
    ("CycleVariation", cycle),
    ("GetUpperEmblemTexture", upper_emblem),
    ("GetLowerEmblemTexture", lower_emblem),
    ("IsGuildTabard", is_guild),
    ("CanSaveTabardNow", can_save),
    ("Save", save),
    ("GetUpperEmblemFile", |state| {
        push_emblem_file(state, |emblem| emblem.0)
    }),
    ("GetLowerEmblemFile", |state| {
        push_emblem_file(state, |emblem| emblem.1)
    }),
    // The native palettes are unknown, so no background and no border has a file.
    ("GetUpperBackgroundFileName", no_file),
    ("GetLowerBackgroundFileName", no_file),
    ("GetUpperBorderFile", no_file),
    ("GetLowerBorderFile", no_file),
];

fn initialize(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.tabard_vendor.reset_selection();
    sim.tabard_frame_open = true;
    Ok(0)
}

fn cycle(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 2)?;
    let delta = i32::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let vendor = &mut sim.tabard_vendor;
    // Only complete icon variants are supplied. Native palettes for the
    // remaining four controls are not modeled.
    if index == 1 && !vendor.emblems.is_empty() {
        vendor.selected = (vendor.selected as i64 + i64::from(delta))
            .rem_euclid(vendor.emblems.len() as i64) as usize;
    }
    Ok(0)
}

fn assign_emblem(state: &mut LuaState, upper: bool) -> LuaResult<u32> {
    let id = {
        let sim = borrow_state(state)?;
        let model = &sim.tabard_vendor;
        model
            .emblems
            .get(model.selected)
            .map(|&(top, bottom)| if upper { top } else { bottom })
    };
    let texture = stack_val(state, 2);
    let value = id.map_or(Val::Nil, |id| Val::Num(f64::from(id)));
    let key = state.gc.intern_string_static(b"SetTexture");
    let method = state.gettable(texture, Val::Str(key))?;
    call_function_state(state, method, &[texture, value])?;
    Ok(0)
}

fn upper_emblem(state: &mut LuaState) -> LuaResult<u32> {
    assign_emblem(state, true)
}
fn lower_emblem(state: &mut LuaState) -> LuaResult<u32> {
    assign_emblem(state, false)
}

fn push_emblem_file(state: &mut LuaState, half: fn((u32, u32)) -> u32) -> LuaResult<u32> {
    let file = {
        let sim = borrow_state(state)?;
        let vendor = &sim.tabard_vendor;
        vendor.emblems.get(vendor.selected).copied().map_or(0, half)
    };
    state.push(Val::Num(f64::from(file)));
    Ok(1)
}

fn no_file(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// VERIFIED (clean-room answer 651m): the save of a guild tabard waits for the server, which
/// `TABARD_SAVE_PENDING` tells; a player without a guild gets an error. A personal tabard sends
/// neither. No server answers here. INFERRED: nothing happens without the save permission.
fn save(state: &mut LuaState) -> LuaResult<u32> {
    let (guild_tabard, can_save, in_guild) = {
        let sim = borrow_state(state)?;
        let vendor = &sim.tabard_vendor;
        (
            vendor.guild,
            vendor.can_save,
            sim.world.guild_name.is_some(),
        )
    };
    if !guild_tabard {
        return Ok(0);
    }
    if !in_guild {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_GUILDEMBLEM_NOGUILD",
            "ERR_GUILDEMBLEM_NOGUILD",
        )?;
    } else if can_save {
        dispatch_event_now(state, "TABARD_SAVE_PENDING", &[])?;
    }
    Ok(0)
}

fn is_guild(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.tabard_vendor.guild;
    state.push(Val::Bool(value));
    Ok(1)
}

fn can_save(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.tabard_vendor.can_save;
    state.push(Val::Bool(value));
    Ok(1)
}

fn read_cost(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED R88h163: Retail and Forever return 100,000 copper. INFERRED for Mists,
    // Era, Anniversary and Wrath.
    state.push(Val::Num(100_000.0));
    Ok(1)
}
