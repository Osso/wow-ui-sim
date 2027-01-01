//! Resolve Blizzard spell-description tokens into simulator tooltip text.

use std::cell::RefCell;
use std::ops::Deref;

use crate::client_profile::ACTIVE;
use crate::lua_api::globals::missing_surface::traits::learned_talent;
use crate::lua_api::state::{PlayerState, SimState};
use crate::player_power::{
    Hand, MELEE, RANGED, base_attack_power, best_spell_power, effective_attack_power,
    pet_spell_power,
};
use crate::spell_amounts::talent_points::{Change, change};
use crate::spell_amounts::{AmountKey, ItemKind, Levels, Power, amount};
pub(crate) use text_values::primary_stat;
use unread_tokens::Failures;

pub(crate) mod amount_text;
pub(crate) mod client_buffer;
mod conditions;
pub(crate) use conditions::has_aura;
mod duration_text;
mod level_amounts;
#[cfg(test)]
mod player_value_tests;
mod references;
#[cfg(feature = "retail-12-1-5")]
mod retail_effects;
#[cfg(test)]
mod talent_tests;
mod text_values;
mod unread_tokens;
mod weapon_values;

/// The state that a text is read for.
#[derive(Clone, Copy)]
struct Reader<'a> {
    sim: &'a SimState,
    /// The item that shows the text.
    item: Option<(u32, ItemKind)>,
    /// Whether the spell power and the attack power of the player are in the amounts.
    has_modifiers: bool,
    /// The spell power of the pet, for the text of a spell of the pet.
    pet_power: Option<f64>,
    /// The aura whose text is read.
    aura: Option<ShownAura<'a>>,
    /// The amount of effect 1 of the buff that is shown: the capability of a mount. INFERRED: a text of
    /// `$@spellaura` has it too, because the flying mounts of Retail take their text from a spell without an aura.
    mount_capability: Option<f64>,
    /// The spell of the text.
    text_spell: u32,
    talents: Talents,
    /// The number of texts around this one, and the rank that the last of them gives.
    depth: u32,
    rank: u32,
    /// Where a tooltip collects the spells of `$@spelltooltip`.
    added_tooltips: Option<&'a RefCell<Vec<u32>>>,
    /// Where a text reports its tokens without a value.
    failures: Option<&'a Failures>,
}

/// A rank of the definition of a talent.
#[derive(Clone, Copy, PartialEq)]
pub struct TalentRank {
    pub definition: u32,
    pub rank: u32,
}

/// The talents that change the amounts of a text.
#[derive(Clone, Copy)]
enum Talents {
    None,
    /// The talent whose text is read. It stays in the texts that its text contains.
    Shown(TalentRank),
    /// Those that the player has learned.
    Learned,
}

/// An aura on a unit.
#[derive(Clone, Copy)]
pub struct ShownAura<'a> {
    pub spell_id: u32,
    /// The unit token of the caster and its name.
    pub caster: &'a str,
    pub caster_name: &'a str,
    /// The amounts of the server for `$w`.
    pub points: Option<&'a [f64]>,
}

impl Deref for Reader<'_> {
    type Target = SimState;

    fn deref(&self) -> &SimState {
        self.sim
    }
}

impl<'a> Reader<'a> {
    fn new(sim: &'a SimState) -> Self {
        Self {
            sim,
            item: None,
            has_modifiers: true,
            pet_power: None,
            aura: None,
            mount_capability: None,
            text_spell: 0,
            talents: Talents::None,
            depth: 0,
            rank: 1,
            added_tooltips: None,
            failures: None,
        }
    }

    /// The speed behind `$j1g`, `$j1f` or `$j1s`. VERIFIED (answer 498): a text without a live buff has none.
    fn mount_speed(&self, letter: char) -> i32 {
        let capability = self.mount_capability.unwrap_or_default();
        crate::mount_capabilities::speed(capability as u32, letter)
    }

    fn amount(&self, key: AmountKey, letter: char) -> Option<(f32, f32)> {
        let levels = Levels {
            player: self.player.level as u32,
            item: self.item,
        };
        let power = Power {
            player: &self.sim.player,
            has_modifiers: self.has_modifiers,
            pet: self.pet_power,
        };
        amount(key, letter, levels, power, self.talent_change(key))
    }

    /// VERIFIED (answer 440, c and d): a shown talent changes only the effects of the spell of the text. For a text that
    /// this one contains, that is the other spell, with the same definition. A learned talent changes the effects of its
    /// own spell in each text.
    fn talent_change(&self, key: AmountKey) -> Option<Change> {
        let AmountKey::Effect(spell, effect) = key else {
            return None;
        };
        let talent = match self.talents {
            Talents::None => None,
            Talents::Shown(talent) => (spell == self.text_spell).then_some(talent),
            Talents::Learned => learned_talent(self.sim, spell),
        }?;
        change(talent.definition, effect, talent.rank)
    }
}

/// The text of the spell; empty if it has none.
pub fn resolve_spell_description(sim: &SimState, spell_id: u32) -> String {
    describe(Reader::new(sim), spell_id).text
}

/// The description for a getter that has no text after a failure: None. VERIFIED (answer 383, a and c): Retail, PTR and
/// Forever have such getters, and Mists has none. INFERRED: Wrath, Era and Anniversary do as Mists.
pub fn resolve_complete_description(sim: &SimState, spell_id: u32) -> Option<String> {
    let description = describe(Reader::new(sim), spell_id);
    let is_shown = !description.has_failed || !ACTIVE.shares_retail_12_api();
    is_shown.then_some(description.text)
}

/// The description of a spell.
#[derive(Default)]
pub struct SpellText {
    pub text: String,
    /// The spells whose tooltips the text adds to its own.
    pub added_spells: Vec<u32>,
    /// A token fails in the client; the text has the raw token.
    pub has_failed: bool,
}

/// An empty text if the simulator has none. INFERRED: a spell in the book of the pet is a pet spell in each place.
fn describe(reader: Reader, spell_id: u32) -> SpellText {
    let mut pet_spells = reader.sim.pet.spells.iter();
    let is_pet_spell = pet_spells.any(|spell| spell.spell_id == spell_id);
    let reader = Reader {
        pet_power: is_pet_spell.then(|| pet_spell_power(reader.sim)),
        ..reader
    };
    collect(reader, |reader| {
        spell_description(reader, spell_id).unwrap_or_default()
    })
}

/// The text that `read` gives, with the reports of its tokens.
fn collect(reader: Reader, read: impl FnOnce(&Reader) -> String) -> SpellText {
    let added = RefCell::default();
    let failures = Failures::default();
    let reader = Reader {
        added_tooltips: Some(&added),
        failures: Some(&failures),
        ..reader
    };
    let text = read(&reader);
    SpellText {
        text,
        added_spells: added.take(),
        has_failed: failures.client.get(),
    }
}

/// The tooltip of a spell link is without the power of the player (answer 355, 4d). VERIFIED (answer 440, d): the
/// tooltip of a spell has the amounts of the learned talents. INFERRED: so has that of a link.
pub fn resolve_tooltip_description(sim: &SimState, spell_id: u32, is_link: bool) -> SpellText {
    let reader = Reader {
        has_modifiers: !is_link,
        talents: Talents::Learned,
        ..Reader::new(sim)
    };
    describe(reader, spell_id)
}

/// The description of the spell with the amounts of the talent. `own_text`, if it is not empty, is in the place of the
/// text of the spell (VERIFIED on Retail, clean room answer 401, b).
pub fn resolve_trait_description(
    sim: &SimState,
    spell_id: u32,
    talent: TalentRank,
    own_text: &str,
) -> SpellText {
    let reader = Reader {
        talents: Talents::Shown(talent),
        ..Reader::new(sim)
    };
    if own_text.is_empty() {
        return describe(reader, spell_id);
    }
    collect(reader, |reader| resolve_text(reader, spell_id, own_text))
}

/// The name of an enchantment with the values of its spells. VERIFIED (answer 660) on Retail, Forever and Mists: a name
/// has no spell of its own. The number in front of a token is the current spell, and `$spell` is the spell 0, which Mists
/// does not know. A token without one of them, or with an unknown spell, stays as it is. INFERRED: PTR does as Retail,
/// the older clients as Mists. None: the simulator has no value for a token.
pub(crate) fn resolve_enchantment_name(sim: &SimState, name: &str) -> Option<String> {
    let failures = Failures::default();
    let reader = Reader {
        failures: Some(&failures),
        ..Reader::new(sim)
    };
    let mut parts = name.split('$');
    let mut shown = parts.next().unwrap_or_default().to_owned();
    for token in parts {
        shown += &match enchantment_spell(token) {
            Some((spell_id, rest)) => resolve_text(&reader, spell_id, &format!("${rest}")),
            None => format!("${token}"),
        };
    }
    (!failures.simulator.get()).then_some(shown)
}

/// The current spell of a token, and the part behind it.
fn enchantment_spell(token: &str) -> Option<(u32, &str)> {
    if ACTIVE.shares_retail_12_api()
        && let Some(rest) = token.strip_prefix("spell")
    {
        return Some((0, rest));
    }
    let (spell_id, digits) = parse_number_prefix(token);
    let spell_id = spell_id.filter(|id| !crate::spell_amounts::is_missing_spell(*id))?;
    Some((spell_id, &token[digits..]))
}

