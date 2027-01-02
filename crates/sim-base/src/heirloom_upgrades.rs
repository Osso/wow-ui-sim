//! The upgrade levels of the heirlooms: `data/blizzard/heirloom_upgrades.tsv` from `tools/gen_heirloom_upgrades.py`.

const TABLE: &str = include_str!("../../../data/blizzard/heirloom_upgrades.tsv");

/// One upgrade of an heirloom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeirloomUpgrade {
    /// The item that gives the upgrade.
    pub item: u32,
    /// The bonus list of an heirloom that has it.
    pub bonus_list: u32,
}

/// The upgrades of the heirloom, from level 1 on. Only Retail and PTR have them.
pub fn upgrades_of(heirloom: u32) -> Vec<HeirloomUpgrade> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return Vec::new();
    }
    let mut rows = TABLE.lines().filter_map(|line| line.split_once('\t'));
    let upgrades = rows.find(|(id, _)| id.parse() == Ok(heirloom));
    upgrades.map_or_else(Vec::new, |(_, upgrades)| {
        upgrades.split(' ').map(upgrade_from_text).collect()
    })
}

fn upgrade_from_text(text: &str) -> HeirloomUpgrade {
    let number = |text: &str| text.parse().expect("an heirloom upgrade has two numbers");
    let (item, bonus_list) = text
        .split_once(':')
        .expect("an heirloom upgrade has two numbers");
    HeirloomUpgrade {
        item: number(item),
        bonus_list: number(bonus_list),
    }
}
