//! The enchantments of the gems and the socket bonuses of the items. See `docs/specs/tooltip-item-sockets.md`;
//! `tools/gen_socket_texts.py` writes the files and has their layout.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_effect_texts::row;
use crate::spell_amounts::curve_value;

macro_rules! tables {
    ($client:literal) => {
        const TEXTS: &str = include_str!(concat!("../data/socket_texts/", $client, "-texts.tsv"));
        const GEMS: &str = include_str!(concat!("../data/socket_texts/", $client, "-gems.tsv"));
        const BONUSES: &str =
            include_str!(concat!("../data/socket_texts/", $client, "-bonuses.tsv"));
        const CONDITIONS: &str =
            include_str!(concat!("../data/socket_texts/", $client, "-conditions.tsv"));
    };
    () => {
        const TEXTS: &str = "";
        const GEMS: &str = "";
        const BONUSES: &str = "";
        const CONDITIONS: &str = "";
    };
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
tables!("retail");
#[cfg(feature = "client-mists")]
tables!("mists");
#[cfg(feature = "client-wrath")]
tables!("wrath");
// Era, Anniversary and Forever have no gem.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
tables!();

pub(crate) struct Gem {
    /// `GemProperties.Type`: a mask of socket colors.
    pub(crate) colors: u32,
    pub(crate) enchantment: u32,
}

pub(crate) fn gem(item_id: u32) -> Option<Gem> {
    let (colors, enchantment) = row(GEMS, item_id)?;
    Some(Gem {
        colors: colors.parse().ok()?,
        enchantment: enchantment.parse().ok()?,
    })
}

/// The enchantment that the item gets when each socket has a matching gem.
pub(crate) fn bonus(item_id: u32) -> Option<u32> {
    row(BONUSES, item_id)?.1.parse().ok()
}

/// The text for a player of `level`. None: an amount depends on the spells of the player, or there is no text.
pub(crate) fn enchantment_text(enchantment: u32, level: u32) -> Option<String> {
    let (scale, text) = row(TEXTS, enchantment)?;
    if scale.is_empty() {
        return Some(text.to_string());
    }
    let mut columns = scale.split(' ');
    let curve = columns.next()?;
    let lowest: u32 = columns.next()?.parse().ok()?;
    let highest = columns.next()?.parse().ok()?;
    let level = if level < lowest {
        lowest
    } else {
        level.min(highest)
    };
    let scale = curve_value(curve, level)?;
    let mut shown = text.to_string();
    for (place, factor) in columns.enumerate() {
        let amount = whole_amount(factor.parse::<f32>().ok()? * scale);
        shown = shown.replace(&format!("{{{}}}", place + 1), &amount.to_string());
    }
    Some(shown)
}

/// VERIFIED (clean room answer 550, 4): at least 1. INFERRED: Mists rounds a half to the even number.
fn whole_amount(amount: f32) -> i32 {
    let rounded = if ACTIVE == ClientProfile::Mists {
        amount.round_ties_even()
    } else {
        amount.round()
    };
    (rounded as i32).max(1)
}

/// A condition of a meta gem. The colors are places in `META_GEM`, `RED_GEM`, `YELLOW_GEM` and `BLUE_GEM`.
pub(crate) enum Condition {
    AtLeast { color: usize, count: usize },
    MoreThan { color: usize, other: usize },
}

impl Condition {
    /// `worn`: the worn gems of each color.
    pub(crate) fn is_met(&self, worn: &[usize; 4]) -> bool {
        match *self {
            Self::AtLeast { color, count } => worn[color] >= count,
            Self::MoreThan { color, other } => worn[color] > worn[other],
        }
    }

    fn read(clause: &str) -> Option<Self> {
        let mut words = clause.split(' ');
        let color = words.next()?.parse::<usize>().ok()? - 1;
        let kind = words.next()?;
        let number = words.next()?.parse::<usize>().ok()?;
        Some(match kind {
            "least" => Self::AtLeast {
                color,
                count: number,
            },
            _ => Self::MoreThan {
                color,
                other: number - 1,
            },
        })
    }
}

pub(crate) fn conditions(enchantment: u32) -> Vec<Condition> {
    let clauses = row(CONDITIONS, enchantment).map_or("", |(_, clauses)| clauses);
    clauses.split(';').filter_map(Condition::read).collect()
}
