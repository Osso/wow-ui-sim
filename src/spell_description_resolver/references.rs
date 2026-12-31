//! The names behind `$@` and their texts (clean room answer 376).

use super::amount_text::client_string;
use super::text_values::replace_values;
use super::unread_tokens::Failures;
use super::{Reader, ShownAura, aura_text, conditions, parse_number_prefix, spell_description};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::globals::real::modifier_keys::holds_a_modifier;
use crate::lua_api::state::SimState;
use crate::spell_lookup::{get_spell_icon, get_spell_name, spell_exists};

/// VERIFIED: a text below this number of other texts is empty.
const MAX_DEPTH: u32 = 50;
/// The largest number that selects a text of `$@switch`.
const MAX_CHOICE: i64 = 16;
/// The icon of a spell without one.
const NO_ICON: u32 = 136_243;

#[derive(Clone, Copy)]
enum Name {
    SpellDesc,
    SpellAura,
    SpellTooltip,
    SpellName,
    SpellIcon,
    AuraCaster,
    Switch,
    Rank,
    RankSwitch,
    ExpandKey,
    LootSpec,
    Class,
    ClassSpec,
    VersatilityDamage,
    Currency,
    /// A value that the simulator does not have (LATER): 0, as for a row that the player does not have.
    Zero,
    /// A text that the simulator does not have (LATER), in front of an ID.
    NothingWithId,
    /// A text that is empty, or that the simulator does not have (LATER).
    Nothing,
    /// The client has the name, but the token fails.
    Fails,
    /// A value that the simulator does not have (LATER); the text leaves the token out.
    Missing,
}

const NAMES: [(&str, Name); 24] = [
    ("spelldesc", Name::SpellDesc),
    ("spellaura", Name::SpellAura),
    ("spelltooltip", Name::SpellTooltip),
    ("spellname", Name::SpellName),
    ("spellicon", Name::SpellIcon),
    ("auracaster", Name::AuraCaster),
    ("switch", Name::Switch),
    ("rank", Name::Rank),
    ("rankswitch", Name::RankSwitch),
    ("expandkey", Name::ExpandKey),
    ("lootspec", Name::LootSpec),
    ("class", Name::Class),
    ("classspec", Name::ClassSpec),
    ("versadmg", Name::VersatilityDamage),
    // LATER: the simulator has no value for the damage reduction.
    ("versadmgred", Name::Missing),
    ("currency", Name::Currency),
    ("adataelem", Name::Zero),
    ("cdataelem", Name::Zero),
    ("traitentryrank", Name::Zero),
    ("garrbuilding", Name::NothingWithId),
    ("garrabdesc", Name::NothingWithId),
    ("languages", Name::Nothing),
    ("runecarveability", Name::Nothing),
    ("null", Name::Nothing),
];

/// VERIFIED: the longest name of the client at the start, in lower case. The rest of the letters is text.
fn name_at_start(text: &str) -> Option<(Name, usize)> {
    NAMES
        .iter()
        .filter(|(name, _)| text.starts_with(name))
        .filter_map(|(name, kind)| Some((of_client(name, *kind)?, name.len())))
        .max_by_key(|(_, length)| *length)
}

/// INFERRED for Wrath, Era and Anniversary: as Mists.
fn of_client(name: &str, kind: Name) -> Option<Name> {
    let is_modern = ACTIVE.uses_retail_model() || ACTIVE == ClientProfile::WowForever;
    match name {
        "expandkey" => matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever),
        "garrbuilding" | "runecarveability" => is_modern,
        "languages" if !is_modern => return Some(Name::Fails),
        "garrabdesc" if !is_modern => return Some(Name::Nothing),
        _ => true,
    }
    .then_some(kind)
}

/// Whether `name...` behind `$@`, a token without a text here, has none in the client too.
pub(super) fn fails_in_client(text: &str) -> bool {
    !matches!(name_at_start(text), Some((Name::Missing, _)))
}

/// The text of `@name...`, the part behind a `$`, and its length. None: the token has no text.
pub(super) fn read(reader: &Reader, spell_id: u32, token: &str) -> Option<(String, usize)> {
    let text = token.strip_prefix('@')?;
    let (name, name_length) = name_at_start(text)?;
    let behind = &text[name_length..];
    let (id, digits) = parse_number_prefix(behind);
    let id = id.unwrap_or(0);
    let (text, length) = match name {
        Name::Fails | Name::Missing => return None,
        Name::Switch => switch(reader, spell_id, behind),
        Name::RankSwitch => choose(reader, spell_id, reader.rank.into(), behind),
        Name::ExpandKey => expandable_text(reader, spell_id, behind)?,
        Name::SpellDesc | Name::SpellAura => {
            let (rank, length) = rank_argument(&behind[digits..]);
            let is_aura = matches!(name, Name::SpellAura);
            let text = target_text(reader, spell_id, id, rank, is_aura);
            (text, digits + length)
        }
        Name::SpellTooltip => {
            request_tooltip(reader, spell_id, id);
            (String::new(), digits)
        }
        Name::SpellName => (white_name(id), digits),
        Name::SpellIcon => (icon(reader, id), digits),
        Name::Currency => (currency(reader, id), digits),
        Name::Zero => ("0".to_owned(), digits),
        Name::NothingWithId => (String::new(), digits),
        _ => (player_text(reader, name), 0),
    };
    Some((text, 1 + name_length + length))
}

