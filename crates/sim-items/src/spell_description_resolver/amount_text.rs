pub(crate) use sim_base::spell_description_resolver::amount_text::filled;
#[cfg(not(feature = "client-wrath"))]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) use sim_base::spell_description_resolver::amount_text::large_number_text;
pub(crate) use sim_base::spell_description_resolver::amount_text::plain_integer_text;
pub(crate) use sim_base::spell_description_resolver::amount_text::stat_amount_text;
