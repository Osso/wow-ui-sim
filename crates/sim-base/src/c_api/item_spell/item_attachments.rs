use super::gem_link_field::gem_item_from_field;
use crate::c_api::item_descriptor::{ParsedItemLink, parse_bounded_item_link};
use crate::lua_api::state::{BagItem, EquippedItem};

impl EquippedItem {
    fn parsed_link(&self) -> Option<ParsedItemLink> {
        parse_bounded_item_link(self.hyperlink.as_deref()?)
    }

    /// Enchantment ID in the link, 0 without one.
    pub fn enchant_id(&self) -> u32 {
        self.parsed_link().map_or(0, |link| link.enchant_id)
    }

    /// Gem item IDs of the four sockets in the link, 0 for an empty socket.
    pub fn gem_ids(&self) -> [u32; 4] {
        self.parsed_link().map_or([0; 4], |link| link.gem_ids())
    }
}

impl ParsedItemLink {
    /// Gem item IDs of the four sockets, 0 for an empty socket.
    pub fn gem_ids(&self) -> [u32; 4] {
        let [first, second, third] = self.socket_item_ids;
        [first, second, third, self.fourth_gem_scalar].map(gem_item_from_field)
    }
}

/// The container item as it is worn.
pub fn equipped_from_bag_item(item: &BagItem) -> EquippedItem {
    EquippedItem {
        item_id: item.item_id,
        hyperlink: item.hyperlink.clone(),
        applied_transmog: item.applied_transmog,
        owned_identity: item.owned_identity,
    }
}
