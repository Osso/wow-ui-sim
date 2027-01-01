#[cfg(any(
    all(
        any(feature = "profile-retail", feature = "client-ptr"),
        feature = "retail-12-0-5"
    ),
    any(feature = "retail-12-0-7", feature = "client-wowforever")
))]
pub(crate) use sim_base::lua_api::globals::unit_misc::existing_guid_for_unit;
#[cfg(unit_secrecy_api)]
#[cfg(all(
    any(feature = "profile-retail", feature = "client-ptr"),
    feature = "retail-12-0-5"
))]
pub(crate) use sim_base::lua_api::globals::unit_misc::unit_identity_is_secret_in_state;
#[cfg(not(unit_secrecy_api))]
#[cfg(all(
    any(feature = "profile-retail", feature = "client-ptr"),
    feature = "retail-12-0-5"
))]
pub(crate) use sim_base::lua_api::globals::unit_misc::unit_identity_is_secret_in_state;