/// The description in the data of this client, without the shared Retail extract. `item` is the
/// item that shows it. VERIFIED (answer 378, b): the item adds the tooltips of `$@spelltooltip` on Retail, PTR and
/// Forever, but not on Mists. INFERRED: Wrath, Era and Anniversary do as Mists.
pub fn resolve_item_spell_description(
    sim: &SimState,
    spell_id: u32,
    item: (u32, ItemKind),
) -> SpellText {
    let is_supplied = sim
        .spell_tooltip_inputs
        .get(&spell_id)
        .is_some_and(|input| input.description.is_some());
    if !is_supplied && crate::spell_descriptions::client_spell_description(spell_id).is_none() {
        return SpellText::default();
    }
    let reader = Reader {
        item: Some(item),
        ..Reader::new(sim)
    };
    let mut description = describe(reader, spell_id);
    if !ACTIVE.shares_retail_12_api() {
        description.added_spells.clear();
    }
    description
}

/// The text of the client with its selected branches. None also if it needs the damage of a weapon that the
/// simulator does not have.
fn client_text(reader: &Reader, spell_id: u32) -> Option<String> {
    let raw = crate::spell_descriptions::client_spell_description(spell_id)?;
    let selected = conditions::select_branches(reader, raw);
    (!weapon_values::has_gap(reader, &selected)).then_some(selected)
}

/// The text of the shared Retail extract. An item shows it only in the text of another spell.
fn shared_text(reader: &Reader, spell_id: u32) -> Option<String> {
    let raw = crate::spell_descriptions::shared_spell_description(spell_id)?;
    (reader.item.is_none() || reader.depth > 0).then(|| raw.to_owned())
}

fn spell_description(reader: &Reader, spell_id: u32) -> Option<String> {
    if let Some(description) = reader
        .spell_tooltip_inputs
        .get(&spell_id)
        .and_then(|input| input.description.as_ref())
    {
        return Some(description.clone());
    }
    let selected = client_text(reader, spell_id).or_else(|| shared_text(reader, spell_id))?;
    Some(resolve_text(reader, spell_id, &selected))
}

/// The aura text of the spell; empty for an aura without one, never the text of the spell. Only an aura of the player has
/// the power of the player in its amounts: VERIFIED on Forever, INFERRED on Retail and PTR (answer 355,
/// 4e). Mists never adds it (VERIFIED, answer 360, d3).
pub fn resolve_aura_description(sim: &SimState, aura: ShownAura) -> String {
    let reader = &Reader {
        has_modifiers: aura.caster == "player" && !ACTIVE.is_classic(),
        aura: Some(aura),
        mount_capability: aura.points.and_then(|points| points.first().copied()),
        ..Reader::new(sim)
    };
    aura_text(reader, aura.spell_id).unwrap_or_default()
}

/// The `AuraDescription_lang` of the spell. None: the simulator has none.
fn aura_text(reader: &Reader, spell_id: u32) -> Option<String> {
    let raw = crate::item_effect_texts::aura_description(spell_id)?;
    Some(resolve_text(reader, spell_id, raw))
}

/// VERIFIED (answer 378, c): the line breaks and the spaces of the text stay, also at its ends.
fn resolve_text(reader: &Reader, spell_id: u32, text: &str) -> String {
    let reader = &Reader {
        text_spell: spell_id,
        ..*reader
    };
    // The branches first: a number of a branch that is not shown does not select a plural.
    let selected = conditions::select_branches(reader, text);
    text_values::replace_values(reader, spell_id, &selected)
}

fn spell_variables(spell_id: u32) -> &'static [(&'static str, &'static str)] {
    match spell_id {
        // SimulationCraft SpellDataDump/allspells.txt:
        // Avenger's Shield: $dmg=${$378286s1*(1+($378285s2/100))}
        31935 => &[("dmg", "$378286s1*(1+($378285s2/100))")],
        // Eye Beam: inactive talent conditionals collapse to the base
        // SimulationCraft branch, $dmg=${$198030s1*10}.
        198013 => &[("dmg", "$198030s1*10")],
        // Consecration: SimulationCraft has
        // $dmg=${$81297s1*$ceil($d/$t1)}. Consecration lasts 12 sec and
        // ticks every 1 sec in our data model.
        26573 => &[("dmg", "$81297s1*12")],
        // Crusader Strike: $damage=${$s1*$<retribution>}; inactive
        // talent/PvP conditionals collapse to a 1.0 multiplier here.
        35395 => &[("damage", "$s1")],
        // Shield of Vengeance: $shield=${$s2/100*$MHP*(1+$@versadmg)}. $s2 is 30 in the client.
        184662 => &[("shield", "$s2/100*$MHP*(1+$@versadmg)")],
        #[cfg(feature = "retail-12-1-5")]
        49143 => retail_effects::FROST_STRIKE_VARIABLES,
        _ => &[],
    }
}

fn named_variable_value(sim: &Reader, spell_id: u32, name: &str) -> Option<f64> {
    spell_variables(spell_id)
        .iter()
        .find_map(|(candidate, expression)| (*candidate == name).then_some(*expression))
        .and_then(|expression| {
            let numeric = replace_expression_variables(sim, spell_id, expression)?;
            evaluate_number_expression(&numeric)
        })
}

/// The expression with a number for each variable. None: one of them has no value, so the expression fails
/// (answer 442, f3). Each variable without a value is reported.
fn replace_expression_variables(sim: &Reader, spell_id: u32, expression: &str) -> Option<String> {
    let mut out = String::with_capacity(expression.len());
    let mut is_complete = true;
    let mut chars = expression.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        if ch != '$' {
            out.push(ch);
            continue;
        }

        let tail = &expression[index + 1..];
        if ExpressionFunction::at_start(tail).is_some() {
            continue;
        }
        if let Some((value, consumed)) = expression_variable(sim, spell_id, tail) {
            out.push_str(&value);
            while chars.peek().is_some_and(|(i, _)| *i < index + 1 + consumed) {
                chars.next();
            }
        } else {
            unread_tokens::report(sim, tail);
            is_complete = false;
        }
    }
    is_complete.then_some(out)
}

/// The value of the variable at the start of `token`, and the length of its text.
fn expression_variable(sim: &Reader, spell_id: u32, token: &str) -> Option<(String, usize)> {
    if let Some((value, _)) = mastery_factor(sim, token) {
        let length = token.find(|next: char| !next.is_ascii_alphanumeric());
        return Some((value.to_string(), length.unwrap_or(token.len())));
    }
    parse_angle_value_token(sim, spell_id, token)
        .or_else(|| parse_value_token(sim, spell_id, token))
        .map(|(value, length)| (value.to_string(), length + ignored_length(token, length)))
        .filter(|(_, length)| {
            !token[*length..].starts_with(|next: char| next.is_ascii_alphabetic())
        })
        .or_else(|| references::read(sim, spell_id, token))
}

/// The characters behind a value in `${...}` that have no effect: up to the end of the part, as in `${$u1+1}`, `${$w1~}`
/// and `${$m2$*2}` (VERIFIED on Retail, PTR, Forever and Mists, answer 397). Gap: a letter there can be a longer name
/// that the resolver does not know, so the variable has no value.
fn ignored_length(token: &str, length: usize) -> usize {
    const ENDS: &[char] = &[
        ' ', ',', '(', ')', '[', ']', '^', '*', '/', '%', '+', '-', '#',
    ];
    let (value, behind) = token.split_at(length);
    let has_index = value.ends_with(['h', 'u', 'n', 'i', 'v', 'H', 'U', 'N', 'I', 'V'])
        && starts_with_index(behind);
    if has_index || behind.starts_with(['~', '$', '<']) {
        behind.find(ENDS).unwrap_or(behind.len())
    } else {
        0
    }
}

fn starts_with_index(text: &str) -> bool {
    text.starts_with(|digit| matches!(digit, '1'..='9'))
}

/// Stands for the letters `signw`.
const SIGNED_AURA_AMOUNT: char = '±';
/// Stands for the letters `proccooldown`.
const PROC_COOLDOWN: char = '⌛';

/// Stands for `$bc`, the bonus coefficient of an effect.
const BONUS_COEFFICIENT: char = '⚖';

/// Stands for `$c` without an index, the power cost. `$c1` is a condition.
const POWER_COST: char = '⛁';

/// The letter of a variable and its length in the text.
fn split_letter(text: &str) -> Option<(char, usize)> {
    if text.starts_with("signw") {
        return Some((SIGNED_AURA_AMOUNT, 5));
    }
    if text.starts_with("proccooldown") {
        return Some((PROC_COOLDOWN, 12));
    }
    if text.starts_with("bc") {
        return Some((BONUS_COEFFICIENT, 2));
    }
    if text.starts_with(['c', 'C'])
        && !text[1..].starts_with(|next: char| next.is_ascii_alphanumeric())
    {
        return Some((POWER_COST, 1));
    }
    text.chars()
        .next()
        .map(|letter| (letter, letter.len_utf8()))
}

