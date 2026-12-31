// Written by tools/gen_shown_item_types.py from `ItemSubClass` of https://wago.tools/db2:
// retail 12.1.5.70575 sha256 05406731224b638b6a964d7e83c5cdbda18c3512f31404fe1e33e577d89f1fdc
// ptr 12.1.7.70493 sha256 05406731224b638b6a964d7e83c5cdbda18c3512f31404fe1e33e577d89f1fdc
// wowforever 1.60.1.70532 sha256 b780c3fd8b6ef227c31164f42db2ee8ba94454461fa858b8590c98a1929e6c6f
// mists 5.5.4.70268 sha256 ebf086d05ce37caf00100cb1f4c0b5d171b83c85a9234955d61767c652275169
// wrath 3.4.3.54261 sha256 fd7584db97f149e8582e05e46f3f286a59c99b173b935c4d4cdc301231f24738
// era 1.15.9.70003 sha256 dbea588f9f6b5e2a4b6e14c6b7c7af2fb8c7cf0f8f8ef56c49668b297a501014
use crate::client_profile::ClientProfile::{self, *};

/// The subclasses of an item class with a name in the slot row of a tooltip.
#[rustfmt::skip]
pub(crate) fn shown_subclasses(client: ClientProfile, class: u8) -> &'static [u8] {
    match (client, class) {
        (Retail | Ptr, 2) => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 13, 15, 16, 17, 18, 19, 20],
        (WowForever | Mists | Wrath | Era | Anniversary, 2) => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 13, 15, 16, 17, 18, 19, 20],
        (Retail | Ptr | Mists, 4) => &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11],
        (WowForever | Era | Anniversary, 4) => &[1, 2, 3, 4, 6, 7, 8, 9],
        (Wrath, 4) => &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        (Retail | Ptr | WowForever | Wrath | Era | Anniversary, 6) => &[1, 2, 3, 4],
        (Mists, 6) => &[2, 3],
        (Retail | Ptr, 15) => &[5, 6],
        (WowForever | Mists | Wrath, 15) => &[5],
        _ => &[],
    }
}
