pub const MAX_PROFILES: usize = 5;

#[derive(Clone, Copy, PartialEq)]
pub enum OptionValue {
    Flag(bool),
    Size(f64),
    /// One of the listed words.
    Choice(&'static str, &'static [&'static str]),
}

use OptionValue::{Choice, Flag, Size};

const SORT_MODES: &[&str] = &["role", "group", "alphabetical"];
const HEALTH_TEXTS: &[&str] = &["none", "health", "losthealth", "perc"];

pub const OPTIONS: [(&str, OptionValue); 25] = [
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

pub type OptionValues = [OptionValue; OPTIONS.len()];

#[derive(Clone)]
pub struct SavedPosition {
    pub dynamic: bool,
    /// The top, bottom and left points with their distances.
    pub points: [(String, u16); 3],
}

#[derive(Clone)]
pub struct RaidProfile {
    pub name: String,
    pub options: OptionValues,
    pub position: SavedPosition,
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
pub struct RaidProfiles {
    pub profiles: Vec<RaidProfile>,
    /// The profile name and options of `SaveRaidProfileCopy`.
    pub saved_copy: Option<(String, OptionValues)>,
}

impl RaidProfiles {
    pub fn find(&self, name: &str) -> Option<&RaidProfile> {
        self.profiles.iter().find(|profile| profile.name == name)
    }

    pub fn find_mut(&mut self, name: &str) -> Option<&mut RaidProfile> {
        self.profiles
            .iter_mut()
            .find(|profile| profile.name == name)
    }

    pub fn create(&mut self, name: String, base: Option<&str>) -> Result<(), &'static str> {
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

    pub fn has_unsaved_changes(&self) -> bool {
        self.saved_copy.as_ref().is_some_and(|(name, options)| {
            self.find(name)
                .is_some_and(|profile| profile.options != *options)
        })
    }
}
