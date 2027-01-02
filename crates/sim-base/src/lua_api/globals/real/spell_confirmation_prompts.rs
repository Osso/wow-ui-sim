use crate::lua_api::methods::table_get_static;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::table_security::check_table_access;
use rilua::vm::state::LuaState;

#[derive(Clone, Debug)]
pub struct SpellConfirmationPrompt {
    pub spell_id: f64,
    confirm_type: f64,
    pub text: String,
    duration: f64,
    currency_id: f64,
    currency_cost: f64,
    difficulty_id: f64,
    display_item_id: f64,
    item_context: f64,
    treasure_context_level: f64,
}

impl SpellConfirmationPrompt {
    pub fn parse(state: &mut LuaState) -> LuaResult<Self> {
        let record = stack_val(state, 1);
        let Val::Table(table) = record else {
            return Err(runtime_error(
                "QueueSpellConfirmationPrompt requires a record table",
            ));
        };
        check_table_access(
            state,
            table,
            None,
            rilua::table_security::TableAccess::Index,
        )?;
        Ok(Self {
            spell_id: read_number(state, record, "spellID")?,
            confirm_type: read_number(state, record, "confirmType")?,
            text: read_text(state, record)?,
            duration: read_number(state, record, "duration")?,
            currency_id: read_number(state, record, "currencyID")?,
            currency_cost: read_number(state, record, "currencyCost")?,
            difficulty_id: read_number(state, record, "difficultyID")?,
            display_item_id: read_number(state, record, "displayItemID")?,
            item_context: read_number(state, record, "itemContext")?,
            treasure_context_level: read_number(state, record, "treasureContextLevel")?,
        })
    }

    pub fn numeric_fields(&self) -> [(&'static str, f64); 9] {
        [
            ("spellID", self.spell_id),
            ("confirmType", self.confirm_type),
            ("duration", self.duration),
            ("currencyID", self.currency_id),
            ("currencyCost", self.currency_cost),
            ("difficultyID", self.difficulty_id),
            ("displayItemID", self.display_item_id),
            ("itemContext", self.item_context),
            ("treasureContextLevel", self.treasure_context_level),
        ]
    }

    pub fn event_args(&self, text: Val) -> [Val; 10] {
        // Cached effectValue is confirmType directly, without enum conversion.
        [
            Val::Num(self.spell_id),
            Val::Num(self.confirm_type),
            text,
            Val::Num(self.duration),
            Val::Num(self.currency_id),
            Val::Num(self.currency_cost),
            Val::Num(self.difficulty_id),
            Val::Num(self.display_item_id),
            Val::Num(self.item_context),
            Val::Num(self.treasure_context_level),
        ]
    }
}

fn read_number(state: &mut LuaState, record: Val, field: &'static str) -> LuaResult<f64> {
    require_number(table_get_static(state, record, field), field)
}

pub fn require_number(value: Val, field: &str) -> LuaResult<f64> {
    match value {
        Val::Num(number) if number.is_finite() => Ok(number),
        _ => Err(runtime_error(format!(
            "spell confirmation {field} requires a finite public number"
        ))),
    }
}

fn read_text(state: &mut LuaState, record: Val) -> LuaResult<String> {
    let Val::Str(reference) = table_get_static(state, record, "text") else {
        return Err(runtime_error(
            "spell confirmation text requires a public string",
        ));
    };
    let string = state
        .gc
        .string_arena
        .get(reference)
        .ok_or_else(|| runtime_error("spell confirmation text is unavailable"))?;
    String::from_utf8(string.data().to_vec())
        .map_err(|_| runtime_error("spell confirmation text requires UTF-8"))
}

/// The spells whose first prompt effect keeps the prompt on Escape: `tools/gen_prompts_kept_on_escape.py`.
#[cfg(feature = "client-ptr")]
const KEPT_ON_ESCAPE: &str =
    include_str!("../../../../../../data/blizzard/prompts_kept_on_escape.txt");

/// `C_Spell.GetConfirmationPromptHideOnEscape(spellID)`, VERIFIED (answer 646): it reads the spell effects,
/// not an open prompt, and a spell without a prompt effect gives true.
#[cfg(feature = "client-ptr")]
pub fn hides_on_escape(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = require_number(stack_val(state, 1), "spellID")?;
    let is_kept = KEPT_ON_ESCAPE
        .lines()
        .any(|line| line.parse() == Ok(spell_id));
    state.push(Val::Bool(!is_kept));
    Ok(1)
}
