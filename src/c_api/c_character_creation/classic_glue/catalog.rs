//! Character-create rows of the Classic clients, generated from their DB2
//! exports by `tools/gen_classic_character_catalog.py`. Mists reads the Mists
//! rows; every other build reads the Era rows, which Anniversary shares.

pub(crate) struct RaceRow {
    pub(crate) id: u32,
    pub(crate) file: &'static str,
    pub(crate) name: &'static str,
    pub(crate) name_female: &'static str,
    /// `FactionTemplate.FactionGroup` of `ChrRaces.FactionID`: bit 1 Alliance, bit 2 Horde.
    pub(super) faction_mask: u32,
    pub(super) classes: &'static [u32],
    /// Customization options for male and female, in client button order.
    pub(super) options: [[OptionRow; 5]; 2],
    pub(super) random_names: [&'static [&'static str]; 2],
}

impl RaceRow {
    /// `None` for a neutral race.
    pub(super) fn faction(&self) -> Option<&'static str> {
        match self.faction_mask & 6 {
            2 => Some("Alliance"),
            4 => Some("Horde"),
            _ => None,
        }
    }
}

pub(super) struct OptionRow {
    pub(super) name: &'static str,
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

pub(crate) struct ClassRow {
    pub(crate) id: u32,
    pub(crate) file: &'static str,
    pub(crate) name: &'static str,
}

#[cfg(feature = "client-mists")]
include!(concat!(
    env!("WOW_UI_SIM_SOURCE_ROOT"),
    "/data/character-creation/mists-5.5.4.70268-classic.rs"
));
#[cfg(not(feature = "client-mists"))]
include!(concat!(
    env!("WOW_UI_SIM_SOURCE_ROOT"),
    "/data/character-creation/era-1.15.9.70003-classic.rs"
));

pub(crate) fn race(id: u32) -> Option<&'static RaceRow> {
    RACES.iter().find(|race| race.id == id)
}

/// Find a race by its display name or its client file name.
pub(crate) fn race_by_name(name: &str) -> Option<&'static RaceRow> {
    RACES
        .iter()
        .find(|race| race.name == name || race.file == name)
}

/// The race ID and its `FactionTemplate` flags.
#[cfg(classic_client_api)]
pub(crate) fn race_faction_flags(file_name: &str) -> Option<(i32, Option<u32>)> {
    race_by_name(file_name).map(|race| (race.id as i32, Some(race.faction_mask)))
}

pub(crate) fn class(id: u32) -> Option<&'static ClassRow> {
    CLASSES.iter().find(|class| class.id == id)
}
