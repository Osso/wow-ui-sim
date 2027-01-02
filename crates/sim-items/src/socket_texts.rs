//! The texts of the enchantments, the gems and the socket bonuses of the items. See `docs/specs/tooltip-item-sockets.md`;
//! `tools/gen_socket_texts.py` writes the files and has their layout.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_effect_texts::row;
use crate::spell_amounts::curve_value;

macro_rules! tables {
    ($client:literal) => {
        pub const TEXTS: &str = include_str!(concat!(
            "../../../data/blizzard/socket_texts/",
            $client,
            "-texts.tsv"
        ));
        const GEMS: &str = include_str!(concat!(
            "../../../data/blizzard/socket_texts/",
            $client,
            "-gems.tsv"
        ));
        const BONUSES: &str = include_str!(concat!(
            "../../../data/blizzard/socket_texts/",
            $client,
            "-bonuses.tsv"
        ));
        const CONDITIONS: &[(u32, &[Condition])] = include!(concat!(
            "../../../data/blizzard/socket_texts/",
            $client,
            "-conditions.rs"
        ));
    };
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
tables!("retail");
#[cfg(feature = "client-mists")]
tables!("mists");
#[cfg(feature = "client-wrath")]
tables!("wrath");
// These clients have no gem.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
tables!("era");
#[cfg(feature = "client-wowforever")]
tables!("wowforever");

pub struct Gem {
    /// `GemProperties.Type`: a mask of socket colors.
    pub(crate) colors: u32,
    pub enchantment: u32,
}

pub fn gem(item_id: u32) -> Option<Gem> {
    let (colors, enchantment) = row(GEMS, item_id)?;
    Some(Gem {
        colors: colors.parse().ok()?,
        enchantment: enchantment.parse().ok()?,
    })
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const LEVELS: &str = include_str!("../../../data/blizzard/socket_texts/retail-levels.tsv");
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
const LEVELS: &str = "";

/// The lowest level of the item that takes a gem with the enchantment.
pub fn lowest_item_level(enchantment: u32) -> Option<u32> {
    row(LEVELS, enchantment)?.1.parse().ok()
}

/// The enchantment that the item gets when each socket has a matching gem.
pub fn bonus(item_id: u32) -> Option<u32> {
    row(BONUSES, item_id)?.1.parse().ok()
}

pub fn with_scaled_amounts(scale: &str, text: &str, level: u32) -> Option<String> {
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

/// A condition of a meta gem, `(color, other, count)`: at least `count` gems of the color, or `count` more than of
/// the other color. The colors are places in `META_GEM`, `RED_GEM`, `YELLOW_GEM` and `BLUE_GEM`.
pub type Condition = (usize, Option<usize>, usize);

/// `worn`: the worn gems of each color.
pub fn is_met(&(color, other, count): &Condition, worn: &[usize; 4]) -> bool {
    worn[color] >= other.map_or(0, |other| worn[other]) + count
}

pub fn conditions(enchantment: u32) -> &'static [Condition] {
    CONDITIONS
        .binary_search_by_key(&enchantment, |(id, _)| *id)
        .map_or(&[], |place| CONDITIONS[place].1)
}
