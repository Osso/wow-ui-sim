//! Passive spells that no spellbook lists, by tools/gen_passive_auras.py.
//! Client build 12.1.7.70493, https://wago.tools/db2
//! SkillLine sha256 883c81f20df80caf97c49264b6c80370a2049eaad5ff5f3de744ecaa2c79fb45
//! SkillLineAbility sha256 731d27032ed8ec2499e6b35d5d66a142d72cad05db480d90bf720a379b0607c7
//! SkillRaceClassInfo sha256 781d29d5ad3d8225493705a17f9a8a31b62c585fc166abb7534879507e3ae584
//! SpellLevels sha256 992f8c7f29ad16cbcb809e4482b574c083c5e52dee05422aec7e7b4683fc35f4
//! SpellMisc sha256 a9a55aceff253cfbe064587ec7117d5902213e92b4911a9e85e4870542485a59

/// `(class ID, spell ID)`, sorted.
pub static CLASS_PASSIVES: &[(u32, u32)] = &[
    (1, 137047),
    (2, 137026),
    (3, 137014),
    (4, 137034),
    (5, 137030),
    (6, 137005),
    (7, 137038),
    (8, 137018),
    (9, 137042),
    (10, 137022),
    (11, 137009),
    (12, 197130),
    (12, 212611),
    (13, 353167),
    (15, 9125),
    (15, 1249564),
    (15, 1249571),
    (15, 1249573),
    (15, 1319315),
    (15, 1320539),
    (15, 1320540),
];
