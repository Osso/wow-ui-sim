//! Forever 70707 SpellDocumentation.lua:694–707. INFERRED: use the Auto Repeat
//! bit in `SpellMisc.Attributes_2`, as named by TrinityCore's SpellAttr2 enum.
//! Only the committed exact-build starter spell records are modeled here.

use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::sync::OnceLock;

const SPELL_MISC: &str = include_str!(
    "../../../data/db2/wowforever-1.60.1.70707/SpellMisc-starter-spellbook-subset.csv"
);
const AUTO_REPEAT: i32 = 0x20;
const DIFFICULTY: usize = 18;
const ATTRIBUTES_2: usize = 3;
static AUTO_REPEAT_IDS: OnceLock<Vec<u32>> = OnceLock::new();

pub(super) fn is_auto_repeat_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = super::read_public_spell_identifier_at(state, 1, "C_Spell.IsAutoRepeatSpell")?;
    let ids = AUTO_REPEAT_IDS.get_or_init(|| {
        SPELL_MISC
            .lines()
            .skip(1)
            .filter_map(read_auto_repeat_spell)
            .collect()
    });
    state.push(Val::Bool(spell.is_some_and(|spell| ids.contains(&spell))));
    Ok(1)
}

fn read_auto_repeat_spell(row: &str) -> Option<u32> {
    let mut fields = row.split(',');
    let attrs = fields.nth(ATTRIBUTES_2)?.parse::<i32>().ok()?;
    let difficulty = fields.nth(DIFFICULTY - ATTRIBUTES_2 - 1)?;
    if difficulty != "0" || attrs & AUTO_REPEAT == 0 {
        return None;
    }
    fields.last()?.parse().ok()
}
