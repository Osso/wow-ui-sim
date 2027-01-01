//! Example lists for the Wrath character pane: skills, reputation, currency, companions.
//!
//! VERIFIED from client build 3.4.3.53788: item, spell, creature and icon identities, and
//! skill descriptions. The amounts and standings are scenario values.

use super::skills::{header, professions, skill};
use super::*;
use crate::c_api::c_pvp::outdoor_wait_state::WINTERGRASP;
use crate::lua_api::globals::real::legacy_skills::Skill;
use crate::lua_api::globals::real::macro_getters::ACCOUNT_SLOTS;
use crate::lua_api::globals::real::wrath_currency::{
    ARENA_CURRENCY, CurrencyCategory, CurrencyToken, HONOR_CURRENCY,
};
use crate::lua_api::globals::real::wrath_legacy_state::CompanionMetadata;

const WEAPON_HELP: &str = "Higher weapon skill increases your chance to hit.";

/// Standing ID, first and last value of its bar.
const NEUTRAL: (i32, i64, i64) = (4, 0, 3000);
const FRIENDLY: (i32, i64, i64) = (5, 3000, 9000);
const HONORED: (i32, i64, i64) = (6, 9000, 21000);
const REVERED: (i32, i64, i64) = (7, 21000, 42000);
const EXALTED: (i32, i64, i64) = (8, 42000, 42999);

