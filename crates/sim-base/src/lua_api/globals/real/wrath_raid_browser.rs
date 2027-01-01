use std::cmp::Ordering;

#[derive(Debug, Default)]
pub struct RaidBrowser {
    pub searched_raid: Option<i32>,
    pub listings: Vec<RaidListing>,
    /// The sorted column and whether its order is reversed.
    pub sort: Option<(SortColumn, bool)>,
}

/// A player or, with members, the leader of a raid.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RaidListing {
    /// The raids for which the player is listed (`GetLFRChoiceOrder`).
    pub raids: Vec<i32>,
    pub name: String,
    pub level: i32,
    pub area_name: String,
    pub class_name: String,
    /// A key of `RAID_CLASS_COLORS`.
    pub class: String,
    pub comment: String,
    pub tank: bool,
    pub healer: bool,
    pub damage: bool,
    pub members: Vec<RaidMember>,
    pub encounters: Vec<Encounter>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct RaidMember {
    pub name: String,
    pub level: i32,
    pub relationship: Option<Relationship>,
    pub class_name: String,
    pub area_name: String,
    pub comment: String,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Relationship {
    Friend,
    Ignored,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Encounter {
    pub name: String,
    pub texture: String,
    pub killed: bool,
}

/// The `sortType` of a column button (`LFRFrame.xml:708-802`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Name,
    Level,
    Class,
    Tank,
    Healer,
    Damage,
    Group,
}

impl SortColumn {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "name" => Self::Name,
            "level" => Self::Level,
            "class" => Self::Class,
            "tank" => Self::Tank,
            "healer" => Self::Healer,
            "damage" => Self::Damage,
            "group" => Self::Group,
            _ => return None,
        })
    }

    /// Names and classes from A, the highest level and the players with the role first.
    pub fn compare(self, left: &RaidListing, right: &RaidListing) -> Ordering {
        match self {
            Self::Name => left.name.cmp(&right.name),
            Self::Level => right.level.cmp(&left.level),
            Self::Class => left.class_name.cmp(&right.class_name),
            Self::Tank => right.tank.cmp(&left.tank),
            Self::Healer => right.healer.cmp(&left.healer),
            Self::Damage => right.damage.cmp(&left.damage),
            Self::Group => right.members.len().cmp(&left.members.len()),
        }
    }
}
