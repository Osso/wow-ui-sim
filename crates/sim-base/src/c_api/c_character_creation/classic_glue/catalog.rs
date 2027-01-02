//! Character-create rows of the Classic clients, generated from their DB2
//! exports by `tools/gen_classic_character_catalog.py`. Mists reads the Mists
//! rows; every other build reads the Era rows, which Anniversary shares.

pub struct RaceRow {
    pub id: u32,
    pub file: &'static str,
    pub name: &'static str,
    pub name_female: &'static str,
    /// `FactionTemplate.FactionGroup` of `ChrRaces.FactionID`: bit 1 Alliance, bit 2 Horde.
    pub faction_mask: u32,
    pub classes: &'static [u32],
    /// Customization options for male and female, in client button order.
    pub options: [[OptionRow; 5]; 2],
    pub(super) random_names: [&'static [&'static str]; 2],
}

impl RaceRow {
    /// `None` for a neutral race.
    pub fn faction(&self) -> Option<&'static str> {
        match self.faction_mask & 6 {
            2 => Some("Alliance"),
            4 => Some("Horde"),
            _ => None,
        }
    }
}

pub struct OptionRow {
    pub name: &'static str,
    /// `(class mask, choice count)`; mask -1 applies to every class.
    choices: &'static [(i32, u32)],
}

impl OptionRow {
    pub(super) fn count(&self, class: u32) -> u32 {
        let bit = 1i32 << (class - 1);
        self.choices
            .iter()
            .filter(|(mask, _)| *mask == -1 || mask & bit != 0)
            .map(|(_, count)| count)
            .sum()
    }
}

pub struct ClassRow {
    pub id: u32,
    pub file: &'static str,
    pub name: &'static str,
}

#[cfg(feature = "client-mists")]
include!("../../../../../../data/blizzard/character-creation/mists-5.5.4.70268-classic.rs");

#[cfg(not(feature = "client-mists"))]
include!("../../../../../../data/blizzard/character-creation/era-1.15.9.70003-classic.rs");

pub fn race(id: u32) -> Option<&'static RaceRow> {
    RACES.iter().find(|race| race.id == id)
}

/// Find a race by its display name or its client file name.
pub fn race_by_name(name: &str) -> Option<&'static RaceRow> {
    RACES
        .iter()
        .find(|race| race.name == name || race.file == name)
}

pub fn class(id: u32) -> Option<&'static ClassRow> {
    CLASSES.iter().find(|class| class.id == id)
}
