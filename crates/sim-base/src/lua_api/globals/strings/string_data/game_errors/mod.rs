//! `LE_GAME_ERR_*` names and numbers of the built client.
//! `tools/gen_game_error_constants.py` writes the table files. Wrath has no source.

#[cfg(not(feature = "client-wrath"))]
use super::IntDef;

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
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub use table::GAME_ERRORS;
