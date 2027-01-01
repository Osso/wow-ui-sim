#[cfg(any(
    all(
        any(feature = "profile-retail", feature = "client-ptr"),
        feature = "retail-12-0-5"
    ),
    feature = "client-wowforever"
))]
pub(crate) use sim_combat::lua_api::globals::real::unit_spell_target_name::register_all;