/// The value of a token after its factor, and the length of the token.
fn parse_value_token(sim: &Reader, current_spell_id: u32, token: &str) -> Option<(f64, usize)> {
    let (scale, factor_length) = text_values::read_factor(token);
    let (value, length) = unscaled_value(sim, current_spell_id, &token[factor_length..])?;
    if factor_length == 0 {
        return Some((value, length));
    }
    Some((f64::from(value as f32 * scale), factor_length + length))
}

fn unscaled_value(sim: &Reader, current_spell_id: u32, token: &str) -> Option<(f64, usize)> {
    if let Some(value) = parse_special_value_token(sim, token) {
        return Some(value);
    }
    if let Some(marker) = level_amounts::parse_marker(token) {
        let (low, high) = level_amounts::marker_limits(sim, &marker);
        return Some((average(low, high), marker.length));
    }

    let effect = parse_effect_token(current_spell_id, token)?;
    let value = effect_value(sim, effect.spell_id, effect.index, effect.kind)?;
    Some((value, effect.length))
}

/// A variable of an effect: `s1`, `589o1`.
struct EffectToken {
    spell_id: u32,
    index: u32,
    kind: char,
    length: usize,
}

/// VERIFIED (answer 366, b): a spell that the client does not have is the current spell.
fn token_spell(current_spell_id: u32, referenced_id: Option<u32>) -> u32 {
    referenced_id
        .filter(|id| !crate::spell_amounts::is_missing_spell(*id))
        .unwrap_or(current_spell_id)
}

fn parse_effect_token(current_spell_id: u32, token: &str) -> Option<EffectToken> {
    let (referenced_id, digits) = parse_number_prefix(token);
    let spell_id = token_spell(current_spell_id, referenced_id);
    let suffix = &token[digits..];
    if let Some(rest) = suffix
        .strip_prefix("ec")
        .or_else(|| suffix.strip_prefix("EC"))
    {
        return enchant_token(spell_id, rest, digits + 2);
    }
    let (kind, letters) = split_letter(suffix)?;
    let (named_index, effect_digits) = parse_effect_index(kind, &suffix[letters..]);
    Some(EffectToken {
        spell_id,
        index: existing_effect_index(kind, spell_id, named_index),
        kind,
        length: digits + letters + effect_digits,
    })
}

/// An index in the enchant row, not in SpellEffect.
const ENCHANT: char = '⚒';
const ENCHANT_DURATION: u32 = 8;

/// `$ec1s2` reads `$s2` of argument 1. `$ecs1` reads the first amount (answer 461).
fn enchant_token(spell_id: u32, rest: &str, prefix: usize) -> Option<EffectToken> {
    let field = |index, length| EffectToken {
        spell_id,
        index,
        kind: ENCHANT,
        length: prefix + length,
    };
    if let Some((index, length)) = enchant_limit(rest) {
        return Some(field(index, length));
    }
    let alias = usize::from(rest.starts_with(['s', 'S']));
    let (slot, digits) = parse_number_prefix(&rest[alias..]);
    let index = slot.unwrap_or(1).checked_sub(1).filter(|slot| *slot < 3)?;
    let length = alias + digits;
    let tail = &rest[length..];
    if alias == 0 && tail.starts_with(['s', 'S']) {
        let argument = crate::spell_amounts::enchant(spell_id)?[3 + index as usize];
        return Some(argument_amount(
            u32::try_from(argument).ok()?,
            &tail[1..],
            prefix + length + 1,
        ));
    }
    Some(field(index, length))
}

/// The place in the row and the length of the name behind `$ec`. `$ecim` and `$ecix` are the stored item levels
/// (VERIFIED, answer 485).
fn enchant_limit(name: &str) -> Option<(u32, usize)> {
    match name.as_bytes() {
        [b'i' | b'I', b'm' | b'M', ..] => Some((9, 2)),
        [b'i' | b'I', b'x' | b'X', ..] => Some((10, 2)),
        [b'm' | b'M', ..] => Some((6, 1)),
        [b'x' | b'X', ..] => Some((7, 1)),
        [b'd' | b'D', ..] => Some((ENCHANT_DURATION, 1)),
        _ => None,
    }
}

fn argument_amount(spell_id: u32, tail: &str, prefix: usize) -> EffectToken {
    let (effect, count) = parse_effect_index('s', tail);
    EffectToken {
        spell_id,
        index: existing_effect_index('s', spell_id, effect),
        kind: 's',
        length: prefix + count,
    }
}

fn effect_value(sim: &Reader, spell_id: u32, index: u32, kind: char) -> Option<f64> {
    Some(match kind {
        'd' | 'D' => crate::spell_amounts::duration(spell_id)?,
        'a' | 'A' | 't' | 'f' | 'F' | 'x' => {
            crate::spell_amounts::effect_field(spell_id, index, kind)?
        }
        // VERIFIED (answer 323): `$w` and `$signw` are whole, .5 away from zero, also in `${...}`.
        // They have the effect index of `$s` (R88h276).
        'w' => server_amount(sim, spell_id, index)?.abs().round(),
        SIGNED_AURA_AMOUNT => server_amount(sim, spell_id, index)?.round(),
        'W' => server_amount(sim, spell_id, index)?,
        ENCHANT => f64::from(crate::spell_amounts::enchant(spell_id)?[index as usize]),
        PROC_COOLDOWN => crate::spell_amounts::proc_cooldown(spell_id)?,
        BONUS_COEFFICIENT => crate::spell_amounts::bonus_coefficient(spell_id, index)?,
        POWER_COST => f64::from(crate::c_api::spell_affordability::table_cost(
            sim, spell_id,
        )?),
        'h' | 'H' | 'n' | 'N' | 'u' | 'U' | 'i' | 'I' | 'v' | 'V' => {
            crate::spell_amounts::count(spell_id, kind.to_ascii_lowercase())?
        }
        kind if is_amount(kind) => effect_amount(sim, spell_id, index, kind)?,
        _ => return None,
    })
}

/// The amount of an aura that the server sends. VERIFIED on Forever and Retail (answer 362, c): the client
/// calculates none, so an effect without a sent amount has 0. Without a supplied aura the calculated
/// amount, not cut, is the one that the server of the simulator sends (a decision of this project).
fn server_amount(sim: &Reader, spell_id: u32, index: u32) -> Option<f64> {
    match sim.aura {
        Some(ShownAura {
            spell_id: aura,
            points: Some(points),
            ..
        }) if aura == spell_id => {
            let place = index.checked_sub(1)? as usize;
            Some(points.get(place).copied().unwrap_or(0.0))
        }
        _ => {
            // VERIFIED (answer 440, c): a talent does not change `$w`.
            let reader = Reader {
                talents: Talents::None,
                ..*sim
            };
            effect_amount(&reader, spell_id, index, 's')
        }
    }
}

/// The average, with its sign: the value of an amount in `${...}` (VERIFIED, answers 320, 323).
fn effect_amount(sim: &Reader, spell_id: u32, index: u32, kind: char) -> Option<f64> {
    let (low, high) = effect_limits(sim, spell_id, index, kind)?;
    Some(average(low, high))
}

fn average(low: f32, high: f32) -> f64 {
    f64::from((low + high) / 2.0)
}

/// The limits of an amount of an effect from the table of the client.
fn effect_limits(sim: &Reader, spell_id: u32, index: u32, kind: char) -> Option<(f32, f32)> {
    sim.amount(AmountKey::Effect(spell_id, index), kind)
}

fn parse_special_value_token(sim: &Reader, token: &str) -> Option<(f64, usize)> {
    if let Some(value) = weapon_values::weapon_value(sim, token) {
        return Some(value);
    }
    if let Some(value) = mastery_factor(sim, token) {
        return Some(value);
    }
    if let Some(value) = player_value(sim, token) {
        return Some(value);
    }
    match token {
        value if value.starts_with("@versadmg") && !value.starts_with("@versadmgred") => {
            Some((sim.player.stats.versatility_pct() / 100.0, 9))
        }
        value if value.starts_with("SP") || is_name(value, "sp") => {
            let school = spell_power_school(&value[2..]);
            Some((best_spell_power(&sim.player, school.0), 2 + school.1))
        }
        _ => None,
    }
}

/// A value of the player with an exact name, and the length of the name. VERIFIED on Retail, PTR, Forever and Mists
/// (answer 442, a to c), ASSUMPTION on the other clients. A name in lower case is the base value; an attribute has no
/// buff part in the simulator, so both of its names have the same value.
fn player_value(sim: &Reader, token: &str) -> Option<(f64, usize)> {
    let length = token
        .find(|letter: char| !letter.is_ascii_alphanumeric())
        .unwrap_or(token.len());
    let player = &sim.player;
    let value = match &token[..length] {
        "MHP" | "mhp" => player.health_max as f64,
        "STR" | "str" => player.stats.strength,
        "INT" | "int" => player.stats.intellect,
        "AGI" | "agi" => player.stats.agility,
        "STA" | "sta" => player.stats.stamina,
        // Gap: Retail, PTR and Mists have no spirit of the player here.
        #[cfg(not(any(feature = "retail-12-1-5", feature = "client-mists")))]
        "SPI" | "spi" => player.stats.spirit,
        "PL" | "pl" => player.level as f64,
        // INFERRED: a multiplier without a change. Which value of the player it is, is UNKNOWN.
        "pctH" => 1.0,
        name => named_attack_power(player, name)?,
    };
    Some((value, length))
}

