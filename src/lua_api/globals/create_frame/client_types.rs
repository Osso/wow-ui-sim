//! Frame types that depend on the client and the screen (clean room answer 273).

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::screen::ScreenKind;

/// VERIFIED: no examined client has `UiCamera` or `TaxiRouteFrame`, although `UI.xsd` has their
/// tags. `ModelFFX` and `MapScene` exist at the login and character screens only, and only Retail,
/// PTR and Forever have `MapScene`. INFERRED for Era; UNKNOWN for Anniversary and Wrath,
/// which are treated as Era.
///
/// INFERRED: Wrath has no `ModelScene`. The `UI.xsd` of 3.3.5a does not declare it and no Wrath UI
/// file names it.
pub(super) fn client_creates_type(name: &str, screen: ScreenKind) -> bool {
    match name.to_ascii_lowercase().as_str() {
        "uicamera" | "taxirouteframe" => false,
        "modelffx" => screen.is_glue(),
        "mapscene" => screen.is_glue() && ACTIVE.shares_retail_12_api(),
        "modelscene" => ACTIVE != ClientProfile::Wrath,
        _ => true,
    }
}

/// INFERRED: an XML element of a type that the client cannot create makes no frame, raises no Lua
/// error, and the client logs it. It is no `LUA_WARNING`: a client run in game with both tags had
/// only the warnings about other parts (`animation_group_looping_warning_tracks_mapscene_and_modelfx`).
pub(crate) fn log_uncreatable_xml_type(name: &str, screen: ScreenKind) -> bool {
    let uncreatable = !client_creates_type(name, screen);
    if uncreatable {
        eprintln!("Unable to create frame type: {name}");
    }
    uncreatable
}
