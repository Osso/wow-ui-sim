//! The design of the guild tabard. Contract: `docs/specs/guild-tabard.md`.

use crate::c_api::c_guild_info::GuildTabardMetadata;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::character_world::GuildLogo;

const TABLE: &str = include_str!("../../../../../../data/blizzard/guild_tabard.tsv");

/// The choices of the tabard vendor: indices of the client tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabardDesign {
    pub emblem: u32,
    pub emblem_color: u32,
    pub border: u32,
    pub border_color: u32,
    pub background_color: u32,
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
    pub fn files(self) -> Option<[[u32; 2]; 3]> {
        Some([
            numbers(&format!("background {}", self.background_color))?,
            numbers(&format!("emblem {} {}", self.emblem, self.emblem_color))?,
            numbers(&format!("border {} {}", self.border, self.border_color))?,
        ])
    }

    /// The names of the same files. `{half}` is the upper or the lower half of the chest.
    pub fn file_names(self) -> [String; 6] {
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

    pub fn logo(self) -> Option<GuildLogo> {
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
