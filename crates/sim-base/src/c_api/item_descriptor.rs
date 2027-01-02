//! WM97: selected descriptors are distinct from parsed link/request fields.
//! Native evidence: 70688; catalog and bonus records: pinned 70391.

pub mod bonus;
mod detailed;
pub mod link;
mod plain;
pub mod scaling;
pub mod tables;
mod tooltip_traits;
pub mod trees;

pub use detailed::detailed_level;
pub use link::ParsedItemLink;
pub(crate) use link::{LinkCharacter, parse_bounded_item_link};
pub(crate) use plain::plain_level;
pub use tooltip_traits::{TooltipTraits, tooltip_traits};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemDescriptor {
    pub item_id: u32,
    pub bonus_context: Option<ItemBonusContext>,
    /// Stored order and duplicate keys are significant. This is not a map.
    pub modifiers: Vec<ItemModifier>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemBonusContext {
    pub creation_context: u8,
    pub bonus_list_ids: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemModifier {
    pub key: u8,
    pub value: u32,
}

impl ItemDescriptor {
    pub fn catalog(item_id: u32) -> Self {
        Self {
            item_id,
            ..Self::default()
        }
    }

    pub fn modifier(&self, key: u8) -> u32 {
        self.modifiers
            .iter()
            .find(|entry| entry.key == key)
            .map_or(0, |entry| entry.value)
    }

    /// The item as its source gives it, with the lists of its bonus trees.
    pub fn of_source(item_id: u32, creation_context: u8) -> Self {
        let bonus_context = ItemBonusContext {
            creation_context,
            bonus_list_ids: vec![trees::TREE_MARKER],
        };
        Self {
            bonus_context: Some(bonus_context),
            ..Self::catalog(item_id)
        }
    }

    fn has_bonus_lists(&self) -> bool {
        let context = self.bonus_context.as_ref();
        context.is_some_and(|context| !context.bonus_list_ids.is_empty())
    }

    /// Resolve into a copy, never mutate the catalog or the selected descriptor.
    /// `player_level` is the inferred local-player context of WM97b step 3.
    ///
    /// The pinned bonus, scaling and era records are Retail 70391, so only Retail
    /// and PTR apply descriptor content. Other profiles publish the same getters
    /// but resolve the catalog item; their own record sets are not modelled.
    pub fn resolve(
        &self,
        sim: &crate::lua_api::SimState,
        player_level: i32,
    ) -> Result<Option<crate::items::ItemInfo>, String> {
        let Some(base) = sim.item_info(self.item_id) else {
            return Ok(None);
        };
        let mut item = base.clone();
        if crate::client_profile::ACTIVE.uses_retail_model() {
            // A row of the host has its final level.
            let host_row = sim.item_overrides.get(self.item_id).is_some();
            if host_row && !self.has_bonus_lists() {
                return Ok(Some(item));
            }
            if !host_row && let Some(level) = crate::items::row_level(self.item_id) {
                item.item_level = level;
            }
            let key_level = sim.encounter_journal.preview_key_level;
            bonus::apply(self, &mut item, player_level, key_level)?;
        }
        Ok(Some(item))
    }
}

/// UNKNOWN: unsupported native resolution is explicit, never a bare-item fallback.
/// The value of a game curve, `None` for a curve that the tables do not have.
#[cfg(modern_retail_api)]
pub fn game_curve_value(curve_id: u32, input: f32) -> Option<f32> {
    let curve = tables::curve(curve_id).ok()?;
    tables::curve_value(curve, input).ok()
}

fn unknown(detail: impl std::fmt::Display) -> String {
    format!("item-descriptor UNKNOWN: {detail}")
}
