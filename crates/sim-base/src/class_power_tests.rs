use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};

const MANA: PowerPool = pool(0, "MANA", 40, 60);
const RAGE: PowerPool = pool(1, "RAGE", 0, 100);
const FOCUS: PowerPool = pool(2, "FOCUS", 100, 100);
const ENERGY: PowerPool = pool(3, "ENERGY", 100, 100);
const RUNIC_POWER: PowerPool = pool(6, "RUNIC_POWER", 0, 100);
const FURY: PowerPool = pool(17, "FURY", 0, 100);

const fn pool(power_type: i32, token: &'static str, current: i32, max: i32) -> PowerPool {
    PowerPool {
        power_type,
        token,
        current,
        max,
    }
}

/// The playable classes after Warrior, Paladin, Rogue, Priest, Shaman, Mage, Warlock and Druid.
fn later_classes() -> &'static [(i32, PowerPool)] {
    match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever => &[],
        ClientProfile::Wrath => &[(6, RUNIC_POWER)],
        ClientProfile::Mists => &[(6, RUNIC_POWER), (10, ENERGY)],
        ClientProfile::Retail | ClientProfile::Ptr => {
            &[(6, RUNIC_POWER), (10, ENERGY), (12, FURY), (13, MANA)]
        }
    }
}

fn hunter_pool() -> PowerPool {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => FOCUS,
        _ => MANA,
    }
}

#[test]
fn each_playable_class_has_the_power_of_the_client() {
    let vanilla = [
        (1, RAGE),
        (2, MANA),
        (3, hunter_pool()),
        (4, ENERGY),
        (5, MANA),
        (7, MANA),
        (8, MANA),
        (9, MANA),
        (11, MANA),
    ];
    let expected: Vec<_> = vanilla.iter().chain(later_classes()).collect();
    for (class, pool) in &expected {
        assert_eq!(class_pool(*class, (40, 60)), *pool, "class {class}");
    }
    // The mainline tables also have the classes 14 (Adventurer) and 15 (Traveler).
    let playable = CLASS_POWERS.iter().filter(|(class, _)| *class < 14).count();
    assert_eq!(playable, expected.len());
}
