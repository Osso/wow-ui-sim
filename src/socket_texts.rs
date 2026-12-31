//! The enchantments of the gems and the socket bonuses of the items. See `docs/specs/tooltip-item-sockets.md`;
//! `tools/gen_socket_texts.py` writes the files and has their layout.

use crate::item_effect_texts::row;

macro_rules! tables {
    ($client:literal) => {
        const TEXTS: &str = include_str!(concat!("../data/socket_texts/", $client, "-texts.tsv"));
        const GEMS: &str = include_str!(concat!("../data/socket_texts/", $client, "-gems.tsv"));
        const BONUSES: &str =
            include_str!(concat!("../data/socket_texts/", $client, "-bonuses.tsv"));
    };
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
tables!("retail");
#[cfg(feature = "client-mists")]
tables!("mists");
#[cfg(feature = "client-wrath")]
tables!("wrath");
/// Era, Anniversary and Forever have no gem.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
use no_gems::{BONUSES, GEMS, TEXTS};

#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
mod no_gems {
    pub(super) const TEXTS: &str = "";
    pub(super) const GEMS: &str = "";
    pub(super) const BONUSES: &str = "";
}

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

/// None: the item is not a gem, or an amount of the text depends on the player.
pub(crate) fn gem_text(item_id: u32) -> Option<&'static str> {
    enchantment_text(gem(item_id)?.enchantment)
}

/// The text of the enchantment that the item gets when each socket has a matching gem.
pub(crate) fn bonus_text(item_id: u32) -> Option<&'static str> {
    enchantment_text(row(BONUSES, item_id)?.1.parse().ok()?)
}

fn enchantment_text(enchantment: u32) -> Option<&'static str> {
    row(TEXTS, enchantment).map(|(_, text)| text)
}
