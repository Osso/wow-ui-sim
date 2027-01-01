#[cfg(any(
    all(not(feature = "retail-12-1-5"), test),
    feature = "client-wowforever"
))]
pub(crate) use sim_base::lua_api::globals::spellbook_data::class_book::PROFESSION_LINES;