/// The names without an argument.
fn player_text(reader: &Reader, name: Name) -> String {
    let player = &reader.player;
    let specialization_name = |found: Option<&crate::specializations::SpecInfo>| {
        found.map_or("", |spec| spec.name).to_owned()
    };
    match name {
        Name::AuraCaster => reader.aura.map_or("", |aura| aura.caster_name).to_owned(),
        Name::Rank => reader.rank.to_string(),
        Name::Class => {
            let place = usize::try_from(player.class_index - 1).ok();
            place
                .and_then(|place| CLASS_LABELS.get(place))
                .map_or("", |name| *name)
                .to_owned()
        }
        Name::ClassSpec => specialization_name(conditions::active_specialization(reader)),
        Name::LootSpec => specialization_name(conditions::loot_specialization(reader)),
        Name::VersatilityDamage => {
            let percent = format!("{:.2}", player.stats.versatility_pct());
            // VERIFIED (answer 378, a) on Retail, PTR, Mists and Forever: only Retail removes the zeros at the end.
            if ACTIVE != ClientProfile::Retail {
                return percent;
            }
            percent
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_owned()
        }
        _ => String::new(),
    }
}

/// The text of another spell, with the amounts of that spell. VERIFIED: the direct reference to the current spell is
/// empty. `$@spelldesc` has no aura, and `$@spellaura` the aura of the other spell. VERIFIED (answer 383, d): a failure
/// in the other text is not one of this text. A gap of the simulator there is one of this text too.
fn target_text(reader: &Reader, current: u32, target: u32, rank: u32, is_aura: bool) -> String {
    if target == current || reader.depth >= MAX_DEPTH {
        return String::new();
    }
    let failures = Failures::default();
    let inner = Reader {
        depth: reader.depth + 1,
        rank,
        aura: is_aura.then(|| aura_of(reader, target)).flatten(),
        mount_capability: reader.mount_capability.filter(|_| is_aura),
        failures: Some(&failures),
        ..*reader
    };
    let text = if is_aura {
        aura_text(&inner, target)
    } else {
        spell_description(&inner, target)
    };
    if failures.simulator.get()
        && let Some(outer) = reader.failures
    {
        outer.simulator.set(true);
    }
    text.unwrap_or_default()
}

/// The aura on the player, from the caster of the aura that is shown.
fn aura_of<'a>(reader: &Reader<'a>, spell_id: u32) -> Option<ShownAura<'a>> {
    let sim = reader.sim;
    let shown = reader.aura;
    let mut auras = sim.player.buffs.iter();
    let aura = auras.find(|aura| {
        aura.spell_id as u32 == spell_id
            && shown.is_none_or(|shown| shown.caster == aura.source_unit)
    })?;
    let input = sim.aura_tooltip_inputs.get(&aura.aura_instance_id);
    let own_name = if aura.source_unit == "player" {
        sim.player.name.as_str()
    } else {
        ""
    };
    Some(ShownAura {
        spell_id,
        caster: &aura.source_unit,
        caster_name: shown.map_or(own_name, |shown| shown.caster_name),
        points: input.and_then(|input| input.points.as_deref()),
    })
}

/// The N of `[N]` behind the ID, 1 without it, and the length.
fn rank_argument(text: &str) -> (u32, usize) {
    let number = text.strip_prefix('[').map(parse_number_prefix);
    match number {
        Some((Some(rank), digits)) if text[1 + digits..].starts_with(']') => (rank, digits + 2),
        _ => (1, 0),
    }
}

/// The spell tooltip adds the tooltip of the other spell behind the description.
fn request_tooltip(reader: &Reader, current: u32, target: u32) {
    if let Some(added) = reader.added_tooltips
        && target != current
        && spell_exists(target)
    {
        added.borrow_mut().push(target);
    }
}

fn white_name(spell_id: u32) -> String {
    get_spell_name(spell_id).map_or_else(String::new, |name| format!("|cffffffff{name}|r"))
}

fn icon(reader: &Reader, spell_id: u32) -> String {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let spell_id = crate::c_api::c_spell::effective_player_spell(reader, spell_id);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let _ = reader;
    format!("|T{}:24|t", get_spell_icon(spell_id).unwrap_or(NO_ICON))
}