type Faction = (u32, &'static str, (i32, i64, i64), i64);

const ALLIANCE: &[Faction] = &[
    (69, "Darnassus", HONORED, 12_350),
    (930, "Exodar", HONORED, 10_100),
    (54, "Gnomeregan Exiles", HONORED, 14_800),
    (47, "Ironforge", REVERED, 24_600),
    (72, "Stormwind", EXALTED, 42_120),
];
const HORDE: &[Faction] = &[
    (530, "Darkspear Trolls", HONORED, 12_350),
    (76, "Orgrimmar", EXALTED, 42_120),
    (911, "Silvermoon City", HONORED, 10_100),
    (81, "Thunder Bluff", HONORED, 14_800),
    (68, "Undercity", REVERED, 24_600),
];
const OUTLAND: &[Faction] = &[
    (942, "Cenarion Expedition", REVERED, 27_450),
    (989, "Keepers of Time", FRIENDLY, 6_200),
    (935, "The Sha'tar", HONORED, 9_900),
];
const CLASSIC: &[Faction] = &[
    (529, "Argent Dawn", FRIENDLY, 5_100),
    (21, "Booty Bay", NEUTRAL, 1_250),
];

/// Spell, creature and icon.
type Companion = (u32, u32, &'static str);

/// Mount ID of the shared mount model.
const MOUNTS: &[(i32, Companion)] = &[
    (6, (458, 284, "Ability_Mount_RidingHorse")),
    (91, (23227, 14559, "Ability_Mount_RidingHorse")),
    (107, (23338, 14602, "Ability_Mount_BlackPanther")),
    (183, (40192, 18545, "INV_Misc_SummerFest_BrazierOrange")),
];
/// Species ID of the shared pet model.
const CRITTERS: &[(i32, Companion)] = &[
    (39, (4055, 2671, "INV_Crate_01")),
    (40, (10673, 7385, "INV_Box_PetCarrier_01")),
];

impl SimState {
    pub(super) fn seed_wrath_character_lists(&mut self) {
        self.wrath_legacy.skills = wrath_skills(self.player.level);
        self.factions = wrath_factions(self.player.is_horde());
        self.wrath_currency.categories = wrath_currencies();
        self.seed_wrath_points();
        self.seed_wrath_companions();
        self.macros = wrath_macros();
        self.seed_wintergrasp_battle();
    }

    /// A battle starts two and a half hours after the last one; the character logs in between two.
    fn seed_wintergrasp_battle(&mut self) {
        let next = Some(90 * 60);
        self.outdoor_pvp_world_state
            .set_wait(WINTERGRASP, next)
            .expect("Wintergrasp has an outdoor battle");
    }

    /// The list rows of the points read these amounts.
    fn seed_wrath_points(&mut self) {
        for (currency_id, name, quantity) in [
            (ARENA_CURRENCY as i32, "Arena Points", 250),
            (HONOR_CURRENCY as i32, "Honor Points", 1840),
        ] {
            let record = self.currency_info.entry(currency_id).or_default();
            record.currency_id = currency_id;
            record.name = name.into();
            record.quantity = quantity;
        }
    }

    fn seed_wrath_companions(&mut self) {
        let legacy = &mut self.wrath_legacy;
        for &(mount_id, companion) in MOUNTS {
            legacy.eligible_mounts.insert(mount_id);
            let name = (self.world.mounts.iter())
                .find(|mount| mount.mount_id as i32 == mount_id)
                .map(|mount| mount.name.clone());
            let row = companion_metadata(companion, name);
            legacy.companion_metadata.insert(companion.0, row);
        }
        for &(species_id, companion) in CRITTERS {
            legacy.eligible_critters.insert(species_id);
            legacy.critter_spells.insert(species_id, companion.0);
            let name = (self.world.pets.iter())
                .find(|pet| pet.species_id as i32 == species_id)
                .map(|pet| pet.name.clone());
            let row = companion_metadata(companion, name);
            legacy.companion_metadata.insert(companion.0, row);
        }
    }
}

fn wrath_macros() -> Vec<MacroInfo> {
    let entry = |name: &str, icon: &str, body: &str| MacroInfo {
        name: name.into(),
        icon: format!("Interface\\Icons\\{icon}"),
        body: body.into(),
        ..MacroInfo::default()
    };
    let mut macros = vec![
        entry("Raid Beacon", "INV_Misc_QuestionMark", "/rw Stack on star"),
        entry("Ready", "Ability_Warrior_BattleShout", "/readycheck"),
    ];
    macros.resize_with(ACCOUNT_SLOTS, MacroInfo::default);
    macros.push(entry(
        "Crusader",
        "Spell_Holy_CrusaderAura",
        "/cast Crusader Aura",
    ));
    macros
}

fn companion_metadata(companion: Companion, name: Option<String>) -> CompanionMetadata {
    let (_, creature_id, icon) = companion;
    CompanionMetadata {
        creature_id,
        name,
        icon_path: Some(format!("Interface\\Icons\\{icon}")),
        active: false,
    }
}

fn wrath_skills(level: i32) -> Vec<Skill> {
    let cap = level * 5;
    let others = [
        header("Weapon Skills"),
        skill(
            "Defense",
            cap,
            cap,
            "Higher defense makes you harder to hit.",
        ),
        skill("Maces", cap - 12, cap, WEAPON_HELP),
        skill("Swords", cap - 4, cap, WEAPON_HELP),
        skill("Two-Handed Maces", cap, cap, WEAPON_HELP),
        skill("Unarmed", cap / 2, cap, WEAPON_HELP),
        header("Armor Proficiencies"),
        skill("Cloth", 1, 1, "Allows the wearing of cloth armor."),
        header("Languages"),
        skill("Language: Common", 300, 300, ""),
    ];
    professions().chain(others).collect()
}

/// INFERRED: the header has a faction record without reputation, thus neutral with 0 of 3000.
fn faction_header(faction_id: u32, name: &str, is_child: bool) -> FactionEntry {
    let (standing, bottom, top) = NEUTRAL;
    FactionEntry {
        faction_id,
        name: name.into(),
        standing,
        bottom,
        top,
        can_toggle_at_war: true,
        is_header: true,
        is_child,
        ..FactionEntry::default()
    }
}

fn faction_rows(rows: &'static [Faction], is_child: bool) -> impl Iterator<Item = FactionEntry> {
    let entry =
        move |&(faction_id, name, (standing, bottom, top), earned): &Faction| FactionEntry {
            faction_id,
            name: name.into(),
            standing,
            bottom,
            top,
            earned,
            has_rep: true,
            can_toggle_at_war: standing <= NEUTRAL.0,
            is_child,
            ..FactionEntry::default()
        };
    rows.iter().map(entry)
}

fn wrath_factions(is_horde: bool) -> Vec<FactionEntry> {
    let (side_id, side, side_rows) = if is_horde {
        (67, "Horde", HORDE)
    } else {
        (469, "Alliance", ALLIANCE)
    };
    let mut factions = vec![faction_header(980, "The Burning Crusade", false)];
    factions.extend(faction_rows(OUTLAND, false));
    factions.push(faction_header(1118, "Classic", false));
    factions.push(faction_header(side_id, side, true));
    factions.extend(faction_rows(side_rows, true));
    factions.extend(faction_rows(CLASSIC, false));
    factions
}

fn wrath_currencies() -> Vec<CurrencyCategory> {
    let token = |item_id: i32, name: &str, icon: &str, count: i32, kind: i32| CurrencyToken {
        name: name.into(),
        count,
        extra_currency_type: kind,
        icon: format!("Interface\\Icons\\{icon}"),
        item_id: Some(item_id),
        watched: false,
    };
    let category = |name: &str, currencies: Vec<CurrencyToken>| CurrencyCategory {
        name: name.into(),
        expanded: true,
        currencies,
    };
    vec![
        category(
            "Dungeon and Raid",
            vec![
                token(29434, "Badge of Justice", "Spell_Holy_ChampionsBond", 34, 0),
                token(
                    40752,
                    "Emblem of Heroism",
                    "Spell_Holy_ProclaimChampion",
                    12,
                    0,
                ),
            ],
        ),
        category(
            "Player vs. Player",
            vec![
                token(43307, "Arena Points", "Spell_Holy_ChampionsBond", 0, 1),
                token(43308, "Honor Points", "Spell_Holy_ChampionsBond", 0, 2),
                token(
                    20560,
                    "Alterac Valley Mark of Honor",
                    "INV_Jewelry_Necklace_21",
                    9,
                    0,
                ),
                token(
                    20558,
                    "Warsong Gulch Mark of Honor",
                    "INV_Misc_Rune_07",
                    6,
                    0,
                ),
            ],
        ),
    ]
}
