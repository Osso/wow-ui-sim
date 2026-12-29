use crate::lua_api::state::{AlliedRaceInfo, AlliedRaceRacialAbility};
use std::collections::HashMap;

/// Canonical allied-race directory consumed by `C_AlliedRaces.GetRaceInfoByID`.
///
/// VERIFIED (`AlliedRace` table, 12.1.5.70783): race, display and achievement IDs, crest,
/// background and banner color. Dark Iron has the Earthen background since 11.0.7. INFERRED:
/// the achievement list is the two unlock columns without 0 and repeats. UNKNOWN: the source
/// of the racial abilities; those of Kul Tiran and Haranir are the racial spells of the client tables.
/// `race_file_string` is the token the consumer joins onto `RACE_INFO_`.
pub fn default_allied_races() -> HashMap<i64, AlliedRaceInfo> {
    canonical_allied_race_seeds()
        .into_iter()
        .map(|info| (info.race_id, info))
        .collect()
}

fn canonical_allied_race_seeds() -> Vec<AlliedRaceInfo> {
    vec![
        allied_race_lightforged_draenei(),
        allied_race_dark_iron_dwarf(),
        allied_race_void_elf(),
        allied_race_mechagnome(),
        allied_race_vulpera(),
        allied_race_zandalari_troll(),
        allied_race_highmountain_tauren(),
        allied_race_nightborne(),
        allied_race_maghar_orc(),
        allied_race_earthen_dwarf(84),
        allied_race_earthen_dwarf(85),
        allied_race_kul_tiran(),
        allied_race_haranir(86),
        allied_race_haranir(91),
    ]
}

/// `AlliedRace.BannerColor` without its alpha byte.
fn rgb(color: u32) -> (f64, f64, f64) {
    let channel = |shift: u32| f64::from(color >> shift & 0xff) / 255.0;
    (channel(16), channel(8), channel(0))
}

fn allied_race_lightforged_draenei() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 30,
        male_model_id: 82_729,
        female_model_id: 82_730,
        achievement_ids: vec![9],
        male_name: "Lightforged Draenei".to_string(),
        female_name: "Lightforged Draenei".to_string(),
        description: "Veterans of the Army of the Light.".to_string(),
        race_file_string: "lightforgeddraenei".to_string(),
        crest_atlas: "alliedrace-crest-lightforge".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-lightforge".to_string(),
        banner_color: rgb(0xff_f6bb),
        racial_abilities: lightforged_draenei_abilities(),
    }
}

fn allied_race_dark_iron_dwarf() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 34,
        male_model_id: 87_992,
        female_model_id: 87_993,
        achievement_ids: vec![9],
        male_name: "Dark Iron Dwarf".to_string(),
        female_name: "Dark Iron Dwarf".to_string(),
        description: "Fire-forged dwarves of Blackrock.".to_string(),
        race_file_string: "darkirondwarf".to_string(),
        crest_atlas: "alliedrace-crest-darkirondwarf".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-earthen".to_string(),
        banner_color: rgb(0xff_8b00),
        racial_abilities: dark_iron_dwarf_abilities(),
    }
}

fn allied_race_void_elf() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 29,
        male_model_id: 82_736,
        female_model_id: 82_735,
        achievement_ids: vec![9],
        male_name: "Void Elf".to_string(),
        female_name: "Void Elf".to_string(),
        description: "Ren'dorei shaped by the Void.".to_string(),
        race_file_string: "voidelf".to_string(),
        crest_atlas: "alliedrace-crest-voidelf".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-voidelf".to_string(),
        banner_color: rgb(0x7f_02b5),
        racial_abilities: void_elf_abilities(),
    }
}

fn allied_race_mechagnome() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 37,
        male_model_id: 94_370,
        female_model_id: 94_371,
        achievement_ids: vec![9],
        male_name: "Mechagnome".to_string(),
        female_name: "Mechagnome".to_string(),
        description: "Tinkerers enhanced with machinery.".to_string(),
        race_file_string: "mechagnome".to_string(),
        crest_atlas: "alliedrace-crest-mechagnome".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-mechagnome".to_string(),
        banner_color: rgb(0xab_8737),
        racial_abilities: mechagnome_abilities(),
    }
}

