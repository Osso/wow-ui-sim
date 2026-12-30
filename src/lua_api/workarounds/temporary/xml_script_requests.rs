//! Requests to the server that stock XML names in `function="..."`. The simulator has no answer to
//! them, so they do nothing. Without them the XML loader warns about an unknown function, which the
//! client does not do. Remove a row when its system is modeled.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

/// The function and the system that is missing.
const REQUESTS: &[(&str, &str)] = &[
    ("OfferPetition", "a petition shown to another player"),
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    ("RequestBattlefieldScoreData", "the battlefield score table"),
    #[cfg(not(feature = "vehicle-seats"))]
    ("VehicleAimUpStart", "vehicle pitch"),
    #[cfg(not(feature = "vehicle-seats"))]
    ("VehicleAimUpStop", "vehicle pitch"),
    #[cfg(not(feature = "vehicle-seats"))]
    ("VehicleAimDownStart", "vehicle pitch"),
    #[cfg(not(feature = "vehicle-seats"))]
    ("VehicleAimDownStop", "vehicle pitch"),
    #[cfg(feature = "client-wrath")]
    ("CancelSkillUps", "the purchase of skill ranks"),
];

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    for (name, _missing_system) in REQUESTS {
        LuaApiMut::register_function(lua, name, request_nothing)?;
    }
    Ok(())
}

fn request_nothing(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
