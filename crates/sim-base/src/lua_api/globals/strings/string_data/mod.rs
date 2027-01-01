pub mod game_enums;
pub mod game_errors;

/// Integer constant definition: (name, value)
pub type IntDef = (&'static str, i32);
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub use game_errors::*;
