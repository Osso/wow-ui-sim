pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::slot_spell;
pub(crate) use sim_combat::lua_api::globals::real::pet_spell_book::is_passive_action;
#[cfg(any(
    all(
        any(feature = "client-era", feature = "client-anniversary"),
        classic_client_api
    ),
    feature = "client-mists"
))]
pub(crate) use sim_combat::lua_api::globals::real::pet_spell_book::is_pet_book;
pub(crate) use sim_combat::lua_api::globals::real::pet_spell_book::set_pet_spells;
