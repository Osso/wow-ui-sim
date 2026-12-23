use super::*;

/// Seed the `SimState.achievements` table with a handful of the
/// commonly-referenced retail achievement ids. Unknown ids are
/// treated as invalid by `IsValidAchievement`.
pub(in crate::lua_api::state) fn default_achievements() -> HashMap<i32, AchievementInfo> {
    #[cfg(feature = "client-wowforever")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        return forever_challenge_records();
    }
    #[cfg(feature = "client-wrath")]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return crate::lua_api::globals::real::wrath_achievements::CATALOG.records();
    }
    extend_retail_achievements(classic_seed_achievements())
}

fn classic_seed_achievements() -> HashMap<i32, AchievementInfo> {
    [
        achievement_level_ten(),
        achievement_level_twenty(),
        achievement_level_thirty(),
        achievement_level_forty(),
        achievement_level_fifty(),
        achievement_level_sixty(),
        achievement_explore_elwynn_forest(),
        achievement_explore_eastern_kingdoms(),
        achievement_veteran_of_the_alliance(),
    ]
    .into_iter()
    .map(|a| (a.achievement_id, a))
    .collect()
}

#[cfg(not(feature = "client-retail"))]
fn extend_retail_achievements(
    records: HashMap<i32, AchievementInfo>,
) -> HashMap<i32, AchievementInfo> {
    records
}

#[cfg(feature = "client-retail")]
fn extend_retail_achievements(
    mut records: HashMap<i32, AchievementInfo>,
) -> HashMap<i32, AchievementInfo> {
    for &(id, name, description, points, flags, icon) in
        sim_data_profile::achievement_summary_retail::SUMMARY_ROWS
    {
        records.insert(
            id,
            AchievementInfo {
                achievement_id: id,
                name: name.into(),
                description: description.into(),
                points,
                flags,
                icon: icon as _,
                reward_text: String::new(),
                is_guild: false,
                is_statistic: false,
                reward_item_id: None,
            },
        );
    }
    seed_retail_statistics(&mut records);
    records
}

#[cfg(feature = "client-retail")]
fn seed_retail_statistics(records: &mut HashMap<i32, AchievementInfo>) {
    // Data: 70783 Achievement rows (statistics-scenario.provenance.json).
    for (id, title, description) in [
        (98, "Quests completed", "Quests completed"),
        (14897, "Item slots equipped with Uncommon items", ""),
        (14898, "Item slots equipped with Rare items", ""),
        (14899, "Item slots equipped with Epic items", ""),
        (14900, "Item slots equipped with Legendary items", ""),
        (14901, "Item slots equipped with Heirloom items", ""),
    ] {
        records.insert(
            id,
            AchievementInfo {
                achievement_id: id,
                name: title.into(),
                description: description.into(),
                points: 0,
                flags: 1,
                icon: 136243,
                reward_text: String::new(),
                is_guild: false,
                is_statistic: true,
                reward_item_id: None,
            },
        );
    }
}

#[cfg(feature = "client-wowforever")]
fn forever_challenge_records() -> HashMap<i32, AchievementInfo> {
    use sim_data_profile::achievement_catalog_wowforever::CHALLENGES;
    CHALLENGES
        .iter()
        .map(|row| {
            (
                row.id,
                AchievementInfo {
                    achievement_id: row.id,
                    name: row.name.into(),
                    points: row.points,
                    description: row.description.into(),
                    flags: row.flags,
                    icon: row.icon as _,
                    reward_text: row.reward.into(),
                    is_guild: false,
                    is_statistic: false,
                    reward_item_id: None,
                },
            )
        })
        .collect()
}

fn achievement_level_ten() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 6,
        name: "Level 10".into(),
        points: 10,
        description: "Reach Level 10.".into(),
        flags: 0,
        icon: 236562,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_level_twenty() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 7,
        name: "Level 20".into(),
        points: 10,
        description: "Reach Level 20.".into(),
        flags: 0,
        icon: 236563,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_level_thirty() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 8,
        name: "Level 30".into(),
        points: 10,
        description: "Reach Level 30.".into(),
        flags: 0,
        icon: 236563,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_level_forty() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 9,
        name: "Level 40".into(),
        points: 10,
        description: "Reach Level 40.".into(),
        flags: 0,
        icon: 236565,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_level_fifty() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 10,
        name: "Level 50".into(),
        points: 10,
        description: "Reach Level 50.".into(),
        flags: 0,
        icon: 236565,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_level_sixty() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 11,
        name: "Level 60".into(),
        points: 10,
        description: "Reach Level 60.".into(),
        flags: 0,
        icon: 236567,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_explore_eastern_kingdoms() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 42,
        name: "Explore Eastern Kingdoms".into(),
        points: 30,
        description: "Explore Eastern Kingdoms, revealing the covered areas of the world map."
            .into(),
        flags: 0,
        icon: 236541,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_explore_elwynn_forest() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 776,
        name: "Explore Elwynn Forest".into(),
        points: 10,
        description: "Explore Elwynn Forest, revealing the covered areas of the world map.".into(),
        flags: 0,
        icon: 236809,
        reward_text: String::new(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: None,
    }
}

fn achievement_veteran_of_the_alliance() -> AchievementInfo {
    AchievementInfo {
        achievement_id: 558,
        name: "Veteran of the Alliance".into(),
        points: 25,
        description: "Earn 100 honorable kills in a single battleground.".into(),
        flags: 0,
        icon: 236412,
        reward_text: "Tabard reward".into(),
        is_guild: false,
        is_statistic: false,
        reward_item_id: Some(43155),
    }
}

// Seed the `SimState.area_pois` table with one permanent and one
// time-limited POI so tests can exercise both the nil and the
// number return paths of `GetAreaPOISecondsLeft`.
