//! Camelot 70707 form candidates from SkillLineAbility, SpellEffect,
//! SpellShapeshiftForm, SpellLevels and SpellMisc. See forever-class-stances.md.
use super::ShapeshiftForm;

struct Stance {
    name: &'static str,
    icon: u32,
    ranks: &'static [(i32, u32)],
}

const fn stance(name: &'static str, icon: u32, ranks: &'static [(i32, u32)]) -> Stance {
    Stance { name, icon, ranks }
}

const WARRIOR: &[Stance] = &[
    stance("Battle Stance", 132349, &[(1, 2457)]),
    stance("Defensive Stance", 132341, &[(10, 71)]),
    stance("Berserker Stance", 132275, &[(30, 2458)]),
];
const PALADIN: &[Stance] = &[
    stance(
        "Devotion Aura",
        135893,
        &[
            (1, 465),
            (10, 10290),
            (20, 643),
            (30, 10291),
            (40, 1032),
            (50, 10292),
            (60, 10293),
        ],
    ),
    stance(
        "Retribution Aura",
        135873,
        &[
            (16, 7294),
            (26, 10298),
            (36, 10299),
            (46, 10300),
            (56, 10301),
        ],
    ),
    stance("Concentration Aura", 135933, &[(22, 19746)]),
    stance("Shadow Resistance Aura", 136192, &[(28, 19876)]),
    stance("Frost Resistance Aura", 135865, &[(32, 19888)]),
    stance("Fire Resistance Aura", 135824, &[(36, 19891)]),
];
const ROGUE: &[Stance] = &[stance(
    "Stealth",
    132320,
    &[(1, 1784), (20, 1785), (40, 1786), (60, 1787)],
)];
const DRUID: &[Stance] = &[
    stance("Bear Form", 132276, &[(10, 5487), (40, 9634)]),
    stance("Aquatic Form", 132112, &[(16, 1066)]),
    stance("Cat Form", 132115, &[(20, 768)]),
    stance("Travel Form", 132144, &[(30, 783)]),
];

pub(super) fn forms_for_character(class_id: i32, level: i32) -> Vec<ShapeshiftForm> {
    let forms = match class_id {
        1 => WARRIOR,
        2 => PALADIN,
        4 => ROGUE,
        11 => DRUID,
        _ => &[],
    };
    forms
        .iter()
        .filter_map(|form| learned_form(form, level))
        .collect()
}

pub(crate) fn spell_name(spell_id: u32) -> Option<&'static str> {
    [WARRIOR, PALADIN, ROGUE, DRUID]
        .into_iter()
        .flatten()
        .find(|form| form.ranks.iter().any(|&(_, id)| id == spell_id))
        .map(|form| rank_name(form, spell_id))
}

fn rank_name(form: &Stance, spell_id: u32) -> &'static str {
    if spell_id == 9634 {
        "Dire Bear Form"
    } else {
        form.name
    }
}

fn learned_form(form: &Stance, level: i32) -> Option<ShapeshiftForm> {
    let &(_, spell_id) = form.ranks.iter().rfind(|(minimum, _)| level >= *minimum)?;
    Some(ShapeshiftForm {
        name: rank_name(form, spell_id).to_string(),
        texture: form.icon.to_string(),
        spell_id,
        is_active: false,
        is_castable: true,
    })
}
