//! The design of the guild tabard. Contract: `docs/specs/guild-tabard.md`.

use crate::c_api::c_guild_info::GuildTabardMetadata;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::character_world::GuildLogo;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::{LuaApiMut, LuaResult, Val, runtime_error, vm::state::LuaState};

const TABLE: &str = include_str!("../../../../data/guild_tabard.tsv");

/// The choices of the tabard vendor: indices of the client tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabardDesign {
    emblem: u32,
    emblem_color: u32,
    border: u32,
    border_color: u32,
    background_color: u32,
}

/// A choice without a meaning for the simulator: the shipped character has a guild, so its tabard has a design.
const SHIPPED: TabardDesign = TabardDesign {
    emblem: 34,
    emblem_color: 14,
    border: 1,
    border_color: 14,
    background_color: 20,
};

impl TabardDesign {
    /// The file IDs of the upper and the lower half of each part, in the order of `GetGuildTabardFiles`.
    fn files(self) -> Option<[[u32; 2]; 3]> {
        Some([
            numbers(&format!("background {}", self.background_color))?,
            numbers(&format!("emblem {} {}", self.emblem, self.emblem_color))?,
            numbers(&format!("border {} {}", self.border, self.border_color))?,
        ])
    }

    /// The names of the same files. `{half}` is the upper or the lower half of the chest.
    fn file_names(self) -> [String; 6] {
        let (emblem, border) = (self.emblem, self.border);
        let parts = [
            format!("Background_{:02}", self.background_color),
            format!("Emblem_{emblem:02}_{:02}", self.emblem_color),
            format!("Border_{border:02}_{:02}", self.border_color),
        ];
        let name = |index: usize| {
            let half = ["TU", "TL"][index % 2];
            format!("Textures\\GuildEmblems\\{}_{half}_U", parts[index / 2])
        };
        std::array::from_fn(name)
    }

    fn logo(self) -> Option<GuildLogo> {
        let [_, [emblem_file_id, _], _] = self.files()?;
        let [_, _, emblem_filename, ..] = self.file_names();
        Some(GuildLogo {
            background: color("background", self.background_color)?,
            border: color("border", self.border_color)?,
            emblem: color("emblem", self.emblem_color)?,
            emblem_filename,
            tabard_metadata: Some(GuildTabardMetadata {
                emblem_file_id,
                emblem_style: self.emblem,
            }),
            design: Some(self),
        })
    }
}

fn numbers<const COUNT: usize>(key: &str) -> Option<[u32; COUNT]> {
    let mut rows = TABLE.lines().filter_map(|line| line.split_once('\t'));
    let (_, numbers) = rows.find(|row| row.0 == key)?;
    let numbers: Vec<u32> = numbers
        .split(' ')
        .filter_map(|number| number.parse().ok())
        .collect();
    numbers.try_into().ok()
}

fn color(part: &str, index: u32) -> Option<(f64, f64, f64)> {
    let parts: [u32; 3] = numbers(&format!("{part}-color {index}"))?;
    let [red, green, blue] = parts.map(|value| f64::from(value) / 255.0);
    Some((red, green, blue))
}

pub(crate) fn seed_shipped_design(sim: &mut SimState) {
    if let Some(logo) = SHIPPED.logo() {
        sim.world.guild_logo = logo;
    }
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if cfg!(feature = "client-wrath") {
        // Stock `Blizzard_GuildBankUI.lua:677` of 3.3.5.
        return LuaApiMut::register_function(lua, "GetGuildTabardFileNames", get_file_names);
    }
    LuaApiMut::register_function(lua, "GetGuildTabardFiles", get_files)
}

/// INFERRED: a guild without a design gives no value. The stock bank then shows its own background.
fn get_files(state: &mut LuaState) -> LuaResult<u32> {
    let Some(files) = current_design(state)?.and_then(TabardDesign::files) else {
        return Ok(0);
    };
    for file in files.into_iter().flatten() {
        state.push(Val::Num(f64::from(file)));
    }
    Ok(6)
}

fn get_file_names(state: &mut LuaState) -> LuaResult<u32> {
    let Some(design) = current_design(state)? else {
        return Ok(0);
    };
    for name in design.file_names() {
        let name = create_string(state, &name);
        state.push(name);
    }
    Ok(6)
}

fn current_design(state: &LuaState) -> LuaResult<Option<TabardDesign>> {
    Ok(borrow_state(state)?.world.guild_logo.design)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildTabardDesign", set_design)
}

/// `A_Admin.SetGuildTabardDesign(emblem, emblemColor, border, borderColor, backgroundColor)`.
fn set_design(state: &mut LuaState) -> LuaResult<u32> {
    let design = TabardDesign {
        emblem: u32::from_stack(state, 1)?,
        emblem_color: u32::from_stack(state, 2)?,
        border: u32::from_stack(state, 3)?,
        border_color: u32::from_stack(state, 4)?,
        background_color: u32::from_stack(state, 5)?,
    };
    let logo = design
        .logo()
        .ok_or_else(|| runtime_error("SetGuildTabardDesign: the client has no such tabard"))?;
    borrow_state_mut(state)?.world.guild_logo = logo;
    Ok(0)
}
