//! Profile-specific `C_PlayerInfo.GUIDIsPlayer` behavior.

#[cfg(not(feature = "client-wrath"))]
pub mod player_location;
#[cfg(not(feature = "client-wrath"))]
pub mod supplemental;