/// The effective attack power in upper case and the base one in lower case (VERIFIED, answer 442, a6).
fn named_attack_power(player: &PlayerState, name: &str) -> Option<f64> {
    Some(match name {
        "AP" => effective_attack_power(player, MELEE, Hand::Main),
        "OAP" => effective_attack_power(player, MELEE, Hand::Off),
        "RAP" => effective_attack_power(player, RANGED, Hand::Main),
        "ap" => base_attack_power(player, MELEE),
        "oap" => base_attack_power(player, MELEE) * 0.5,
        "rap" => base_attack_power(player, RANGED),
        _ => return None,
    })
}

/// The name itself, such as `$sp`, but not another name with this start.
fn is_name(token: &str, name: &str) -> bool {
    token
        .strip_prefix(name)
        .is_some_and(|rest| !rest.starts_with(|letter: char| letter.is_ascii_alphanumeric()))
}

/// The school mask of `$SPH`, `$SPFR` and so on from the letters behind `SP`, and their number.
/// INFERRED: without letters it is the best value of all schools.
fn spell_power_school(letters: &str) -> (u32, usize) {
    const SCHOOLS: [(&str, u32); 6] = [
        ("FI", 1 << 2),
        ("FR", 1 << 4),
        ("H", 1 << 1),
        ("N", 1 << 3),
        ("S", 1 << 5),
        ("A", 1 << 6),
    ];
    SCHOOLS
        .iter()
        .find(|(name, _)| letters.starts_with(name))
        .map_or((0x7f, 0), |(name, mask)| (*mask, name.len()))
}

/// `$mas`, the factor of the active specialization for points of mastery. VERIFIED on Retail and Forever (answer 461, 2),
/// INFERRED on PTR: it is not the mastery of the player, a specialization without a mastery spell has 1, and no
/// specialization has 0. `$mastery` is `$mas` and the letters `tery`, which have no effect in `${...}`. The classic
/// clients do not have the name.
fn mastery_factor(sim: &SimState, token: &str) -> Option<(f64, usize)> {
    const NAME: &str = "mas";
    // A spell ID has no effect.
    let digits = parse_number_prefix(token).1;
    if ACTIVE.is_classic() || !token[digits..].starts_with(NAME) {
        return None;
    }
    let factor = match conditions::active_specialization(sim) {
        None => 0.0,
        Some(spec) => match spec.mastery_spell_ids.first() {
            None => 1.0,
            Some(spell) => crate::spell_amounts::mastery_factor(*spell)?,
        },
    };
    Some((factor, digits + NAME.len()))
}

fn parse_angle_value_token(sim: &Reader, spell_id: u32, token: &str) -> Option<(f64, usize)> {
    let variable = token.strip_prefix('<')?;
    let end = variable.find('>')?;
    let name = &variable[..end];
    named_variable_value(sim, spell_id, name).map(|value| (value, end + 2))
}

/// The effect index, from 1, behind the letter of a variable and the length of its digits. VERIFIED
/// on Retail, PTR, Mists and Forever for the amounts (clean room answer 327, A), INFERRED on Wrath,
/// Era and Anniversary: the index has at most two digits, and 0 is the first
/// effect.
/// VERIFIED (answer 394, 5): one digit from 1 to 9 behind `$d` has no effect, and `$h`, `$u`, `$n` and `$i` have no
/// index, so a digit behind them is text.
fn parse_effect_index(kind: char, text: &str) -> (u32, usize) {
    match kind.to_ascii_lowercase() {
        'd' => return (1, usize::from(starts_with_index(text))),
        'h' | 'u' | 'n' | 'i' | 'v' | PROC_COOLDOWN => return (1, 0),
        _ => {}
    }
    if !is_amount(kind) {
        let (index, digits) = parse_number_prefix(text);
        return (index.unwrap_or(1), digits);
    }
    let digits = parse_number_prefix(text).1.min(2);
    let index = text[..digits].parse().unwrap_or(1);
    (index.max(1), digits)
}

/// The index of an amount or a radius above the effects of the spell is the first effect (VERIFIED,
/// answers 327, A and 366, c), but not the index of a period. `amount_place` in `tools/classic_db2.py`
/// is this rule for the generated texts.
fn existing_effect_index(kind: char, spell_id: u32, index: u32) -> u32 {
    let is_above =
        |count| (is_amount(kind) || matches!(kind, 'a' | 'A' | 'f' | 'F')) && index > count;
    if crate::spell_lookup::effect_count(spell_id).is_some_and(is_above) {
        1
    } else {
        index
    }
}

fn is_amount(kind: char) -> bool {
    matches!(kind, 's' | 'S' | 'm' | 'M' | 'o' | 'O')
}

fn parse_number_prefix(text: &str) -> (Option<u32>, usize) {
    let count = text
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .map(char::len_utf8)
        .sum();
    if count == 0 {
        return (None, 0);
    }
    (text[..count].parse().ok(), count)
}

/// VERIFIED (answer 319): each number and each step has 32 bits. VERIFIED on Retail, PTR, Forever and Mists (answer 442,
/// f), ASSUMPTION on the other clients: what is behind a complete term and is not an operator ends the expression, as the
/// `)` in `2*3)`.
fn evaluate_number_expression(expression: &str) -> Option<f64> {
    let tokens = tokenize_expression(expression)?;
    let mut parser = NumberExpressionParser { tokens, index: 0 };
    parser.parse_sum().map(f64::from)
}

#[derive(Clone, Copy)]
enum NumberToken {
    Number(f32),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Comma,
    Function(ExpressionFunction),
    LeftParen,
    RightParen,
}

/// A function of `${...}`; the letters can be upper case (VERIFIED, clean room answer 366, d). `FUNCTIONS` in
/// `tools/classic_db2.py` has the same list. The client also has `basehp` and `basemp`, which no text here uses.
#[derive(Clone, Copy)]
enum ExpressionFunction {
    Abs,
    Floor,
    Ceil,
    Min,
    Max,
    Clamp,
    GreaterThan,
    LessThan,
    GreaterOrEqual,
    LessOrEqual,
    Equal,
    Condition,
}

impl ExpressionFunction {
    /// The function whose name and `(` are the start of `text`, and the length of the name.
    fn at_start(text: &str) -> Option<(Self, usize)> {
        const NAMES: [(&str, ExpressionFunction); 12] = [
            ("abs", ExpressionFunction::Abs),
            ("floor", ExpressionFunction::Floor),
            ("ceil", ExpressionFunction::Ceil),
            ("min", ExpressionFunction::Min),
            ("max", ExpressionFunction::Max),
            ("clamp", ExpressionFunction::Clamp),
            ("gt", ExpressionFunction::GreaterThan),
            ("lt", ExpressionFunction::LessThan),
            ("gte", ExpressionFunction::GreaterOrEqual),
            ("lte", ExpressionFunction::LessOrEqual),
            ("eq", ExpressionFunction::Equal),
            ("cond", ExpressionFunction::Condition),
        ];
        let length = text.find(|letter: char| !letter.is_ascii_alphabetic())?;
        let (_, function) = NAMES
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(&text[..length]))?;
        text[length..]
            .starts_with('(')
            .then_some((*function, length))
    }

    /// None: the number of values does not fit the function.
    fn apply(self, values: &[f32]) -> Option<f32> {
        Some(match (self, values) {
            (Self::Abs, [value]) => value.abs(),
            (Self::Floor, [value]) => value.floor(),
            (Self::Ceil, [value]) => value.ceil(),
            (Self::Min, [first, second]) => first.min(*second),
            (Self::Max, [first, second]) => first.max(*second),
            (Self::Clamp, [value, low, high]) => value.max(*low).min(*high),
            (Self::GreaterThan, [left, right]) => f32::from(u8::from(left > right)),
            (Self::LessThan, [left, right]) => f32::from(u8::from(left < right)),
            (Self::GreaterOrEqual, [left, right]) => f32::from(u8::from(left >= right)),
            (Self::LessOrEqual, [left, right]) => f32::from(u8::from(left <= right)),
            (Self::Equal, [left, right]) => f32::from(u8::from((left - right).abs() < 0.0001)),
            (Self::Condition, [test, yes, no]) => {
                if *test == 0.0 {
                    *no
                } else {
                    *yes
                }
            }
            _ => return None,
        })
    }
}

/// The tokens up to the first character that no token has.
fn tokenize_expression(expression: &str) -> Option<Vec<NumberToken>> {
    let mut tokens = Vec::new();
    let mut index = 0;
    let bytes = expression.as_bytes();
    while index < bytes.len() {
        let ch = bytes[index] as char;
        if let Some((function, length)) = ExpressionFunction::at_start(&expression[index..]) {
            tokens.push(NumberToken::Function(function));
            index += length;
        } else if let Some(token) = operator_token(ch) {
            tokens.push(token);
            index += 1;
        } else if ch.is_ascii_whitespace() {
            index += 1;
        } else if ch.is_ascii_digit() || ch == '.' {
            let number = parse_number_token(expression, &mut index)?;
            tokens.push(NumberToken::Number(number));
        } else {
            break;
        }
    }
    Some(tokens)
}

