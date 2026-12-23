//! Enchant and gems of an item that moves between the equipment and a container.
//!
//! `EquippedItem` has fields for them; `BagItem` keeps them in its link.
//! See `docs/specs/item-attachments.md`.

use super::c_item::{DEFAULT_LINK_FIELDS, item_link_payload, item_link_with_fields};
use super::gem_link_field::{field_from_gem_item, gem_item_from_field};
use crate::c_api::item_descriptor::parse_bounded_item_link;
use crate::lua_api::state::{BagItem, EquippedItem};

/// Payload position of the first gem, after the item ID and the enchant.
#[cfg(feature = "client-wrath")]
const FIRST_GEM_FIELD: usize = 2;

/// Link of a worn item with an enchant or a gem; `None` leaves the catalog link.
pub(crate) fn attached_item_link(item: &EquippedItem) -> Option<String> {
    let [first, second, third] = item.gem_ids.map(field_from_gem_item);
    let attachments = [item.enchant_id, first, second, third];
    if attachments == [0; 4] {
        return None;
    }
    let mut fields = DEFAULT_LINK_FIELDS;
    for (field, id) in fields.iter_mut().zip(attachments) {
        *field = i64::from(id);
    }
    // An item without a catalog row has no name, but it keeps its attachments.
    item_link_with_fields(item.item_id, &fields).or_else(|| {
        let payload = item_link_payload(item.item_id, &fields);
        Some(format!("|Hitem:{payload}|h[]|h"))
    })
}

/// The container item as it is worn, with the enchant and gems of its link.
pub(crate) fn equipped_from_bag_item(item: &BagItem) -> EquippedItem {
    let link = item.hyperlink.as_deref().and_then(parse_bounded_item_link);
    let (enchant_id, gem_fields) =
        link.map_or((0, [0; 3]), |link| (link.enchant_id, link.socket_item_ids));
    EquippedItem {
        item_id: item.item_id,
        enchant_id,
        gem_ids: gem_fields.map(gem_item_from_field),
        applied_transmog: item.applied_transmog,
        owned_identity: item.owned_identity,
    }
}

/// Write a gem item into the link of a container item.
#[cfg(feature = "client-wrath")]
pub(crate) fn set_bag_item_gem(item: &mut BagItem, socket: usize, gem: u32) {
    let link = super::container_item_link(item);
    item.hyperlink = link.map(|link| link_with_gem(&link, socket, gem));
}

#[cfg(feature = "client-wrath")]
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
