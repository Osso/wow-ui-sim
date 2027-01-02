//! The power that the bar of a class shows, from the tables of each client
//! (`tools/gen_spell_recovery.py`). Anniversary uses the table of Era.
//! See `docs/specs/unit-primary-power.md`.

use crate::spell_power::{MANA_POWER_TYPE, base_maximum, default_amount, power_type_token};

/// `ChrClasses.ID` and `ChrClasses.DisplayPower`.
type ClassPower = (i32, i8);

#[cfg(feature = "client-retail")]
static CLASS_POWERS: &[ClassPower] = include!("../../../data/blizzard/class_power/retail.rs");
#[cfg(feature = "client-ptr")]
static CLASS_POWERS: &[ClassPower] = include!("../../../data/blizzard/class_power/ptr.rs");
#[cfg(feature = "client-wowforever")]
static CLASS_POWERS: &[ClassPower] = include!("../../../data/blizzard/class_power/wowforever.rs");
#[cfg(feature = "client-wrath")]
static CLASS_POWERS: &[ClassPower] = include!("../../../data/blizzard/class_power/wrath.rs");
#[cfg(feature = "client-mists")]
static CLASS_POWERS: &[ClassPower] = include!("../../../data/blizzard/class_power/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLASS_POWERS: &[ClassPower] = include!("../../../data/blizzard/class_power/era.rs");

/// The pool of a unit, in displayed points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PowerPool {
    pub power_type: i32,
    pub token: &'static str,
    pub current: i32,
    pub max: i32,
}

/// The client has a `ChrClasses` row with this ID.
pub(crate) fn client_has_class(class_index: i32) -> bool {
    CLASS_POWERS.iter().any(|(class, _)| *class == class_index)
}

/// `ChrClasses.DisplayPower`. INFERRED: a class that the client does not have shows mana.
pub(crate) fn class_power_type(class_index: i32) -> i8 {
    CLASS_POWERS
        .iter()
        .find(|(class, _)| *class == class_index)
        .map_or(MANA_POWER_TYPE, |(_, power_type)| *power_type)
}

/// The pool of a power at rest: `PowerType.DefaultPower` of `PowerType.MaxBasePower`. The mana of a
/// unit is not in that table, so the caller gives the current and the maximum mana.
pub(crate) fn pool_at_rest(power_type: i8, mana: (i32, i32)) -> PowerPool {
    let (current, max) = if power_type == MANA_POWER_TYPE {
        mana
    } else {
        (default_amount(power_type), base_maximum(power_type))
    };
    PowerPool {
        power_type: i32::from(power_type),
        token: power_type_token(power_type).unwrap_or("MANA"),
        current,
        max,
    }
}

pub(crate) fn class_pool(class_index: i32, mana: (i32, i32)) -> PowerPool {
    pool_at_rest(class_power_type(class_index), mana)
}

#[cfg(test)]
#[path = "class_power_tests.rs"]
mod tests;
