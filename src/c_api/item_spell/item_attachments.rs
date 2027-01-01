//! Enchant and gems of an item. Worn and container items both keep them in the item link.
//! See `docs/specs/item-attachments.md`.

use super::c_item::{DEFAULT_LINK_FIELDS, item_link_payload};
use super::gem_link_field::{field_from_gem_item, gem_item_from_field};
use crate::c_api::item_descriptor::{ParsedItemLink, parse_bounded_item_link};
use crate::lua_api::state::{BagItem, EquippedItem};

/// Payload position of the first gem, after the item ID and the enchant.
const FIRST_GEM_FIELD: usize = 2;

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
    pub(crate) fn gem_ids(&self) -> [u32; 4] {
        let [first, second, third] = self.socket_item_ids;
        [first, second, third, self.fourth_gem_scalar].map(gem_item_from_field)
    }
}

/// The container item as it is worn.
pub(crate) fn equipped_from_bag_item(item: &BagItem) -> EquippedItem {
    EquippedItem {
        item_id: item.item_id,
        hyperlink: item.hyperlink.clone(),
        applied_transmog: item.applied_transmog,
        owned_identity: item.owned_identity,
    }
}

/// Write a gem item into the link of a worn or container item.
pub(crate) fn set_link_gem(
    item_id: u32,
    catalog_link: Option<String>,
    link: &mut Option<String>,
    socket: usize,
    gem: u32,
) {
    let own = link.take().or(catalog_link);
    // An item without a catalog row has no name, but it keeps its gems.
    let own = own.unwrap_or_else(|| {
        let payload = item_link_payload(item_id, &DEFAULT_LINK_FIELDS);
        format!("|Hitem:{payload}|h[]|h")
    });
    *link = Some(link_with_gem(&own, socket, gem));
}

fn link_with_gem(link: &str, socket: usize, gem: u32) -> String {
    let Some(start) = link.find("item:").map(|at| at + "item:".len()) else {
        return link.to_owned();
    };
    let end = link[start..].find('|').map_or(link.len(), |at| start + at);
    let mut fields: Vec<String> = link[start..end].split(':').map(str::to_owned).collect();
    let position = FIRST_GEM_FIELD + socket;
    if fields.len() <= position {
        fields.resize(position + 1, String::new());
    }
    fields[position] = field_from_gem_item(gem).to_string();
    format!("{}{}{}", &link[..start], fields.join(":"), &link[end..])
}
