//! The order in which a client walks the stat types (clean room answer 661, 11).

use crate::client_profile::{ACTIVE, ClientProfile};

type Walk = &'static [(u8, u8)];

/// VERIFIED on Retail, INFERRED on PTR. First the white lines, then the others.
#[rustfmt::skip]
const RETAIL: Walk = &[
    (4, 4), (3, 3), (5, 5), (71, 74), (7, 7), (1, 1), (0, 0), (8, 8), (9, 9), (2, 2), (10, 10),
    (12, 21), (26, 40), (42, 42), (41, 41), (43, 49), (24, 25), (51, 64), (50, 50), (65, 70), (22, 23), (6, 6),
    (75, 141),
];
/// VERIFIED.
#[rustfmt::skip]
const FOREVER: Walk = &[
    (4, 4), (3, 3), (7, 7), (5, 5), (71, 74), (6, 6), (1, 1), (0, 0), (8, 8), (9, 9), (2, 2), (10, 10),
    (50, 50), (124, 124), (12, 12), (51, 56), (13, 21), (26, 40), (42, 42), (41, 41), (43, 49), (24, 25), (57, 70),
    (22, 23), (75, 123), (125, 141),
];

/// The place of a stat type in the walk of the client. `None` on the older clients, whose walk is UNKNOWN.
pub(super) fn walk_place(kind: u8) -> Option<u16> {
    let walk = match ACTIVE {
        ClientProfile::WowForever => FOREVER,
        _ if ACTIVE.uses_retail_model() => RETAIL,
        _ => return None,
    };
    let range = walk
        .iter()
        .position(|&(first, last)| (first..=last).contains(&kind))
        .unwrap_or(walk.len());
    Some(range as u16 * 256 + u16::from(kind))
}