fn operator_token(ch: char) -> Option<NumberToken> {
    match ch {
        '+' => Some(NumberToken::Plus),
        '-' => Some(NumberToken::Minus),
        '*' => Some(NumberToken::Star),
        '/' => Some(NumberToken::Slash),
        '%' => Some(NumberToken::Percent),
        '^' => Some(NumberToken::Caret),
        ',' => Some(NumberToken::Comma),
        '(' => Some(NumberToken::LeftParen),
        ')' => Some(NumberToken::RightParen),
        _ => None,
    }
}

fn parse_number_token(expression: &str, index: &mut usize) -> Option<f32> {
    let bytes = expression.as_bytes();
    let start = *index;
    match bytes.get(*index).copied().map(char::from)? {
        '0'..='9' | '.' => {
            *index += 1;
            while *index < bytes.len()
                && ((bytes[*index] as char).is_ascii_digit() || bytes[*index] == b'.')
            {
                *index += 1;
            }
            expression[start..*index].parse().ok()
        }
        _ => None,
    }
}

/// VERIFIED on Mists, INFERRED on the others (answer 366, d): a division or a modulo by 0 is 0.
fn divided(left: f32, right: f32, divide: impl Fn(f32, f32) -> f32) -> f32 {
    if right == 0.0 {
        0.0
    } else {
        divide(left, right)
    }
}

struct NumberExpressionParser {
    tokens: Vec<NumberToken>,
    index: usize,
}

impl NumberExpressionParser {
    fn parse_sum(&mut self) -> Option<f32> {
        let mut value = self.parse_product()?;
        while let Some(token) = self.current() {
            match token {
                NumberToken::Plus => {
                    self.index += 1;
                    value += self.parse_product()?;
                }
                NumberToken::Minus => {
                    self.index += 1;
                    value -= self.parse_product()?;
                }
                _ => break,
            }
        }
        Some(value)
    }

    fn parse_product(&mut self) -> Option<f32> {
        let mut value = self.parse_power()?;
        while let Some(token) = self.current() {
            match token {
                NumberToken::Star => {
                    self.index += 1;
                    value *= self.parse_power()?;
                }
                NumberToken::Slash => {
                    self.index += 1;
                    value = divided(value, self.parse_power()?, |left, right| left / right);
                }
                NumberToken::Percent => {
                    self.index += 1;
                    value = divided(value, self.parse_power()?, |left, right| left % right);
                }
                _ => break,
            }
        }
        Some(value)
    }

    /// INFERRED: `^` binds stronger than `*`.
    fn parse_power(&mut self) -> Option<f32> {
        let mut value = self.parse_factor()?;
        while matches!(self.current(), Some(NumberToken::Caret)) {
            self.index += 1;
            value = value.powf(self.parse_factor()?);
        }
        Some(value)
    }

    fn parse_factor(&mut self) -> Option<f32> {
        match self.current()? {
            NumberToken::Number(value) => {
                self.index += 1;
                Some(value)
            }
            NumberToken::Minus => {
                self.index += 1;
                self.parse_factor().map(|value| -value)
            }
            NumberToken::LeftParen => self.parse_group(),
            NumberToken::Function(function) => {
                self.index += 1;
                function.apply(&self.parse_values()?)
            }
            _ => None,
        }
    }

    fn parse_group(&mut self) -> Option<f32> {
        match self.parse_values()?[..] {
            [value] => Some(value),
            _ => None,
        }
    }

    /// `(a, b, c)`.
    fn parse_values(&mut self) -> Option<Vec<f32>> {
        if !matches!(self.current(), Some(NumberToken::LeftParen)) {
            return None;
        }
        let mut values = Vec::new();
        loop {
            self.index += 1;
            values.push(self.parse_sum()?);
            match self.current()? {
                NumberToken::Comma => {}
                NumberToken::RightParen => break,
                _ => return None,
            }
        }
        self.index += 1;
        Some(values)
    }

    fn current(&self) -> Option<NumberToken> {
        self.tokens.get(self.index).copied()
    }
}

fn format_number(value: f64) -> String {
    if value.abs() >= 100.0 || (value.fract()).abs() < 0.001 {
        (value.round() as i64).to_string()
    } else {
        format!("{value:.1}")
    }
}

