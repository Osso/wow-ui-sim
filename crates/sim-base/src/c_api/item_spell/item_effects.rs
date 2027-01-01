//! Item-effect catalog selection for item spell queries.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::spell_lookup::get_spell_name;
use sim_data_profile::item_effects::ITEM_EFFECTS;

/// (item, effect ID, spell, trigger type, slot).
pub type ItemEffect = (u32, u32, i32, i32, i32);

/// The trigger type of an effect that teaches its spell.
pub const LEARN_TRIGGER: i32 = 6;

/// All effects of the item.
pub fn effects_of(item: u32) -> &'static [ItemEffect] {
    rows_of(item, ITEM_EFFECTS)
}

fn rows_of(item: u32, effects: &[ItemEffect]) -> &[ItemEffect] {
    let start = effects.partition_point(|row| row.0 < item);
    let end = effects.partition_point(|row| row.0 <= item);
    &effects[start..end]
}

fn use_effect_for_item(
    item: u32,
    effects: &[ItemEffect],
    profile: ClientProfile,
) -> Option<&ItemEffect> {
    let effects = rows_of(item, effects);
    if !profile.uses_retail_model() {
        // Preserve the profile catalogs' selection order. Only Retail has
        // evidence for rejecting slots occupied by non-use effects.
        return effects
            .iter()
            .filter(|row| row.3 == 0 && row.2 > 0)
            .min_by_key(|row| (row.4, row.1));
    }
    let mut slots = [None; 5];
    for effect in effects {
        let slot = usize::try_from(effect.4)
            .ok()
            .filter(|slot| *slot < slots.len())?;
        if slots[slot].is_some() {
            return None;
        }
        slots[slot] = Some(effect);
    }
    slots
        .into_iter()
        .flatten()
        .find(|effect| effect.3 == 0 && effect.2 > 0)
}

/// The effect whose spell a use of the item casts.
pub fn selected_use_effect(item: u32) -> Option<&'static ItemEffect> {
    use_effect_for_item(item, ITEM_EFFECTS, ACTIVE)
}

pub fn selected_use_spell(item: u32) -> Option<(u32, Option<&'static str>)> {
    selected_use_effect(item).map(|effect| with_spell_name(effect.2 as u32))
}

/// The spell that the item teaches (`ItemEffect.TriggerType` 6).
pub(crate) fn taught_spell(item: u32) -> Option<u32> {
    let mut effects = effects_of(item).iter();
    let taught = effects.find(|row| row.3 == LEARN_TRIGGER && row.2 > 0)?;
    u32::try_from(taught.2).ok()
}

fn with_spell_name(spell: u32) -> (u32, Option<&'static str>) {
    (spell, get_spell_name(spell))
}

#[cfg(test)]
mod tests {
    use super::{ItemEffect, selected_use_spell, use_effect_for_item, with_spell_name};
    use crate::client_profile::ClientProfile;

    fn use_spell_for_item(
        item: u32,
        effects: &[ItemEffect],
        profile: ClientProfile,
    ) -> Option<u32> {
        use_effect_for_item(item, effects, profile).map(|effect| effect.2 as u32)
    }

    #[test]
    fn use_selection_keeps_passive_rows_and_follows_legacy_slot_order() {
        let effects = [
            (10, 1, 100, 1, 0),
            (10, 2, 200, 0, 3),
            (10, 3, 300, 0, 1),
            (20, 4, 400, 0, 0),
        ];
        assert_eq!(
            use_spell_for_item(10, &effects, ClientProfile::Retail),
            Some(300)
        );
        assert_eq!(
            use_spell_for_item(20, &effects, ClientProfile::Retail),
            Some(400)
        );
        assert_eq!(
            use_spell_for_item(30, &effects, ClientProfile::Retail),
            None
        );
    }

    #[test]
    fn invalid_or_duplicate_slots_reject_the_whole_association_set() {
        assert_eq!(
            use_spell_for_item(
                10,
                &[(10, 1, 100, 0, 0), (10, 2, 200, 1, 0)],
                ClientProfile::Retail
            ),
            None
        );
        for invalid_slot in [-1, 5] {
            assert_eq!(
                use_spell_for_item(
                    10,
                    &[(10, 1, 100, 0, 0), (10, 2, 200, 1, invalid_slot)],
                    ClientProfile::Retail
                ),
                None
            );
        }
    }

    #[test]
    fn nonpositive_spell_ids_remain_data_but_cannot_be_selected() {
        let effects = [(10, 1, -100, 0, 0), (10, 2, 0, 0, 1), (10, 3, 300, 0, 2)];
        assert_eq!(
            use_spell_for_item(10, &effects, ClientProfile::Retail),
            Some(300)
        );
        assert_eq!(
            use_spell_for_item(10, &effects[..2], ClientProfile::Retail),
            None
        );
    }

    /// The item effects and the spell names can come from different builds.
    #[test]
    fn a_missing_name_keeps_the_selected_spell() {
        assert_eq!(with_spell_name(u32::MAX), (u32::MAX, None));
        assert_eq!(selected_use_spell(6948), Some((8690, Some("Hearthstone"))));
    }

    #[test]
    fn non_retail_use_selection_ignores_shared_non_use_slots() {
        let effects = [
            (239695, 208251, 55884, 0, 1),
            (239695, 227869, 1229308, 6, 1),
        ];
        for profile in [
            ClientProfile::Wrath,
            ClientProfile::Mists,
            ClientProfile::Era,
            ClientProfile::Anniversary,
            ClientProfile::WowForever,
        ] {
            assert_eq!(
                use_spell_for_item(239695, &effects, profile),
                Some(55884),
                "{profile:?}"
            );
        }
        for profile in [ClientProfile::Retail, ClientProfile::Ptr] {
            assert_eq!(
                use_spell_for_item(239695, &effects, profile),
                None,
                "{profile:?}"
            );
        }
    }

    #[test]
    fn non_retail_use_selection_orders_by_slot_then_effect_id() {
        let effects = [
            (10, 1, 100, 0, 3),
            (10, 2, 200, 6, 0),
            (10, 3, 300, 0, 1),
            (10, 4, 400, 0, 1),
            (10, 5, -1, 0, 0),
            (10, 6, 0, 0, 0),
        ];
        assert_eq!(
            use_spell_for_item(10, &effects, ClientProfile::WowForever),
            Some(300)
        );
        assert_eq!(
            use_spell_for_item(10, &effects, ClientProfile::Retail),
            None
        );
    }
}
