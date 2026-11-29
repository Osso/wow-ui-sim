//! Camelot 70707 Covenant 48 → Faction 2802, CurrencyTypes 3485.
//! Reward records come from RenownRewards.csv; names come from ItemSparse.csv
//! when the reward name is absent. Native rank/lock rules remain inferred.
use super::{MajorFactionData, RenownRewardInfo};
use crate::lua_api::{SimState, state::RenownLevelInfo};

pub(crate) const FACTION: i64 = 2802;
pub(crate) const MAX_LEVEL: i32 = 90;

struct RewardSeed {
    id: i64,
    level: i32,
    icon: i64,
    item: i64,
    name: &'static str,
    description: &'static str,
    toast: &'static str,
}

const REWARDS: &[RewardSeed] = &[
    RewardSeed {
        id: 1856,
        level: 15,
        icon: 135614,
        item: 276236,
        name: "Holstered Replica Ironforge Air Rifle",
        description: "Join a shootout with your air rifle. You and other players with this rifle can Stun each other. Even keeps score!|n|n|cFFFFFFFFVisit Innkeeper Wiley in Ratchet to claim your reward.|R",
        toast: "Replica Ironforge Air Rifle",
    },
    RewardSeed {
        id: 1857,
        level: 25,
        icon: 294471,
        item: 277714,
        name: "Spectral Bear Cub",
        description: "Summons a tiny spectral bear cub as your companion.|n|n|cFFFFFFFFVisit Innkeeper Wiley in Ratchet to claim your reward.|R",
        toast: "Spectral Bear Cub",
    },
    RewardSeed {
        id: 1858,
        level: 40,
        icon: 7941423,
        item: 277717,
        name: "Spectral Bear Tabard",
        description: "Show your dedication with this spectral bear-themed tabard.|n|n|cFFFFFFFFVisit Innkeeper Wiley in Ratchet to claim your reward.|R",
        toast: "Spectral Bear Tabard",
    },
    RewardSeed {
        id: 1859,
        level: 55,
        icon: 3753812,
        item: 277718,
        name: "Reins of the Spectral Bear",
        description: "Summons and dismisses an Epic rideable spectral bear mount that moves at 100% increased speed.|n|n|cFFFFFFFFVisit Innkeeper Wiley in Ratchet to claim your reward.|R",
        toast: "Reins of the Spectral Bear",
    },
];

pub(super) fn levels(level: i32) -> Vec<RenownLevelInfo> {
    REWARDS
        .iter()
        .map(|reward| RenownLevelInfo {
            faction_id: FACTION,
            level: reward.level,
            locked: reward.level > level,
            // RenownRewards.Flags is 0 for the four records.
            is_milestone: false,
            is_capstone: false,
        })
        .collect()
}

fn reward_info(seed: &RewardSeed) -> RenownRewardInfo {
    RenownRewardInfo {
        renown_reward_id: seed.id,
        ui_order: 0,
        is_account_unlock: false,
        item_id: Some(seed.item),
        spell_id: None,
        mount_id: None,
        transmog_id: None,
        transmog_set_id: None,
        title_mask_id: None,
        transmog_illusion_source_id: None,
        icon: Some(seed.icon),
        name: Some(seed.name.into()),
        description: Some(seed.description.into()),
        toast_description: Some(seed.toast.into()),
        // RenownConstantsDocumentation.lua:13, Item.
        reward_type: Some(1),
        is_collected: None,
    }
}

pub(crate) fn seed_catalog(sim: &mut SimState) {
    if !cfg!(feature = "client-wowforever") {
        return;
    }
    sim.major_factions.insert(
        FACTION,
        MajorFactionData {
            faction_id: FACTION,
            name: "Legacy Track".into(),
            max_level: MAX_LEVEL,
            is_unlocked: true,
            ..Default::default()
        },
    );
    set_progress(sim, 0);
    for row in REWARDS {
        sim.major_faction_renown_rewards
            .insert((FACTION, row.level), vec![reward_info(row)]);
    }
}

pub(crate) fn set_progress(sim: &mut SimState, level: i32) {
    if let Some(faction) = sim.major_factions.get_mut(&FACTION) {
        faction.renown_level = level;
        sim.major_faction_renown_levels
            .insert(FACTION, levels(level));
    }
}
