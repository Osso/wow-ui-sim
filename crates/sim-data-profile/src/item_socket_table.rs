//! The items with sockets of the active client, written by `tools/gen_item_sockets.py`. That file has the layout. Era,
//! Anniversary and Forever have no item with a socket, so they do not have this module.

use crate::sorted_entries::Entries;

#[cfg(any(feature = "profile-retail", feature = "client-ptr"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sockets_retail.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sockets_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/item_sockets_wrath.bin");

const ENTRY_BYTES: usize = 7;

/// The `Enum.ItemGemColor` types of the three sockets of the item row, 0 without a socket.
pub fn socket_types(item_id: u32) -> [u8; 3] {
    let entries = Entries {
        bytes: CLIENT_BYTES,
        start: 0,
        stride: ENTRY_BYTES,
        count: CLIENT_BYTES.len() / ENTRY_BYTES,
    };
    entries
        .first(item_id)
        .map_or([0; 3], |entry| [entry[4], entry[5], entry[6]])
}
