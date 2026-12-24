//! Battlegrounds of the `BattlemasterList` and `BattlemasterListXMap` tables, by ID.

use super::catalog::BattlegroundInfo;

struct BattlegroundRow {
    id: u32,
    map_id: u32,
    name: &'static str,
    game_type: &'static str,
    levels: (i32, i32),
    max_players: u32,
    icon: u32,
}

const fn row(
    (id, map_id): (u32, u32),
    (name, game_type): (&'static str, &'static str),
    levels: (i32, i32),
    max_players: u32,
    icon: u32,
) -> BattlegroundRow {
    BattlegroundRow {
        id,
        map_id,
        name,
        game_type,
        levels,
        max_players,
        icon,
    }
}

/// Retail 12.1.5.70783 and PTR 12.1.7.70493 (equal tables): the rows with flag 16. INFERRED
/// meaning: listed as a battleground. It leaves out brawls, rated, test and training rows.
#[cfg(feature = "retail-12-0-0")]
const ROWS: &[BattlegroundRow] = &[
    row(
        (1, 30),
        ("Alterac Valley", "Epic Battleground"),
        (20, 90),
        40,
        136324,
    ),
    row(
        (7, 566),
        ("Eye of the Storm", "Domination"),
        (20, 90),
        15,
        525912,
    ),
    row(
        (30, 628),
        ("Isle of Conquest", "Epic Battleground"),
        (20, 90),
        40,
        311222,
    ),
    row(
        (108, 726),
        ("Twin Peaks", "Capture the Flag"),
        (30, 90),
        10,
        525913,
    ),
    row(
        (120, 761),
        ("The Battle for Gilneas", "Domination"),
        (20, 90),
        10,
        460871,
    ),
    row(
        (699, 998),
        ("Temple of Kotmogu", "Power Orbs"),
        (40, 90),
        10,
        791651,
    ),
    row(
        (708, 727),
        ("Silvershard Mines", "Payload"),
        (30, 90),
        10,
        791650,
    ),
    row(
        (894, 1803),
        ("Seething Shore", "Resource Race"),
        (40, 90),
        10,
        1864730,
    ),
    row(
        (1014, 2106),
        ("Warsong Gulch", "Capture the Flag"),
        (10, 90),
        10,
        136365,
    ),
    row(
        (1017, 2118),
        ("Battle for Wintergrasp", "Epic Battleground"),
        (20, 90),
        40,
        136324,
    ),
    row(
        (1018, 2107),
        ("Arathi Basin", "Domination"),
        (10, 90),
        15,
        136322,
    ),
    row(
        (1020, 1191),
        ("Ashran", "Epic Battleground"),
        (20, 90),
        40,
        1398842,
    ),
    row(
        (1037, 2245),
        ("Deepwind Gorge", "Domination"),
        (40, 90),
        15,
        875925,
    ),
    row(
        (1110, 2656),
        ("Deephaul Ravine", "Payload"),
        (80, 90),
        10,
        6031736,
    ),
    row(
        (1141, 2799),
        ("Slayer's Rise", "Epic Battleground"),
        (90, 90),
        40,
        7507136,
    ),
];

/// Forever 1.60.1.70707: the battlegrounds whose map is in its `Map` table.
#[cfg(feature = "client-wowforever")]
const ROWS: &[BattlegroundRow] = &[
    row((1, 30), ("Alterac Valley", ""), (51, 60), 40, 0),
    row((2, 489), ("Warsong Gulch", ""), (10, 60), 10, 0),
    row((3, 529), ("Arathi Basin", ""), (20, 60), 15, 0),
    row(
        (1157, 2997),
        ("Darkspear Islands", ""),
        (30, 60),
        15,
        462827,
    ),
];

pub(super) fn shipped_battlegrounds() -> Vec<BattlegroundInfo> {
    ROWS.iter()
        .map(|row| BattlegroundInfo {
            name: row.name.into(),
            icon: Some(row.icon),
            game_type: row.game_type.into(),
            max_players: row.max_players,
            battleground_id: Some(row.id),
            map_id: Some(row.map_id),
            level_range: Some(row.levels),
            can_enter: true,
            ..Default::default()
        })
        .collect()
}
