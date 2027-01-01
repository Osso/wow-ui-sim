//! The texts of the enchantments, the gems and the socket bonuses of the items. See `docs/specs/tooltip-item-sockets.md`;
//! `tools/gen_socket_texts.py` writes the files and has their layout.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_effect_texts::row;
use crate::lua_api::SimState;
use crate::spell_amounts::curve_value;
use crate::spell_description_resolver::resolve_enchantment_name;

macro_rules! tables {
    ($client:literal) => {
        const TEXTS: &str = include_str!(concat!("../data/socket_texts/", $client, "-texts.tsv"));
        const GEMS: &str = include_str!(concat!("../data/socket_texts/", $client, "-gems.tsv"));
        const BONUSES: &str =
            include_str!(concat!("../data/socket_texts/", $client, "-bonuses.tsv"));
        const CONDITIONS: &[(u32, &[Condition])] =
            include!(concat!("../data/socket_texts/", $client, "-conditions.rs"));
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

/// The text for the player. None: there is no text, or an amount of it is not known.
pub(crate) fn enchantment_text(sim: &SimState, enchantment: u32) -> Option<String> {
    let (scale, text) = row(TEXTS, enchantment)?;
    if scale.is_empty() {
        return resolve_enchantment_name(sim, text);
    }
    // INFERRED: answer 550 names only a level from the item context.
    let level = u32::try_from(sim.player.level).unwrap_or(1);
    let text = with_scaled_amounts(scale, text, level)?;
    resolve_enchantment_name(sim, &text)
}

fn with_scaled_amounts(scale: &str, text: &str, level: u32) -> Option<String> {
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
pub(crate) type Condition = (usize, Option<usize>, usize);

/// `worn`: the worn gems of each color.
pub(crate) fn is_met(&(color, other, count): &Condition, worn: &[usize; 4]) -> bool {
    worn[color] >= other.map_or(0, |other| worn[other]) + count
}

pub(crate) fn conditions(enchantment: u32) -> &'static [Condition] {
    CONDITIONS
        .binary_search_by_key(&enchantment, |(id, _)| *id)
        .map_or(&[], |place| CONDITIONS[place].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_stored_name_has_all_its_values() {
        let sim = SimState::default();
        let missing: Vec<&str> = TEXTS
            .lines()
            .filter_map(|line| line.split('\t').next())
            .filter(|id| {
                let id = id.parse();
                id.is_ok_and(|id| enchantment_text(&sim, id).is_none())
            })
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
}
