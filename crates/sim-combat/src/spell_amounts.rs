pub(crate) use sim_base::spell_amounts::AmountKey;
pub use sim_base::spell_amounts::ItemKind;
pub(crate) use sim_base::spell_amounts::bonus_coefficient;
#[cfg(feature = "client-mists")]
pub use sim_base::spell_amounts::cast_time_factor;
pub(crate) use sim_base::spell_amounts::count;
pub(crate) use sim_base::spell_amounts::duration;
pub(crate) use sim_base::spell_amounts::effect_field;
pub(crate) use sim_base::spell_amounts::enchant;
#[cfg(feature = "client-mists")]
pub use sim_base::spell_amounts::growing_cast_time_ms;
pub(crate) use sim_base::spell_amounts::is_missing_spell;
pub(crate) use sim_base::spell_amounts::mastery_factor;
pub(crate) use sim_base::spell_amounts::proc_cooldown;
pub(crate) use sim_base::spell_amounts::shown_limits;
// The table of Wrath, Era and Anniversary is tested by the texts, in `spell_description_resolver`.
#[cfg(all(
    test,
    not(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))
))]
mod tests;