fn allied_race_vulpera() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 35,
        male_model_id: 94_257,
        female_model_id: 94_256,
        achievement_ids: vec![9],
        male_name: "Vulpera".to_string(),
        female_name: "Vulpera".to_string(),
        description: "Resourceful nomads of Vol'dun.".to_string(),
        race_file_string: "vulpera".to_string(),
        crest_atlas: "alliedrace-crest-vulpera".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-vulpera".to_string(),
        banner_color: rgb(0x6f_3d3a),
        racial_abilities: vulpera_abilities(),
    }
}

fn allied_race_zandalari_troll() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 31,
        male_model_id: 89_631,
        female_model_id: 89_632,
        achievement_ids: vec![9],
        male_name: "Zandalari Troll".to_string(),
        female_name: "Zandalari Troll".to_string(),
        description: "Ancient kings of troll empires.".to_string(),
        race_file_string: "zandalaritroll".to_string(),
        crest_atlas: "alliedrace-crest-zandalari".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-zandalari".to_string(),
        banner_color: rgb(0xed_be26),
        racial_abilities: zandalari_troll_abilities(),
    }
}

fn allied_race_highmountain_tauren() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 28,
        male_model_id: 82_733,
        female_model_id: 82_731,
        achievement_ids: vec![9],
        male_name: "Highmountain Tauren".to_string(),
        female_name: "Highmountain Tauren".to_string(),
        description: "Descendants of Huln Highmountain.".to_string(),
        race_file_string: "highmountaintauren".to_string(),
        crest_atlas: "alliedrace-crest-highmountain".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-highmountain"
            .to_string(),
        banner_color: rgb(0xd5_0000),
        racial_abilities: highmountain_tauren_abilities(),
    }
}

fn allied_race_nightborne() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 27,
        male_model_id: 82_708,
        female_model_id: 82_709,
        achievement_ids: vec![9],
        male_name: "Nightborne".to_string(),
        female_name: "Nightborne".to_string(),
        description: "Arcwine-fueled children of Suramar.".to_string(),
        race_file_string: "nightborne".to_string(),
        crest_atlas: "alliedrace-crest-nightborne".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-nightborne".to_string(),
        banner_color: rgb(0xc4_8aff),
        racial_abilities: nightborne_abilities(),
    }
}

fn allied_race_maghar_orc() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 36,
        male_model_id: 86_343,
        female_model_id: 86_342,
        achievement_ids: vec![9],
        male_name: "Mag'har Orc".to_string(),
        female_name: "Mag'har Orc".to_string(),
        description: "Uncorrupted clans from alternate Draenor.".to_string(),
        race_file_string: "magharorc".to_string(),
        crest_atlas: "alliedrace-crest-magharorc".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-magharorc".to_string(),
        banner_color: rgb(0x94_2c30),
        racial_abilities: maghar_orc_abilities(),
    }
}

fn allied_race_earthen_dwarf(race_id: i64) -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id,
        male_model_id: 121_634,
        female_model_id: 121_635,
        achievement_ids: vec![40_899],
        male_name: "Earthen".to_string(),
        female_name: "Earthen".to_string(),
        description: "Titan-forged explorers of the deep places.".to_string(),
        race_file_string: "earthendwarf".to_string(),
        crest_atlas: "alliedrace-crest-earthen".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-earthen".to_string(),
        banner_color: rgb(0xe3_7600),
        racial_abilities: earthen_dwarf_abilities(),
    }
}

fn allied_race_kul_tiran() -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id: 32,
        male_model_id: 89_783,
        female_model_id: 89_784,
        achievement_ids: vec![9],
        male_name: "Kul Tiran".to_string(),
        female_name: "Kul Tiran".to_string(),
        description: "Seafarers of the Kul Tiran navy.".to_string(),
        race_file_string: "kultiran".to_string(),
        crest_atlas: "alliedrace-crest-kultiran".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-kultiran".to_string(),
        banner_color: rgb(0x00_a98d),
        racial_abilities: kul_tiran_abilities(),
    }
}

