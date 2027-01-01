use super::spell::SpellTooltipSource;
use super::spell::tooltip_for_spell_source;
use crate::c_api::talent_spell::trait_spell_id;
use crate::spell_description_resolver::TalentRank;
use crate::traits::TraitDefInfo;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_items::lua_api::globals::missing_surface::tooltip_info::trait_entry::tooltip_without_spell;

pub(super) fn tooltip_for_trait(
    state: &mut LuaState,
    definition: &'static TraitDefInfo,
    rank: u32,
) -> Val {
    let own_text = definition.override_description;
    let Some(spell_id) = trait_spell_id(definition) else {
        return tooltip_without_spell(state, own_text);
    };
    // The spell itself, not its current override (VERIFIED on Retail, clean room answer 401, a).
    let source = SpellTooltipSource::Trait {
        replaced_spell: definition.overrides_spell_id,
        own_text,
        talent: TalentRank {
            definition: definition.id,
            rank,
        },
    };
    tooltip_for_spell_source(state, spell_id, source)
}
