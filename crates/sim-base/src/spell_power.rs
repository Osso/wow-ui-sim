//! Power costs of spells from the tables of each client (`tools/gen_spell_recovery.py`).
//! Anniversary uses the table of Era. See `docs/specs/spell-recovery.md`.

pub const MANA_POWER_TYPE: i8 = 0;
pub const RAGE_POWER_TYPE: i8 = 1;
pub const ENERGY_POWER_TYPE: i8 = 3;
/// The power type that pays with health. It has no `PowerType` row.
pub const HEALTH_POWER_TYPE: i8 = -2;

/// A row of `PowerType`.
#[derive(Debug)]
pub struct PowerType {
    power_type: i8,
    token: &'static str,
    pub cost_string: &'static str,
    pub units_per_point: i32,
    /// `MaxBasePower`, in the units of the table.
    max_base_power: i32,
    /// `DefaultPower`, in the units of the table.
    default_power: i32,
}

/// A row of the generated tables.
const fn power_type(
    power_type: i8,
    token: &'static str,
    cost_string: &'static str,
    units_per_point: i32,
    max_base_power: i32,
    default_power: i32,
) -> PowerType {
    PowerType {
        power_type,
        token,
        cost_string,
        units_per_point,
        max_base_power,
        default_power,
    }
}

#[cfg(feature = "client-retail")]
static POWER_TYPES: &[PowerType] = include!("../../../data/blizzard/power_types/retail.rs");
#[cfg(feature = "client-ptr")]
static POWER_TYPES: &[PowerType] = include!("../../../data/blizzard/power_types/ptr.rs");
#[cfg(feature = "client-wowforever")]
static POWER_TYPES: &[PowerType] = include!("../../../data/blizzard/power_types/wowforever.rs");
#[cfg(feature = "client-wrath")]
static POWER_TYPES: &[PowerType] = include!("../../../data/blizzard/power_types/wrath.rs");
#[cfg(feature = "client-mists")]
static POWER_TYPES: &[PowerType] = include!("../../../data/blizzard/power_types/mists.rs");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static POWER_TYPES: &[PowerType] = include!("../../../data/blizzard/power_types/era.rs");

/// The maximum of a power in displayed points, without the changes of the player.
pub fn base_maximum(power_type: i8) -> i32 {
    find_power_type(power_type).map_or(0, |row| row.max_base_power / row.units_per_point)
}

/// The amount of a power at rest in displayed points: 0 rage, 100 energy.
pub fn default_amount(power_type: i8) -> i32 {
    find_power_type(power_type).map_or(0, |row| row.default_power / row.units_per_point)
}

/// `MANA`: the token of a type that the client has.
pub fn power_type_token(power_type: i8) -> Option<&'static str> {
    if power_type == HEALTH_POWER_TYPE {
        return Some("HEALTH");
    }
    find_power_type(power_type).map(|row| row.token)
}

pub fn find_power_type(power_type: i8) -> Option<&'static PowerType> {
    POWER_TYPES.iter().find(|row| row.power_type == power_type)
}