fn allied_race_haranir(race_id: i64) -> AlliedRaceInfo {
    AlliedRaceInfo {
        race_id,
        male_model_id: 139_102,
        female_model_id: 139_103,
        achievement_ids: vec![62_620],
        male_name: "Haranir".to_string(),
        female_name: "Haranir".to_string(),
        description: "Guardians of the goddess Aln'hara.".to_string(),
        race_file_string: "harronir".to_string(),
        crest_atlas: "alliedrace-crest-haranir".to_string(),
        model_background_atlas: "alliedrace-unlockingframe-modelbackground-haranir".to_string(),
        banner_color: rgb(0xff_4e47),
        racial_abilities: haranir_abilities(),
    }
}

fn lightforged_draenei_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Demonbane",
            "Increased experience from killing demons.",
            1_103_069,
        ),
        ability(
            "Light's Judgment",
            "Call down a strike of Holy energy on a target location.",
            1_500_852,
        ),
        ability(
            "Forge of Light",
            "Allows the use of a draenei forge to create or repair items.",
            1_500_853,
        ),
        ability(
            "Holy Resistance",
            "Reduces all incoming Holy damage taken.",
            1_500_854,
        ),
    ]
}

fn dark_iron_dwarf_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Dungeon Delver",
            "Increases your movement speed while in dungeons.",
            1_604_167,
        ),
        ability(
            "Forged in Flames",
            "Reduces damage taken from Physical attacks.",
            1_604_168,
        ),
        ability(
            "Fireblood",
            "Removes all poison, disease, curse, magic, and bleed effects.",
            1_604_166,
        ),
        ability(
            "Mole Machine",
            "Drill an underground tunnel to a Dark Iron meeting stone.",
            1_604_165,
        ),
    ]
}

fn void_elf_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Spatial Rift",
            "Open a rift in space to teleport to its location.",
            1_500_866,
        ),
        ability(
            "Chill of Night",
            "Reduces damage taken from Shadow attacks.",
            1_500_868,
        ),
        ability(
            "Preternatural Calm",
            "Casting time of all spells is reduced.",
            1_500_869,
        ),
        ability(
            "Entropic Embrace",
            "Your damage and healing have a chance to be empowered by the Void.",
            1_500_867,
        ),
    ]
}

fn mechagnome_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Combat Analysis",
            "Periodically analyze your enemies, increasing your damage and healing done to them.",
            3_528_286,
        ),
        ability(
            "Skeleton Pinkie",
            "Acts as a skeleton key, allowing you to open locks.",
            3_528_287,
        ),
        ability(
            "Hyper Organic Light Originator",
            "Reduces all incoming Holy damage taken.",
            3_528_288,
        ),
        ability(
            "Emergency Failsafe",
            "When you fall below 20% health, you are healed for a moderate amount.",
            3_528_289,
        ),
    ]
}

fn vulpera_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Bag of Tricks",
            "Pull out an interesting trinket and use it on yourself or an enemy.",
            3_528_303,
        ),
        ability(
            "Make Camp",
            "Make camp at your current location.",
            3_528_304,
        ),
        ability(
            "Nose for Trouble",
            "Damage taken is reduced when above 50% health.",
            3_528_305,
        ),
        ability(
            "Vulpera Cunning",
            "Your starting reputation with all Horde factions is increased.",
            3_528_306,
        ),
    ]
}

fn zandalari_troll_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Embrace of Pa'ku",
            "Pa'ku grants you increased critical strike chance.",
            2_192_734,
        ),
        ability(
            "City of Gold",
            "Increases gold gained from quest rewards.",
            2_192_730,
        ),
        ability(
            "Pterrordax Swoop",
            "Use a Pterrordax to swoop down and attack a target.",
            2_192_733,
        ),
        ability(
            "Regeneratin'",
            "Channel to recover health over time.",
            2_192_735,
        ),
    ]
}

