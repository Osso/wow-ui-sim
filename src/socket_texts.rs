use crate::item_effect_texts::row;
use crate::lua_api::SimState;
use crate::spell_description_resolver::resolve_enchantment_name;
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
pub(crate) use sim_items::socket_texts::TEXTS;
#[cfg(feature = "client-mists")]
pub(crate) use sim_items::socket_texts::TEXTS;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_items::socket_texts::TEXTS;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_items::socket_texts::TEXTS;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_items::socket_texts::TEXTS;
pub(crate) use sim_items::socket_texts::bonus;
pub(crate) use sim_items::socket_texts::conditions;
pub(crate) use sim_items::socket_texts::gem;
pub(crate) use sim_items::socket_texts::is_met;
pub(crate) use sim_items::socket_texts::lowest_item_level;
use sim_items::socket_texts::with_scaled_amounts;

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
