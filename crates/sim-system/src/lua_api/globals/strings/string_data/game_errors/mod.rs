#[cfg(not(feature = "client-wrath"))]
#[cfg_attr(feature = "client-ptr", path = "ptr.rs")]
#[cfg_attr(feature = "client-wowforever", path = "wowforever.rs")]
#[cfg_attr(feature = "client-mists", path = "mists.rs")]
#[cfg_attr(
    any(feature = "client-era", feature = "client-anniversary"),
    path = "era.rs"
)]
#[cfg_attr(
    not(any(
        feature = "client-ptr",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )),
    path = "retail.rs"
)]
pub mod table;

#[cfg(feature = "client-wrath")]
pub use super::game_enums::GAME_ERROR_STRINGS as GAME_ERRORS;
#[cfg(not(feature = "client-wrath"))]
pub use table::GAME_ERRORS;