fn highmountain_tauren_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Mountaineer",
            "Reduces all damage taken by a small amount.",
            1_500_859,
        ),
        ability(
            "Bull Rush",
            "Charge forward, knocking enemies down.",
            1_500_858,
        ),
        ability(
            "Pride of Ironhorn",
            "Mining skill is increased and you can mine faster.",
            1_500_860,
        ),
        ability(
            "Rugged Tenacity",
            "Reduces damage taken when below 50% health.",
            1_500_861,
        ),
    ]
}

fn nightborne_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Cantrips",
            "Conjure a Mana Pudding for yourself or your party.",
            1_500_862,
        ),
        ability(
            "Magical Affinity",
            "Increases all magical damage dealt by a small amount.",
            1_500_863,
        ),
        ability(
            "Arcane Pulse",
            "Release a pulse of arcane energy, damaging nearby enemies.",
            1_500_864,
        ),
        ability(
            "Ancient History",
            "Inscription skill is increased and you can mill herbs faster.",
            1_500_865,
        ),
    ]
}

fn maghar_orc_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability("Open Skies", "Mounted speed is increased.", 1_604_169),
        ability(
            "Ancestral Call",
            "Invoke the spirits of your ancestors, granting you a random bonus stat.",
            1_604_170,
        ),
        ability(
            "Sympathetic Vigor",
            "Your pets gain extra health.",
            1_604_171,
        ),
        ability(
            "Savage Blood",
            "Reduces the duration of incoming poisons, diseases, and curses.",
            1_604_172,
        ),
    ]
}

fn earthen_dwarf_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Azerite Surge",
            "Channel the residual energy of Azerite to deal damage to nearby enemies.",
            5_899_363,
        ),
        ability(
            "Ingest Mineral",
            "Eat a mineral to recover health over time.",
            5_899_364,
        ),
        ability(
            "Stoneskin",
            "Toughen your skin, reducing damage taken from physical attacks.",
            5_899_365,
        ),
        ability(
            "Hold Your Ground",
            "Reduces the effect of knockback effects.",
            5_899_366,
        ),
    ]
}

fn kul_tiran_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Haymaker",
            "Wind up, then deal Physical damage to your foe, stunning and knocking them back.",
            2_447_782,
        ),
        ability(
            "Brush It Off",
            "Increases Versatility by 1%. When you take damage, heal for 2% of that amount.",
            2_447_780,
        ),
        ability(
            "Child of the Sea",
            "Hold your breath for 50% longer and swim 10% faster.",
            2_447_781,
        ),
        ability(
            "Jack of All Trades",
            "Skill in all professions increased by 2.",
            2_447_783,
        ),
        ability(
            "Rime of the Ancient Mariner",
            "Reduces Frost and Nature damage taken by 1%.",
            2_447_784,
        ),
    ]
}

fn haranir_abilities() -> Vec<AlliedRaceRacialAbility> {
    vec![
        ability(
            "Thorn Bloom",
            "Command powerful thorns to assault enemies and heal allies within the target area.",
            7_491_039,
        ),
        ability(
            "Lash Out",
            "Increases critical strike damage by 1%. Increases critical strike healing by 1%.",
            7_491_035,
        ),
        ability(
            "One With Nature",
            "Increases Herbalism skill by 5 and increases Finesse by 10.",
            7_491_036,
        ),
        ability(
            "Subterranean Predator",
            "Experience gains from killing Aberrations, Beasts, and Elementals increased by 10%. Damage dealt to them increased by 1%.",
            7_491_038,
        ),
        ability(
            "Rootwalking",
            "Perform a ritualistic dance to teleport to the Cradle.",
            7_491_037,
        ),
    ]
}

fn ability(name: &str, description: &str, icon: i64) -> AlliedRaceRacialAbility {
    AlliedRaceRacialAbility {
        name: name.to_string(),
        description: description.to_string(),
        icon,
    }
}