/// The amount that the player has, not grouped; 0 for an unknown currency.
fn currency(reader: &Reader, id: u32) -> String {
    let record = reader.currency_info.get(&(id as i32));
    let quantity = record.map_or(0, |record| record.quantity);
    // LATER: Retail and PTR divide too, but the simulator does not have the flag there.
    #[cfg(feature = "client-wowforever")]
    let quantity =
        if crate::lua_api::globals::currency_data::forever_scales_currency_rewards(id as i32) {
            quantity / 100
        } else {
            quantity
        };
    quantity.to_string()
}

/// `<value>[a][b]...`. VERIFIED: the value is a text, read as a whole number of C. Without `<` only the name goes
/// away, and without `>` the rest of the text.
fn switch(reader: &Reader, spell_id: u32, text: &str) -> (String, usize) {
    if !text.starts_with('<') {
        return (String::new(), 0);
    }
    let Some(end) = closed_length(text, '<', '>') else {
        return (String::new(), text.len());
    };
    let number = c_integer(&replace_values(reader, spell_id, &text[1..end - 1]));
    let (chosen, length) = choose(reader, spell_id, number, &text[end..]);
    (chosen, end + length)
}

/// The text of the touching brackets that `number` selects, from 1. VERIFIED: any other number leaves the brackets in
/// the text, a number above the last bracket gives nothing, and a bracket without its end takes the rest of the text.
fn choose(reader: &Reader, spell_id: u32, number: i64, text: &str) -> (String, usize) {
    if !text.starts_with('[') || !(1..=MAX_CHOICE).contains(&number) {
        return (String::new(), 0);
    }
    let Some((texts, length)) = touching_texts(text) else {
        return (String::new(), text.len());
    };
    let chosen = texts.get(number as usize - 1);
    let chosen = chosen.map(|text| replace_values(reader, spell_id, text));
    (chosen.unwrap_or_default(), length)
}

/// `[expanded][normal]`: the first text while the key of EXPANDTOOLTIP is held, else the second one and the hint.
/// LATER: the setting that always shows the first text; its name is UNKNOWN.
fn expandable_text(reader: &Reader, spell_id: u32, text: &str) -> Option<(String, usize)> {
    let (texts, length) = touching_texts(text)?;
    let expanded = texts.first()?;
    let binding = expand_binding(reader.sim);
    if holds_a_modifier(reader.sim.modifier_keys, binding) {
        return Some((replace_values(reader, spell_id, expanded), length));
    }
    let normal = texts.get(1);
    let normal = normal.map(|text| replace_values(reader, spell_id, text));
    Some((normal.unwrap_or_default() + &expand_hint(binding), length))
}

fn expand_binding(sim: &SimState) -> &str {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    return sim
        .modified_clicks
        .get("EXPANDTOOLTIP")
        .map_or("NONE", String::as_str);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        let _ = sim;
        "NONE"
    }
}

/// VERIFIED (answer 382): Forever adds a hint. INFERRED: `TOOLTIP_EXPAND_HINT` at the place of the token, and none
/// without a key.
fn expand_hint(binding: &str) -> String {
    let key = match binding {
        "SHIFT" => "SHIFT_KEY_TEXT",
        "CTRL" => "CTRL_KEY_TEXT",
        "ALT" => "ALT_KEY_TEXT",
        _ => return String::new(),
    };
    if ACTIVE != ClientProfile::WowForever {
        return String::new();
    }
    client_string("TOOLTIP_EXPAND_HINT").replacen("%s", client_string(key), 1)
}

/// The texts of `[a][b[c]] rest` and the length of their brackets. None: a bracket has no end.
fn touching_texts(text: &str) -> Option<(Vec<&str>, usize)> {
    let mut texts = Vec::new();
    let mut length = 0;
    while text[length..].starts_with('[') {
        let end = length + closed_length(&text[length..], '[', ']')?;
        texts.push(&text[length + 1..end - 1]);
        length = end;
    }
    Some((texts, length))
}

/// The length of `[a[b]c]` at the start of `[a[b]c] rest`.
pub(super) fn closed_length(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth = 0;
    let end = text.find(|letter: char| {
        if letter == open {
            depth += 1;
        } else if letter == close {
            depth -= 1;
        }
        depth == 0
    })?;
    Some(end + close.len_utf8())
}

/// `strtol` with the base 10, or 16 behind `0x`: the digits at the start, 0 without one.
fn c_integer(text: &str) -> i64 {
    let text = text.trim_start();
    let unsigned = text.trim_start_matches(['+', '-']);
    let sign = if text.starts_with('-') { -1 } else { 1 };
    let hexadecimal = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"));
    let (digits, base) = hexadecimal.map_or((unsigned, 10), |digits| (digits, 16));
    let end = digits.find(|letter: char| !letter.is_digit(base));
    let digits = &digits[..end.unwrap_or(digits.len())];
    sign * i64::from_str_radix(digits, base).unwrap_or(0)
}

#[cfg(test)]
mod tests;
