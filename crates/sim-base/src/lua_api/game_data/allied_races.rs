use crate::lua_api::state::{AlliedRaceInfo, AlliedRaceRacialAbility};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Canonical allied-race directory consumed by `C_AlliedRaces.GetRaceInfoByID`.
///
/// VERIFIED (`AlliedRace` table, 12.1.5.70783): race, display and achievement IDs, crest,
/// background and banner color. Dark Iron has the Earthen background since 11.0.7. INFERRED:
/// the achievement list is the two unlock columns without 0 and repeats.
/// `race_file_string` is the token the consumer joins onto `RACE_INFO_`.
/// Only Retail and PTR have the table. VERIFIED: WoW Forever 1.60.1.70707 and Mists 5.5.4.70268 do
/// not have it. INFERRED for Era, Anniversary and Wrath.
pub fn default_allied_races() -> HashMap<i64, AlliedRaceInfo> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return HashMap::new();
    }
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

#[derive(Deserialize)]
struct RacialAbilityData {
    abilities: HashMap<i64, Vec<AlliedRaceRacialAbility>>,
}

/// Rows of `ChrRaceRacialAbility`, from `tools/gen_allied_race_abilities.py`.
///
/// INFERRED: the window shows the long description. `AlliedRaceRacialAbility`, the table of this
/// window up to 8.0.1, has that text and no short one.
fn racial_abilities(race_id: i64) -> Vec<AlliedRaceRacialAbility> {
    static DATA: OnceLock<RacialAbilityData> = OnceLock::new();
    let data = DATA.get_or_init(|| {
        serde_json::from_str(include_str!(
            "../../../../../data/blizzard/allied-races/racial-abilities.json"
        ))
        .expect("valid allied race abilities")
    });
    data.abilities[&race_id].clone()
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
        racial_abilities: racial_abilities(30),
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
        racial_abilities: racial_abilities(34),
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
        racial_abilities: racial_abilities(29),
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
        racial_abilities: racial_abilities(37),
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
        racial_abilities: racial_abilities(35),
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
        racial_abilities: racial_abilities(31),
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
        racial_abilities: racial_abilities(28),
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
        racial_abilities: racial_abilities(27),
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
        racial_abilities: racial_abilities(36),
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
        racial_abilities: racial_abilities(race_id),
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
        racial_abilities: racial_abilities(32),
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
        racial_abilities: racial_abilities(race_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_client_with_the_table_has_allied_races() {
        let expected = if crate::client_profile::ACTIVE.uses_retail_model() {
            14
        } else {
            0
        };
        assert_eq!(default_allied_races().len(), expected);
    }
}
