#[cfg(test)]
use sim_base::spell_description_resolver::Reader;
pub use sim_base::spell_description_resolver::ShownAura;
pub use sim_base::spell_description_resolver::TalentRank;
pub use sim_combat::spell_description_resolver::SpellText;
pub use sim_combat::spell_description_resolver::resolve_aura_description;
pub use sim_combat::spell_description_resolver::resolve_complete_description;
pub(crate) use sim_combat::spell_description_resolver::resolve_enchantment_name;
pub use sim_combat::spell_description_resolver::resolve_item_spell_description;
pub use sim_combat::spell_description_resolver::resolve_spell_description;
#[cfg(test)]
use sim_combat::spell_description_resolver::resolve_text;
pub use sim_combat::spell_description_resolver::resolve_tooltip_description;
pub use sim_combat::spell_description_resolver::resolve_trait_description;
pub(crate) mod client_buffer;
mod unread_tokens;
