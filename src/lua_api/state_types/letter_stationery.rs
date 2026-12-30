//! The stationery of a received letter: its icon and its background.

use sim_data_profile::stationery::STATIONERY;

/// The normal letter. The numbers are those of AzerothCore's `MailStationery`.
pub const DEFAULT_STATIONERY: u32 = 41;
/// Mail of the auction house.
pub const AUCTION_STATIONERY: u32 = 62;

/// A letter of a game master. The client compares the number and reads no flag of the
/// row (VERIFIED answer 447; ASSUMPTION for Wrath, Era and Anniversary).
pub const GM_STATIONERY: u32 = 61;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LetterStationery {
    /// The item whose icon the letter shows.
    pub item_id: u32,
    /// File IDs of the left and the right background image.
    pub images: [u32; 2],
}

/// The row of a stationery number; `None` when this client has no such row.
pub fn letter_stationery(number: u32) -> Option<LetterStationery> {
    let &(_, item_id, images) = STATIONERY.iter().find(|row| row.0 == number)?;
    Some(LetterStationery { item_id, images })
}
