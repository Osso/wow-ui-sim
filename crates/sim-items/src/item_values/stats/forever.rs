//! The sentences of Forever for the stats after the attributes, for example "Equip: +6 Attack Power.". INFERRED from the
//! `TOOLTIP_ITEM_STAT_` strings, which only Forever has, and from the Forever tooltips of Wowhead (2027-01-01).

use super::ItemStat;
use super::names::{global_name, name};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_values::{Tone, ValueLine};
use crate::spell_description_resolver::amount_text::filled;

const IS_FOREVER: bool = matches!(ACTIVE, ClientProfile::WowForever);
const BONUS_ARMOR: u8 = 50;
const ALL_RESISTANCES: u8 = 124;
const HEALING: u8 = 41;
const SPELL_DAMAGE: u8 = 42;
const SPELL_POWER: u8 = 45;

/// Stat type, the rating for 1%, and the name of the sentence. VERIFIED: `CombatRatings` of build 1.60.1.70707 has
/// these numbers at all levels.
const RATINGS: [(u8, f64, &str); 7] = [
    (13, 12.0, "DODGE_PCT"),
    (14, 15.0, "PARRY_PCT"),
    (15, 5.0, "BLOCK_CHANCE"),
    (31, 10.0, "HIT_PERCENT"),
    (32, 14.0, "CRIT_PERCENT"),
    (36, 10.0, "HASTE_PCT"),
    (37, 10.0, "EXPERTISE_PCT"),
];

/// The rating for 1% of the stat with this global string. Forever shows such a stat in percent.
pub(crate) fn rating_per_percent(stat_name: &str) -> Option<f64> {
    let mut ratings = RATINGS.iter().filter(|_| IS_FOREVER);
    let found = ratings.find(|(kind, ..)| global_name(*kind).as_deref() == Some(stat_name));
    found.map(|&(_, rating, _)| rating)
}

pub(super) fn is_equip_sentence(kind: u8) -> bool {
    IS_FOREVER && !matches!(kind, BONUS_ARMOR | ALL_RESISTANCES) && sentence_name(kind).is_some()
}

/// "+10 Armor" and "+6 to All Resistances" stand with the attributes.
pub(super) fn white_line(stat: ItemStat) -> Option<ValueLine> {
    let is_white = IS_FOREVER && matches!(stat.kind, BONUS_ARMOR | ALL_RESISTANCES);
    is_white.then(|| sentence(stat).map(ValueLine::from))?
}

/// The stats are in the order of the client.
pub(super) fn equip_sentences(stats: &[ItemStat]) -> Vec<ValueLine> {
    let is_spell = |stat: &&ItemStat| matches!(stat.kind, HEALING | SPELL_DAMAGE | SPELL_POWER);
    let first_spell = stats.iter().find(is_spell).map(|stat| stat.kind);
    let text = |stat: &ItemStat| match is_spell(&stat) {
        true if Some(stat.kind) == first_spell => Some(spell_sentence(stats)),
        true => None,
        false => sentence(*stat),
    };
    let green = |left: String| ValueLine {
        tone: Tone::Green,
        ..left.into()
    };
    stats.iter().filter_map(text).map(green).collect()
}

/// Healing and damage have one sentence, and spell power counts for both (VERIFIED, answer 661, 11).
fn spell_sentence(stats: &[ItemStat]) -> String {
    let of = |wanted| {
        let amounts = stats.iter().filter(|stat| stat.kind == wanted);
        amounts.map(|stat| stat.amount).sum::<i32>()
    };
    let (healing, damage) = (
        of(HEALING) + of(SPELL_POWER),
        of(SPELL_DAMAGE) + of(SPELL_POWER),
    );
    if healing == damage {
        return changed("SPELL_POWER", healing);
    }
    if healing == 0 {
        return changed("SPELL_DAMAGE", damage);
    }
    if damage == 0 {
        return changed("SPELL_HEALING", healing);
    }
    let name = format!(
        "TOOLTIP_ITEM_STAT_SPELL_HEALING_{}_DAMAGE_{}",
        direction(healing),
        direction(damage)
    );
    let [healing, damage] = [healing, damage].map(|amount| amount.unsigned_abs().to_string());
    filled(&name, &[&healing, &damage])
}

fn sentence(stat: ItemStat) -> Option<String> {
    if let Some((_, rating, name)) = RATINGS.iter().find(|(kind, ..)| *kind == stat.kind) {
        let percent = format!("{:.1}", f64::from(stat.amount.unsigned_abs()) / rating);
        let name = format!("TOOLTIP_ITEM_STAT_{name}_{}", direction(stat.amount));
        return Some(filled(&name, &[&percent]));
    }
    Some(changed(&sentence_name(stat.kind)?, stat.amount))
}

fn changed(name: &str, amount: i32) -> String {
    let name = format!("TOOLTIP_ITEM_STAT_{name}_{}", direction(amount));
    filled(&name, &[&amount.unsigned_abs().to_string()])
}

fn direction(amount: i32) -> &'static str {
    if amount < 0 { "DECREASE" } else { "INCREASE" }
}

/// The part of the global string between `TOOLTIP_ITEM_STAT_` and the direction.
fn sentence_name(kind: u8) -> Option<String> {
    let fixed = match kind {
        12 => "DEFENSE",
        38 => "ATTACK_POWER",
        39 => "RANGED_ATTACK_POWER",
        HEALING => "SPELL_HEALING",
        SPELL_DAMAGE => "SPELL_DAMAGE",
        43 => "MANA_REGEN",
        44 => "ARMOR_PENETRATION",
        SPELL_POWER => "SPELL_POWER",
        46 => "HEALTH_REGEN",
        47 => "SPELL_PENETRATION",
        48 => "BLOCK_VALUE",
        BONUS_ARMOR => "ARMOR",
        83 => "WEAPON_DAMAGE",
        97 => "SKILL_DUAL_WIELDING",
        104 => "SKILL_THROWN_WEAPONS",
        84..=140 => return Some(name_of_forever_type(kind, name(kind)?)),
        _ => {
            let rating = RATINGS.iter().find(|(rating, ..)| *rating == kind);
            return rating.map(|(.., name)| (*name).into());
        }
    };
    Some(fixed.into())
}

fn name_of_forever_type(kind: u8, name: &str) -> String {
    match kind {
        84..=89 => name.replace("_DONE", ""),
        90..=118 => format!("SKILL_{}", name.replace("TWOHANDED", "TWO-HANDED")),
        125..=132 => name.replace("ATTACK_POWER", "AP"),
        133..=140 => name.replace("SPELL_DAMAGE", "SD"),
        _ => name.into(),
    }
}
