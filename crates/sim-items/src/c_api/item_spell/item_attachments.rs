//! Enchant and gems of an item. Worn and container items both keep them in the item link.
//! See `docs/specs/item-attachments.md`.

use super::c_item::{item_link_for_id, item_link_payload, new_link_fields};
use super::gem_link_field::field_from_gem_item;
use crate::lua_api::SimState;
pub(crate) use sim_base::c_api::item_spell::item_attachments::equipped_from_bag_item;

/// Payload position of the first gem, after the item ID and the enchant.
const FIRST_GEM_FIELD: usize = 2;

/// The link of an item that has none yet. An item without a catalog row has no name, but it keeps
/// its gems.
pub(crate) fn new_link(sim: &SimState, item_id: u32) -> String {
    item_link_for_id(sim, item_id).unwrap_or_else(|| {
        let payload = item_link_payload(item_id, &new_link_fields(sim));
        format!("|Hitem:{payload}|h[]|h")
    })
}

/// Write a gem item into the link of a worn or container item.
pub(crate) fn set_link_gem(new_link: String, link: &mut Option<String>, socket: usize, gem: u32) {
    let own = link.take().unwrap_or(new_link);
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
