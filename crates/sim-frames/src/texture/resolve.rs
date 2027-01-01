#[cfg(feature = "casc")]
use crate::asset_resolver_config::CascSource;
#[cfg(feature = "casc")]
use crate::asset_resolver_config::casc_source;

/// True when this process reads pictures and fonts from a game client. A test that needs
/// them returns when it is false; the printed line tells the runner that it proved nothing.
pub fn game_client_found() -> bool {
    #[cfg(feature = "casc")]
    let found = casc_source() == CascSource::Install;
    #[cfg(not(feature = "casc"))]
    let found = false;
    if !found {
        eprintln!("skipped, no game client");
    }
    found
}