fn format_tooltip_value(value: f64) -> String {
    format_number(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::ClientProfile;
    use crate::lua_api::game_data::{AuraIcon, AuraInfo};

    fn resolve_text(sim: &SimState, spell_id: u32, text: &str) -> String {
        super::resolve_text(&Reader::new(sim), spell_id, text)
    }

    pub(super) fn aura(spell_id: i32) -> AuraInfo {
        AuraInfo {
            name: format!("Aura {spell_id}"),
            spell_id,
            icon: AuraIcon::FileId(spell_id),
            duration: 30.0,
            expiration_time: 30.0,
            applications: 1,
            source_unit: "player".into(),
            is_helpful: true,
            is_raid: false,
            is_nameplate_only: false,
            is_stealable: false,
            can_apply_aura: true,
            is_from_player_or_player_pet: true,
            dispel_type: None,
            aura_instance_id: spell_id,
        }
    }

    /// An aura of the player without amounts of the server.
    pub(super) fn own_aura<'a>(spell_id: u32) -> ShownAura<'a> {
        ShownAura {
            spell_id,
            caster: "player",
            caster_name: "Caster",
            points: None,
        }
    }

    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    fn link_text(sim: &SimState, spell_id: u32) -> String {
        resolve_tooltip_description(sim, spell_id, true).text
    }

    fn paladin() -> SimState {
        let mut sim = SimState::default();
        sim.player.class_index = 2;
        sim.player.active_spec_index = 1;
        sim
    }

    /// Clean room answer 366, a and b: Phoenix Flames (194466) and Burning Rush (111400).
    #[cfg(feature = "client-retail")]
    #[test]
    fn a_chain_amplitude_and_a_duration_without_an_end() {
        let sim = SimState::default();
        let shown = |spell_id, text| resolve_text(&sim, spell_id, text);
        assert_eq!(shown(238127, "${$194466f1*100}% damage"), "75% damage");
        assert_eq!(shown(194466, "$f1 of it"), "0.8 of it");
        assert_eq!(shown(111400, "Lasts $d."), "Lasts until canceled.");
        assert_eq!(shown(1, "Lasts ${$111400d+1}."), "Lasts 1.");
    }

    /// Clean room answers 394, 5 and 397, 2. Spell 24858 has a stored chance of 0.
    #[cfg(feature = "client-retail")]
    #[test]
    fn the_counts_of_a_spell() {
        let sim = SimState::default();
        for (text, shown) in [
            ("$44544u, $44544u1 and ${$44544u1+1}", "2, 21 and 3"),
            ("$145152N, $5484i and $2823h%", "3, 5 and 30%"),
            ("$24858h% or $2823h.1%.", "0% or 30.0%."),
            ("$311213u", "0"),
            ("$31935x $ltarget:targets;", "3 targets"),
        ] {
            assert_eq!(resolve_text(&sim, 1, text), shown, "{text}");
        }
    }

    /// `$o1` of 102694 is a real 0: its effect has no points and no factor in the client tables. 120573 has
    /// 10 points and 6 ticks.
    #[cfg(feature = "client-retail")]
    #[test]
    fn a_total_is_the_points_by_the_ticks() {
        let sim = SimState::default();
        assert_eq!(
            resolve_spell_description(&sim, 102694),
            "Heals 0 damage over 8 sec."
        );
        let healing = resolve_spell_description(&sim, 120573);
        assert!(
            healing.contains("for 60% of their health over 6 sec."),
            "{healing}"
        );
    }

    /// Clean room answer 366, a and b: Death Strike and the effigy of the White Tiger.
    #[cfg(feature = "client-mists")]
    #[test]
    fn a_chain_amplitude_and_a_duration_without_an_end() {
        let sim = SimState::default();
        assert!(resolve_spell_description(&sim, 49998).contains("heals you for 20% of the damage"));
        let effigy = resolve_spell_description(&sim, 132578);
        assert!(effigy.contains("dealing 0 damage over until cancelled. Lasts for 45 sec."));
    }

    /// `EffectChainAmplitude` 5 gives `$F` (INFERRED on Wrath from answer 366).
    #[cfg(feature = "client-wrath")]
    #[test]
    fn a_chain_amplitude_and_the_sex_of_the_player() {
        let mut sim = SimState::default();
        for (sex, his) in [(2, "his"), (3, "her")] {
            sim.player.sex = sex;
            assert_eq!(
                resolve_spell_description(&sim, 49998),
                format!(
                    "A deadly attack that deals 75% weapon damage plus 84 and heals the Death Knight for 5% of \
                     {his} maximum health for each of {his} diseases on the target."
                )
            );
        }
    }

    /// `$ghim:her;` of 23179.
    #[cfg(any(feature = "client-retail", feature = "client-wrath"))]
    #[test]
    fn a_text_has_the_form_for_the_sex_of_the_player() {
        let mut sim = SimState::default();
        for (sex, form) in [(2, "making him friendly"), (3, "making her friendly")] {
            sim.player.sex = sex;
            let text = resolve_spell_description(&sim, 23179);
            assert!(text.contains(form), "{text}");
        }
    }

    /// 0.6 for each level after the first, up to level 5. The row has a coefficient of the spell power, and these
    /// clients do not use it (INFERRED, `HAS_POWER_BONUS`).
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    #[test]
    fn a_fireball_grows_up_to_its_last_level_and_has_no_spell_power() {
        let mut sim = SimState::default();
        for (level, amount) in [(1, "14 to 22"), (5, "16 to 25"), (60, "16 to 25")] {
            sim.player.level = level;
            for intellect in [0.0, 100.0] {
                sim.player.stats.intellect = intellect;
                let text = resolve_spell_description(&sim, 133);
                let start = format!("Hurls a fiery ball that causes {amount} Fire damage");
                assert!(text.starts_with(&start), "{level} {intellect}: {text}");
            }
        }
    }

    /// `SpellMisc` and `SpellDuration` of each client. A spell without a row keeps no number, not a 0. The spells
    /// have a row because a text of the client names them.
    #[test]
    fn a_duration_is_the_one_of_the_client() {
        let (spell, own, other) = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr => (853, "6", ("$25771d", "30")),
            ClientProfile::Mists => (853, "6", ("$47528d", "4")),
            ClientProfile::WowForever => (853, "3", ("$25771d", "60")),
            ClientProfile::Wrath => (1513, "10", ("$47528d", "4")),
            ClientProfile::Era | ClientProfile::Anniversary => (1513, "10", ("$853d", "3")),
        };
        let sim = SimState::default();
        let seconds = |text| replace_expression_variables(&Reader::new(&sim), spell, text);
        assert_eq!(seconds("$d").as_deref(), Some(own));
        assert_eq!(seconds(other.0).as_deref(), Some(other.1));
        assert_eq!(
            seconds("$d~1*$d$/2-$d<0"),
            Some(format!("{own}*{own}/2-{own}"))
        );
        // A longer name that the resolver does not know.
        assert_eq!(seconds("$dname/2"), None);
        assert_eq!(crate::spell_amounts::duration(1), None);
        let shown = |text| resolve_text(&sim, spell, text);
        assert_eq!(
            shown("$d, $D, $d1"),
            format!("{own} sec, {own} sec, {own} sec")
        );
        assert_eq!(shown("$d0, $d12"), format!("{own} sec0, {own} sec2"));
    }

    /// Clean room answer 442, f3. A variable without a value is not 0.
    #[test]
    fn a_variable_without_a_value_fails_the_whole_expression() {
        let sim = SimState::default();
        let shown = |text| resolve_text(&sim, 1, text);
        for text in [
            "Once every ${$noname/5*18} sec.",
            "Once every ${2+$noname} sec.",
        ] {
            assert_eq!(shown(text), "Once every sec.", "{text}");
        }
        assert_eq!(shown("Once every ${2*3)} sec."), "Once every 6 sec.");
    }

    /// Clean room answer 366, d.
    #[test]
    fn the_functions_and_operators_of_an_expression() {
        for (expression, value) in [
            ("abs(3-8)", 5.0),
            ("17%8", 1.0),
            ("2*3^2", 18.0),
            ("lt(8,9)+LT(9,8)", 1.0),
            ("1+5/0+5%0", 1.0),
            ("gte(2,2)+gte(1,2)", 1.0),
            ("lte(2,2)+LTE(3,2)", 1.0),
            ("eq(1,1.00005)+eq(1,1.001)", 1.0),
            ("2*3)*4", 6.0),
            ("2*(3+1) x+1", 8.0),
        ] {
            assert_eq!(
                evaluate_number_expression(expression),
                Some(value),
                "{expression}"
            );
        }
        for wrong in ["2*", "(2 x)"] {
            assert!(evaluate_number_expression(wrong).is_none(), "{wrong}");
        }
    }

    // The shape of Flash of Light 19750: specialization 1 and an aura.
    #[test]
    fn compound_aura_conditional_keeps_its_branch_text() {
        let mut sim = paladin();
        let text = "Heal for $?$c1&$?a777[boosted amount][base amount].";
        assert_eq!(resolve_text(&sim, 19750, text), "Heal for base amount.");
        sim.player.buffs.push(aura(777));
        assert_eq!(resolve_text(&sim, 19750, text), "Heal for boosted amount.");
    }

    #[test]
    fn an_amount_reads_two_digits_and_the_index_0_is_the_first_effect() {
        for kind in ['s', 'S', 'm', 'M', 'o', 'O'] {
            for (text, expected) in [
                ("", (1, 0)),
                ("0 damage", (1, 1)),
                ("2%", (2, 1)),
                ("02", (2, 2)),
                ("10", (10, 2)),
                ("105", (10, 2)),
            ] {
                assert_eq!(parse_effect_index(kind, text), expected, "{kind}{text}");
            }
        }
    }

    #[test]
    fn an_amount_above_the_effects_of_the_spell_is_the_first_effect() {
        // Spells with a row for their first effect.
        let spell = match ACTIVE {
            ClientProfile::Retail | ClientProfile::Ptr => 5277,
            ClientProfile::Mists => 58875,
            _ => 26573,
        };
        let mut sim = SimState::default();
        sim.player.stats.intellect = 100.0;
        let first = resolve_text(&sim, spell, "$s1");
        assert!(
            !first.is_empty() && first != "0" && first != "s1",
            "{first}"
        );
        assert_eq!(resolve_text(&sim, spell, "$s99"), first);
        let count = crate::spell_lookup::effect_count(spell).unwrap();
        for kind in ['s', 'S', 'm', 'M', 'o', 'O'] {
            assert_eq!(existing_effect_index(kind, spell, count), count, "{kind}");
            assert_eq!(existing_effect_index(kind, spell, count + 1), 1, "{kind}");
            assert_eq!(existing_effect_index(kind, u32::MAX, 9), 9, "no table row");
        }
        assert_eq!(existing_effect_index('a', spell, count + 1), 1);
        assert_eq!(existing_effect_index('t', spell, count + 1), count + 1);
    }

    /// VERIFIED (answer 378, c): the client does not join lines or spaces, and does not cut the ends.
    #[test]
    fn a_text_keeps_its_line_breaks_and_spaces() {
        let sim = SimState::default();
        for text in [" One.  Two.\r\n\r\nThree.\n", "\n"] {
            assert_eq!(resolve_text(&sim, 0, text), text);
        }
        assert_eq!(resolve_text(&sim, 0, "By ${(1+2)\r\n*3}."), "By 9.");
    }

    // The shape of Combustion 190319: the first active aura; a number without a letter is unknown.
    #[test]
    fn standalone_aura_chain_still_selects_first_active() {
        let mut sim = paladin();
        let text = "Cast.$?a111[first active]?a222[second active]?333[extra][]";
        assert_eq!(resolve_text(&sim, 190319, text), "Cast.");
        sim.player.buffs.push(aura(222));
        assert_eq!(resolve_text(&sim, 190319, text), "Cast.second active");
        sim.player.buffs.push(aura(111));
        assert_eq!(resolve_text(&sim, 190319, text), "Cast.first active");
    }

    /// Clean room answer 460: cut in the text, exact in `${...}`, 0 for a spell that has none.
    #[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
    #[test]
    fn the_proc_cooldown_is_cut_in_the_text_and_exact_in_an_expression() {
        #[cfg(feature = "client-wowforever")]
        let cases = [
            (20150, "once every $proccooldown sec.", "once every 3 sec."),
            (20177, "every $proccooldown sec", "every 1 sec"),
            (20177, "every ${$proccooldown}.1 sec", "every 1.5 sec"),
            (
                1,
                "every $20177proccooldown or ${$20177proccooldown*4}",
                "every 1 or 6",
            ),
        ];
        // 390808 has 900 ms.
        #[cfg(feature = "retail-12-1-5")]
        let cases = [
            (974, "once every $proccooldown sec.", "once every 3 sec."),
            (268437, "every $270654proccooldown sec", "every 6 sec"),
            (390808, "$proccooldown or ${$proccooldown+0.1}", "0 or 1"),
            (390808, "${$proccooldown}.1 sec", "0.9 sec"),
        ];
        let sim = SimState::default();
        for (spell, text, want) in cases {
            assert_eq!(resolve_text(&sim, spell, text), want, "{spell} {text}");
        }
    }

    /// Clean room answer 461, 2. 393822 is "Increases your mastery by ${$s1*$mas}.1%." with 2 points. The specializations
    /// are Guardian, Balance and one that the druid does not have.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn the_mastery_factor_is_the_one_of_the_active_specialization() {
        const DRUID: i32 = 11;
        let mut sim = SimState::default();
        sim.player.class_index = DRUID;
        // Not a value of the token.
        sim.player.stats.mastery_rating = 5_000;
        for (specialization, text, want) in [
            (3, "by ${$s1*$mas}.1%", "by 1.4%"),
            (1, "by ${$s1*$mas}.1%", "by 1.5%"),
            (1, "by ${$s1*$mastery}.1%", "by 1.5%"),
            (1, "by ${$mas1*$s1}.1%", "by 1.5%"),
            (1, "by ${$774mas*$s1}.1%", "by 1.5%"),
            (1, "$mas or $mastery or $mas1", "0 or 0tery or 01"),
            (9, "by ${$s1*$mas}.1%", "by 0.0%"),
        ] {
            sim.player.active_spec_index = specialization;
            assert_eq!(
                resolve_text(&sim, 393822, text),
                want,
                "{specialization} {text}"
            );
        }
        sim.player.active_spec_index = 3;
        assert_eq!(
            super::resolve_spell_description(&sim, 393822),
            "Increases your mastery by 1.4%."
        );
    }

    /// A decision of this project: the letters of a token without data mean nothing to a player.
    #[test]
    fn a_token_that_the_simulator_cannot_read_is_not_in_the_text() {
        /// Not a spell of a client.
        const UNKNOWN: u32 = 4_000_001;
        let sim = SimState::default();
        for (text, want) in [
            ("Deals $s1 damage for $d.", "Deals damage for ."),
            ("Blasts within $A2 yds for $s2.", "Blasts within yds for ."),
            ("Hits all within $a1 yards now.", "Hits all now."),
            ("Restores ${$m2/5*18} mana over $d.", "Restores mana over ."),
            ("once every ${$procrppm}.1 sec.", "once every sec."),
            ("$203018procrppm times", "times"),
            ("Heals $<none>% and $/1000;s1 sec.", "Heals % and sec."),
            ("$s1 damage", "damage"),
            ("Speed by $ec1s1 and $ec2s1%.", "Speed by and %."),
            ("Deals  $s1 damage by $s1", "Deals  damage by"),
        ] {
            assert_eq!(resolve_text(&sim, UNKNOWN, text), want, "{text}");
        }
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_audit61_values_render() {
        // The amount of 5242 is 21 up to level 12 and grows by 0.3 for each level up to 21.
        let mut sim = SimState::default();
        sim.player.level = 0;
        assert_eq!(
            resolve_text(&sim, 19742, "restoring $s1 mana every $t1 seconds for $d.",),
            "restoring 12 mana every 5 seconds for 1 |4hour:hrs;."
        );
        assert_eq!(
            resolve_text(&sim, 467, "causing $w1 damage. Lasts $d."),
            "causing 3 damage. Lasts 10 min."
        );
        assert_eq!(
            resolve_text(&sim, 5242, "members within $a1 yards by $s1. Lasts $d."),
            "members within 20 yards by 21. Lasts 3 min."
        );
        for (level, text) in [(10, "by 21."), (21, "by 23."), (60, "by 23.")] {
            sim.player.level = level;
            assert_eq!(resolve_text(&sim, 5242, "by $s1."), text, "{level}");
        }
    }

    // 6673 grows from level 1 to 11: 9 + 0.3 x 10 = 12. 6192 grows from level 22: 33.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_audit62_values_render_at_level_20() {
        let mut sim = SimState::default();
        sim.player.level = 20;
        let cases = [
            (6673, "by $s1. Lasts $d.", "by 12. Lasts 3 min."),
            (6192, "by $w1.", "by 33."),
            (1075, "causing $w1. Lasts $d.", "causing 9. Lasts 10 min."),
            (
                19852,
                "restoring $s1 every $t1 sec for $d.",
                "restoring 24 every 5 sec for 1 |4hour:hrs;.",
            ),
            (21564, "by $s1 for $d.", "by 70 for 1 |4hour:hrs;."),
            (14819, "by $s1 for $d.", "by 33 for 1 |4hour:hrs;."),
            (19835, "by $s1 for $d.", "by 40 for 1 |4hour:hrs;."),
        ];
        for (id, text, want) in cases {
            assert_eq!(resolve_text(&sim, id, text), want);
        }
    }

    /// VERIFIED (answer 362, c): 33 + 0.3 x 9 = 35.7 is 35 for `$s` and 36 for `$w`.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn an_aura_amount_is_rounded_and_a_spell_amount_is_cut() {
        let mut sim = SimState::default();
        sim.player.level = 31;
        assert_eq!(resolve_text(&sim, 6192, "by $s1."), "by 35.");
        assert_eq!(resolve_text(&sim, 6192, "by $w1."), "by 36.");
    }

    /// VERIFIED (answer 362, c): `$w` has only the amounts of the server, and `$s` never has them.
    #[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
    #[test]
    fn a_supplied_aura_has_the_amounts_of_the_server() {
        let spell = if cfg!(feature = "client-wowforever") {
            6192
        } else {
            498
        };
        let sim = SimState::default();
        let calculated = super::resolve_text(&Reader::new(&sim), spell, "$s1");
        for (points, want) in [(&[-35.7][..], "36"), (&[34.5][..], "35"), (&[][..], "0")] {
            let reader = Reader {
                aura: Some(ShownAura {
                    points: Some(points),
                    ..own_aura(spell)
                }),
                ..Reader::new(&sim)
            };
            assert_eq!(super::resolve_text(&reader, spell, "$w1"), want);
            assert_eq!(super::resolve_text(&reader, spell, "$s1"), calculated);
        }
    }

    /// VERIFIED (answer 366, c): a period is of its own effect only, and one that is not there is the default.
    /// A radius above the effects is the first one, `$a` and `$A` are the same, and no radius is 0.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists",
        feature = "client-wowforever"
    ))]
    #[test]
    fn a_period_and_a_radius_are_of_their_effect() {
        let cases: &[(u32, &str, &str)] = match ACTIVE {
            ClientProfile::Mists => &[
                (135862, "every $t2 sec", "every 5 sec"),
                (133507, "$a1 yards", "0 yards"),
                (136220, "$A1 yards", "5 yards"),
            ],
            // 12323 has one effect, and 408120 a radius of 43.5.
            ClientProfile::WowForever => &[
                (12323, "$a2 yards", "10 yards"),
                (408120, "$a1 yards", "43 yards"),
            ],
            _ => &[
                (136219, "every $t1 sec", "every 5.2 sec"),
                (135862, "every $t2 sec", "every 5.2 sec"),
                (133507, "$a1 yards", "0 yards"),
                (122, "$A2 yards", "12 yards"),
            ],
        };
        for (spell, text, want) in cases {
            assert_eq!(
                &resolve_text(&SimState::default(), *spell, text),
                want,
                "{spell} {text}"
            );
        }
    }

    // Literal yardage in a template must survive untouched; only an
    // unresolved `$aN` token omits its own ` within $aN yards` span.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_literal_yardage_preserved_radius_token_omits() {
        let sim = SimState::default();
        assert_eq!(
            resolve_text(
                &sim,
                28431,
                "Charges an enemy and causes poison damage to all within 10 yards of the target.",
            ),
            "Charges an enemy and causes poison damage to all within 10 yards of the target."
        );
        assert_eq!(
            resolve_text(&sim, 410176, "Charge to a target within 13 yards and bash.",),
            "Charge to a target within 13 yards and bash."
        );
        assert_eq!(
            resolve_text(&sim, 77, "Blasts all enemies within $a1 yards."),
            "Blasts all enemies."
        );
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_modeled_values_still_render() {
        let mut sim = SimState::default();
        sim.player.level = 1;
        sim.player.stats.intellect = 100.0;
        assert_eq!(
            resolve_text(&sim, 133, "Fire $s1 over $d."),
            "Fire 56 to 65 over 4 sec."
        );
        assert_eq!(
            resolve_text(&sim, 1243, "Stamina by $s1 for $d."),
            "Stamina by 4 for 1 |4hour:hrs;."
        );
        assert_eq!(
            resolve_text(&sim, 19742, "Restores ${$s1*2} mana."),
            "Restores 24 mana."
        );
    }

    /// VERIFIED on Mists (answer 323, D), INFERRED on Forever.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn a_factor_changes_the_value_of_a_variable() {
        let sim = SimState::default();
        for (spell, part) in [
            (11165, "Frost Nova spell by 4 sec."),
            // `$/10;12536s1`: the amount of another spell.
            (11213, "next damage spell by 100%."),
            // 1500 with `/1000`.
            (13741, "Gouge ability by 1.5 sec."),
        ] {
            let text = resolve_spell_description(&sim, spell);
            assert!(text.contains(part), "{spell}: {text}");
        }
        for (text, shown) in [
            ("${$/1000;13741s1*2} sec", "3 sec"),
            ("$/1000;13741s1 sec", "1 sec"),
            ("$*2;20500s1 rage", "200 rage"),
            ("$/2;133d", "2 sec"),
        ] {
            assert_eq!(resolve_text(&sim, 133, text), shown, "{text}");
        }
    }

    #[test]
    fn marked_amounts_of_the_generated_texts_are_formatted() {
        let sim = SimState::default();
        // Wrath does not have this CVar.
        let health = if cfg!(feature = "client-wrath") {
            "14000"
        } else {
            sim.cvars.set_temporary("breakUpLargeNumbers", "1");
            "14,000"
        };
        // PTR shows both limits only with a setting (VERIFIED, answer 360, c).
        let mana = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
            "320"
        } else {
            "280 to 360"
        };
        let text = "Restores ${14000} health and ${280:360} mana, 1500 times, by ${5/2}.1%.";
        assert_eq!(
            resolve_text(&sim, 0, text),
            format!("Restores {health} health and {mana} mana, 1500 times, by 2.5%.")
        );
    }

    /// Answer 366, f: `$pl` and a branch that is not shown do not change the number.
    #[test]
    fn a_plural_uses_the_last_number_that_was_written() {
        let mut sim = SimState::default();
        sim.player.level = 20;
        for (text, want) in [
            ("$lhit:hits;", "hits"),
            ("${1} $lhit:hits; $Lis:are;", "1 hit is"),
            ("${2} $pl $l hit : hits ;", "2 20 hits"),
            ("${1} for $pl $104316lhit:hits;", "1 for 20 hit"),
            ("${0.6}.1 $lhit:hits;", "0.6 hit"),
            ("${1}$?s4000001[ and ${5}][] $lhit:hits;", "1 hit"),
        ] {
            assert_eq!(resolve_text(&sim, 0, text), want, "{text}");
        }
    }

    /// Answer 366, f: a time and a radius do not change the number, but an amount does.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ))]
    #[test]
    fn a_plural_ignores_a_time_and_a_radius() {
        let sim = SimState::default();
        let ((radius, yards), (spell, amount)) = if cfg!(feature = "client-mists") {
            ((136220, 5), (58875, 60))
        } else {
            ((105421, 10), (105421, 20))
        };
        let shown = |text: String| resolve_text(&sim, 0, &text);
        assert_eq!(
            shown(format!("${{1}} in ${radius}A1 yd $lhit:hits;")),
            format!("1 in {yards} yd hit")
        );
        assert_eq!(
            shown(format!("${{1}} by ${spell}s1 $lhit:hits;")),
            format!("1 by {amount} hits")
        );
    }

    /// Answer 366, b: the client of the profile does not have the spell of the token.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ))]
    #[test]
    fn a_spell_that_the_client_does_not_have_is_the_current_spell() {
        let sim = SimState::default();
        let (missing, current, want) = if cfg!(feature = "client-mists") {
            (185099, 58875, "60 and 120")
        } else {
            (213363, 105421, "20 and 40")
        };
        let text = format!("${missing}s1 and ${{${missing}s1*2}}");
        assert_eq!(resolve_text(&sim, current, &text), want);
    }

    /// Texts of 22842, 135288 and 65420 of Mists. The raw text has `$` in front of a function.
    #[test]
    fn an_expression_has_functions() {
        let mut sim = SimState::default();
        sim.player.stats.stamina = 200.0;
        sim.player.stats.agility = 50.0;
        sim.player.level = 25;
        sim.cvars.set_temporary("breakUpLargeNumbers", "0");
        for (expression, text) in [
            ("$max(1,$STA*2.5)*2", "1000"),
            ("$AGI-max(-1,min(3,4))", "47"),
            ("clamp(25,30,80)+$clamp(90,30,80)", "110"),
            ("$FLOOR($COND($GT($pl,15),$pl-15,0)*0.6616)+4", "10"),
            ("cond(gt(1,1),5,ceil(6.5))", "7"),
        ] {
            assert_eq!(
                resolve_text(&sim, 0, &format!("${{{expression}}} a.")),
                format!("{text} a."),
                "{expression}"
            );
        }
        for wrong in ["(1,2)", "max(1)", "floor(1,2)", "max(1,2", "max"] {
            assert!(evaluate_number_expression(wrong).is_none(), "{wrong}");
        }
    }

    #[cfg(any(feature = "client-mists", feature = "client-wowforever"))]
    #[test]
    fn a_spell_has_the_text_of_the_client_and_not_the_retail_text() {
        let sim = SimState::default();
        let texts: &[(u32, &str)] = if cfg!(feature = "client-mists") {
            &[
                (53600, "the physical damage you take by 30% for 3 sec"),
                (104316, "Summons 4 Wild Imps from"),
                (111400, "Lasts until cancelled."),
                (51485, "pulses every 5 sec"),
                (102359, "Roots your target in place for 20 sec"),
            ]
        } else {
            &[
                (12323, "within 10 yds"),
                (
                    8042,
                    "from being cast for 2 sec.  Causes a high amount of threat.",
                ),
                (120, "The first 4 targets hit by this cone are slowed"),
            ]
        };
        for (spell, part) in texts {
            let text = resolve_spell_description(&sim, *spell);
            assert!(text.contains(part), "{spell}: {text}");
        }
    }

    #[test]
    fn a_value_of_the_player_is_not_a_variable_of_a_spell() {
        let sim = SimState::default();
        for (token, letter) in [
            ("s1", Some('s')),
            ("390578s2", Some('s')),
            ("M1", Some('M')),
            ("t1", Some('t')),
            ("signw1", Some(SIGNED_AURA_AMOUNT)),
            ("168534bc1", Some(BONUS_COEFFICIENT)),
            ("22568c+", Some(POWER_COST)),
            ("MHP", None),
            ("AP", None),
        ] {
            assert_eq!(
                text_values::variable_letter(&Reader::new(&sim), token),
                letter,
                "{token}"
            );
        }
    }

    /// VERIFIED (answer 355, 4d and 4e): the texts of a link and of the aura of another unit.
    #[cfg(feature = "client-wowforever")]
    #[test]
    fn a_link_and_the_aura_of_another_unit_have_no_spell_power() {
        let mut sim = SimState::default();
        sim.player.level = 1;
        sim.player.stats.intellect = 100.0;
        assert!(link_text(&sim, 133).contains("14 to 22 Fire damage"));
        assert!(resolve_spell_description(&sim, 133).contains("56 to 65 Fire damage"));
        // 5 or 25 in each of 6 ticks.
        assert!(link_text(&sim, 589).contains("causes 30 Shadow"));
        assert!(resolve_spell_description(&sim, 589).contains("causes 150 Shadow"));
        let foreign = ShownAura {
            caster: "target",
            ..own_aura(589)
        };
        assert!(resolve_aura_description(&sim, foreign).starts_with("5 Shadow damage every 3"));
        assert!(
            resolve_aura_description(&sim, own_aura(589)).starts_with("25 Shadow damage every 3")
        );
    }

    /// VERIFIED (answer 360, d1): the bonus of these rows is in every text on Retail and PTR.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn a_link_keeps_the_bonus_that_needs_no_modifiers() {
        let sim = SimState::default();
        assert_eq!(
            link_text(&sim, 31935),
            resolve_spell_description(&sim, 31935)
        );
    }

    /// VERIFIED (answer 360, c): a maximum that is not whole goes up, then the average is cut.
    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    #[test]
    fn a_setting_selects_both_limits_or_their_average() {
        let sim = SimState::default();
        for (value, text) in [("0", "320"), ("1", "280 to 360")] {
            sim.cvars.set_temporary("tooltipPointsShowMinAndMax", value);
            assert_eq!(resolve_text(&sim, 0, "${280:360}"), text);
        }
    }

    /// VERIFIED (answers 360, b and 361). Lava Lash (60103) has the defense type 2 and the damage over
    /// time of 426593 has none, so that one can use the ranged value.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn a_spell_for_the_off_hand_uses_its_attack_power() {
        use crate::lua_api::state::EffectiveAttackPower;
        let amount = |sim: &SimState, spell_id| {
            effect_amount(&Reader::new(sim), spell_id, 1, 's').expect("amount")
        };
        let mut sim = SimState::default();
        let unit = crate::player_power::unit_attack_power(&sim.player);
        assert!((amount(&sim, 60103) - (unit / 2.0).round() * 3.222_68).abs() < 0.01);
        assert!((amount(&sim, 426593) - unit * 1.58).abs() < 0.01);
        sim.player.effective_attack_power = Some(EffectiveAttackPower {
            main_hand: 1_000.0,
            off_hand: 700.0,
            ranged: 900.0,
            base: 0.0,
            base_ranged: 0.0,
        });
        assert!((amount(&sim, 60103) - 700.0 * 3.222_68).abs() < 0.01);
        assert!((amount(&sim, 426593) - 900.0 * 1.58).abs() < 0.01);
    }

    // 498 and 205708 have the amounts -20 and -50.
    #[cfg(feature = "retail-12-1-5")]
    #[test]
    fn aura_amounts_keep_the_sign_only_in_two_forms() {
        let sim = SimState::default();
        for (text, want) in [
            ("by $w1%", "by 20%"),
            ("by $signw1%", "by -20%"),
            ("by $W1%", "by -20.0%"),
            ("by ${$w1*2}%", "by 40%"),
            ("by ${$signw1*2}%", "by -40%"),
            ("by ${$W1*2}%", "by -40%"),
            ("by $205708w1%", "by 50%"),
        ] {
            assert_eq!(resolve_text(&sim, 498, text), want);
        }
    }

    #[test]
    fn standalone_aura_conditional_keeps_two_branch_meaning() {
        let mut sim = paladin();
        let text = "Buff.$?a555[while active][while inactive]";
        assert_eq!(resolve_text(&sim, 19750, text), "Buff.while inactive");
        sim.player.buffs.push(aura(555));
        assert_eq!(resolve_text(&sim, 19750, text), "Buff.while active");
    }
}
