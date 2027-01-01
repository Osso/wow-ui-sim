//! Authored Wrath attributes of the seeded quests.

use crate::c_api::c_quest_log::details::QuestDetails;

use super::{QuestLogEntry, QuestRewardItem, QuestRewardValues, WrathQuestRow};
use std::collections::HashMap;

fn reward(item_id: u32, name: &str, icon: &str, count: i32) -> QuestRewardItem {
    QuestRewardItem {
        name: name.into(),
        texture: format!("Interface\\Icons\\{icon}"),
        count,
        quality: 1,
        is_usable: true,
        item_id: Some(item_id),
    }
}

fn zoned(zone: &str, map_area: i32) -> WrathQuestRow {
    WrathQuestRow {
        zone: Some(zone.into()),
        map_area: Some((map_area, 0)),
        ..WrathQuestRow::default()
    }
}

fn set_group_quest(entry: &mut QuestLogEntry) {
    entry.wrath = zoned("Dun Morogh", 27);
    entry.wrath.tag = Some("Group".into());
    entry.wrath.is_shareable = true;
    entry.reward_choices = vec![
        reward(2589, "Linen Cloth", "INV_Fabric_Linen_01", 5),
        reward(858, "Lesser Healing Potion", "INV_Potion_50", 2),
    ];
}

pub(super) fn reward_values() -> HashMap<i32, QuestRewardValues> {
    let money = QuestRewardValues {
        money: 1_500,
        ..Default::default()
    };
    HashMap::from([(80001, money)])
}

pub(super) fn details() -> HashMap<i32, QuestDetails> {
    let group = QuestDetails {
        suggested_group_size: 3,
        ..Default::default()
    };
    HashMap::from([(80000, group)])
}

/// Authored Wrath scenario for the four seeded quests. The area IDs are INFERRED.
pub(super) fn with_wrath_attributes(mut entries: Vec<QuestLogEntry>) -> Vec<QuestLogEntry> {
    for entry in &mut entries {
        match entry.quest_id {
            80000 => set_group_quest(entry),
            80001 => {
                entry.wrath = zoned("Elwynn Forest", 30);
                entry.wrath.is_shareable = true;
            }
            90001 => entry.wrath = zoned("The Storm Peaks", 495),
            90101 => {
                entry.wrath = zoned("The Storm Peaks", 495);
                entry.wrath.is_daily = true;
            }
            _ => {}
        }
    }
    entries
}
