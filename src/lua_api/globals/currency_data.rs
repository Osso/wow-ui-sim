//! Currency data for the WoW UI simulator.
//!
//! Provides a static list of currencies with quantities for the token frame UI.
//! The list is hierarchical: headers group currencies into categories.

#[cfg(feature = "client-mists")]
pub(crate) mod mists;

/// A currency entry in the currency list.
#[derive(Clone, Copy)]
pub struct CurrencyEntry {
    pub currency_id: i32,
    pub name: &'static str,
    pub quantity: i32,
    pub max_quantity: i32,
    pub icon_file_id: u32,
    pub quality: i32,
    pub is_header: bool,
    pub is_header_expanded: bool,
    pub depth: i32,
    pub is_discovered: bool,
    pub is_show_in_backpack: bool,
}

pub(crate) const fn header(name: &'static str) -> CurrencyEntry {
    CurrencyEntry {
        currency_id: 0,
        name,
        quantity: 0,
        max_quantity: 0,
        icon_file_id: 0,
        quality: 0,
        is_header: true,
        is_header_expanded: true,
        depth: 0,
        is_discovered: true,
        is_show_in_backpack: false,
    }
}

const fn currency(
    currency_id: i32,
    name: &'static str,
    quantity: i32,
    max_quantity: i32,
    icon_file_id: u32,
    quality: i32,
) -> CurrencyEntry {
    CurrencyEntry {
        currency_id,
        name,
        quantity,
        max_quantity,
        icon_file_id,
        quality,
        is_header: false,
        is_header_expanded: false,
        depth: 1,
        is_discovered: true,
        is_show_in_backpack: false,
    }
}

const fn watched(mut c: CurrencyEntry) -> CurrencyEntry {
    c.is_show_in_backpack = true;
    c
}

/// Static currency list (headers + entries).
#[cfg(not(feature = "client-mists"))]
static SHARED_CURRENCY_LIST: &[CurrencyEntry] = &[
    header("The War Within"),
    watched(currency(2245, "Valorstones", 1847, 0, 5868905, 3)),
    currency(2806, "Weathered Harbinger Crest", 42, 90, 5868904, 2),
    currency(2807, "Carved Harbinger Crest", 15, 90, 5868906, 3),
    currency(2809, "Runed Harbinger Crest", 3, 90, 5868907, 4),
    watched(currency(3089, "Resonance Crystals", 620, 4000, 3528287, 3)),
    header("Player vs. Player"),
    watched(currency(1792, "Honor", 4350, 15000, 1140617, 0)),
    currency(1901, "Honor", 0, 0, 1140617, 0),
    currency(390, "Conquest Points", 0, 0, 463448, 0),
    currency(483, "Conquest from Arena", 0, 0, 463448, 0),
    currency(484, "Conquest from Rated Battlegrounds", 0, 0, 463449, 0),
    currency(1602, "Conquest", 880, 0, 1140616, 0),
    header("Miscellaneous"),
    currency(1191, "Valor", 0, 0, 5868908, 0),
    currency(1813, "Reservoir Anima", 23500, 35000, 3528287, 0),
    currency(1767, "Stygia", 140, 0, 134418, 0),
    currency(824, "Garrison Resources", 0, 0, 1042294, 0),
    currency(1101, "Oil", 0, 0, 1391724, 0),
];

// Exact Camelot rows and categories, 1.60.1.70707. The level-20 Westfall
// scenario has a few Faire tickets and merchant favors; no PvP or dungeon earnings.
#[cfg(not(feature = "client-mists"))]
static FOREVER_CURRENCY_LIST: &[CurrencyEntry] = &[
    header("Miscellaneous"),
    watched(currency(515, "Darkmoon Prize Ticket", 3, 0, 134481, 1)),
    header("Player vs. Player"),
    currency(1792, "Honor Points", 0, 25000, 0, 1),
    currency(3468, "Rank Points", 0, 0, 2022762, 1),
    header("Dungeon and Raid"),
    currency(3469, "Tarnished Undermine Real", 0, 165, 133799, 2),
    header("Professions & Tradeskills"),
    watched(currency(3402, "Merchant's Favor", 2, 0, 135725, 2)),
];

#[cfg(feature = "client-mists")]
fn currency_list() -> &'static [CurrencyEntry] {
    mists::CURRENCY_LIST
}

#[cfg(not(feature = "client-mists"))]
fn currency_list() -> &'static [CurrencyEntry] {
    if cfg!(feature = "client-wowforever") {
        FOREVER_CURRENCY_LIST
    } else {
        SHARED_CURRENCY_LIST
    }
}

/// Number of items in the currency list.
pub fn currency_list_size() -> i32 {
    currency_list().len() as i32
}

/// Get a currency list entry by 1-based index.
pub fn get_currency_list_entry(index: i32) -> Option<&'static CurrencyEntry> {
    currency_list().get((index - 1) as usize)
}

/// Get currency info by currency ID.
pub fn get_currency_by_id(currency_id: i32) -> Option<&'static CurrencyEntry> {
    currency_list()
        .iter()
        .find(|c| !c.is_header && c.currency_id == currency_id)
}

/// Backpack (watched) currencies, returned as (index, entry) pairs.
pub fn backpack_currencies() -> impl Iterator<Item = &'static CurrencyEntry> {
    currency_list()
        .iter()
        .filter(|c| c.is_show_in_backpack && !c.is_header)
}

#[cfg(feature = "client-mists")]
use mists::currency_types;

/// The generated `CurrencyTypes` DB2 rows.
#[cfg(not(feature = "client-mists"))]
fn currency_types() -> std::collections::HashMap<i32, crate::lua_api::state::CurrencyInfo> {
    crate::currencies::CURRENCY_TYPES
        .entries()
        .map(|(currency_id, currency_type)| {
            (
                *currency_id,
                currency_type_to_info(*currency_id, currency_type),
            )
        })
        .collect()
}

/// Build the initial `SimState.currency_info` map from the client's currency
/// types, then overlay the small visible-token list with
/// simulator quantities/backpack flags.
pub fn seeded_currency_info_map()
-> std::collections::HashMap<i32, crate::lua_api::state::CurrencyInfo> {
    let mut currencies = currency_types();

    #[cfg(feature = "client-wowforever")]
    overlay_forever_metadata(&mut currencies);

    #[cfg(modern_retail_api)]
    fill_concentration(&mut currencies);

    for entry in currency_list().iter().filter(|c| !c.is_header) {
        overlay_currency_list_entry(&mut currencies, entry);
    }

    currencies
}

/// `CurrencyTypes`: each concentration currency gains 1 point in this time.
#[cfg(modern_retail_api)]
const CONCENTRATION_CYCLE_MS: i32 = 345_600;

/// A profession that did not craft for four days has its full concentration.
#[cfg(modern_retail_api)]
fn fill_concentration(
    currencies: &mut std::collections::HashMap<i32, crate::lua_api::state::CurrencyInfo>,
) {
    use crate::lua_api::globals::missing_surface::professions::concentration::{
        CURRENCIES, HAS_ROWS,
    };
    for (_, currency_id) in CURRENCIES.iter().filter(|_| HAS_ROWS) {
        if let Some(info) = currencies.get_mut(currency_id) {
            info.quantity = info.max_quantity;
            info.recharging_amount_per_cycle = 1;
            info.recharging_cycle_duration_ms = CONCENTRATION_CYCLE_MS;
        }
    }
}

#[cfg(feature = "client-wowforever")]
fn overlay_forever_metadata(
    currencies: &mut std::collections::HashMap<i32, crate::lua_api::state::CurrencyInfo>,
) {
    // The shared metadata remains for explicit non-scenario compatibility
    // queries, but must not appear as discovered Camelot currencies.
    for info in currencies.values_mut() {
        info.discovered = false;
    }
    for (id, row) in FOREVER_CURRENCY_TYPES {
        let mut info = currency_type_to_info(*id, row);
        info.discovered = false;
        info.is_account_wide = forever_currency_is_account_wide(*id);
        currencies.insert(*id, info);
    }
}

// VERIFIED native account query (R88h285): flag word 0 bit 24 OR flag word 1
// bit 3. INFERRED mapping: CSV Flags_0/Flags_1 are words 0/1, so 3485
// (Flags_0 bit 24) seeds account-wide while 3402/1792 do not. Explicit
// A_Admin.SetCurrencyAccountWide overrides replace this seed later.
#[cfg(feature = "client-wowforever")]
fn forever_currency_is_account_wide(id: i32) -> bool {
    const FLAGS_0_ACCOUNT_WIDE: u32 = 1 << 24;
    const FLAGS_1_ACCOUNT_WIDE: u32 = 1 << 3;
    forever_currency_flags(id).is_some_and(|(flags_0, flags_1)| {
        flags_0 & FLAGS_0_ACCOUNT_WIDE != 0 || flags_1 & FLAGS_1_ACCOUNT_WIDE != 0
    })
}

/// VERIFIED R88h222: Forever CurrencyTypes lookup is not the displayed token list.
pub(crate) fn forever_has_currency_type(id: i32) -> bool {
    FOREVER_CURRENCY_TYPES
        .iter()
        .any(|(row_id, _)| *row_id == id)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn forever_scales_currency_rewards(id: i32) -> bool {
    // CurrencyConstantsDocumentation.lua:63; the CSV ends in Flags_0,Flags_1.
    const CURRENCY_100_SCALER: u32 = 8;
    forever_currency_flags(id).is_some_and(|(flags_0, _)| flags_0 & CURRENCY_100_SCALER != 0)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn forever_currency_flags(id: i32) -> Option<(u32, u32)> {
    const CATALOG: &str =
        include_str!("../../../data/db2/wowforever-1.60.1.70707/CurrencyTypes.csv");
    CATALOG.lines().skip(1).find_map(|row| {
        let (currency_id, _) = row.split_once(',')?;
        if currency_id.parse::<i32>().ok()? != id {
            return None;
        }
        let mut fields = row.rsplit(',');
        let flags_1 = fields.next()?.parse::<u32>().ok()?;
        let flags_0 = fields.next()?.parse::<u32>().ok()?;
        Some((flags_0, flags_1))
    })
}

// See data/db2/wowforever-1.60.1.70707/currency-catalog-provenance.json.
static FOREVER_CURRENCY_TYPES: &[(i32, crate::currencies::CurrencyTypeInfo)] = &[
    (
        515,
        crate::currencies::CurrencyTypeInfo {
            name: "Darkmoon Prize Ticket",
            description: "Awarded for winning games or doing favors at the Darkmoon Faire.",
            icon_file_id: 134481,
            max_quantity: 0,
            max_weekly_quantity: 0,
            quality: 1,
            transfer_percentage: None,
        },
    ),
    (
        1792,
        crate::currencies::CurrencyTypeInfo {
            name: "Honor Points",
            description: "Honor is gained by killing members of the opposite faction in PvP combat. You can use honor points to purchase special items.",
            icon_file_id: 0,
            max_quantity: 25000,
            max_weekly_quantity: 0,
            quality: 1,
            transfer_percentage: None,
        },
    ),
    (
        3402,
        crate::currencies::CurrencyTypeInfo {
            name: "Merchant's Favor",
            description: "Worth a considerable amount of gold and thus used as an interim currency among high-traffic merchant organizations. Members of the Durotar Supply and Logistics or Azeroth Commerce Authority would be willing to trade for this.",
            icon_file_id: 135725,
            max_quantity: 0,
            max_weekly_quantity: 0,
            quality: 2,
            transfer_percentage: None,
        },
    ),
    (
        3468,
        crate::currencies::CurrencyTypeInfo {
            name: "Rank Points",
            description: "Rank points are gained by completing tasks given in Gadgetzan or participating in battlegrounds. Rank points increase your PvP Rank which grants you access to purchase special items.",
            icon_file_id: 2022762,
            max_quantity: 0,
            max_weekly_quantity: 0,
            quality: 1,
            transfer_percentage: None,
        },
    ),
    (
        3469,
        crate::currencies::CurrencyTypeInfo {
            name: "Tarnished Undermine Real",
            description: "This currency is slowly being phased out of circulation, but it still enjoys a very favorable exchange rate at goblin towns throughout the Eastern Kingdoms and Kalimdor.",
            icon_file_id: 133799,
            max_quantity: 165,
            max_weekly_quantity: 0,
            quality: 2,
            transfer_percentage: None,
        },
    ),
    (
        3473,
        crate::currencies::CurrencyTypeInfo {
            name: "Renown - PvP Rank",
            description: "[DNT]",
            icon_file_id: 0,
            max_quantity: 14,
            max_weekly_quantity: 0,
            quality: 0,
            transfer_percentage: None,
        },
    ),
    (
        3485,
        crate::currencies::CurrencyTypeInfo {
            name: "Renown - Legacy Rank",
            description: "",
            icon_file_id: 0,
            max_quantity: 90,
            max_weekly_quantity: 0,
            quality: 0,
            transfer_percentage: None,
        },
    ),
    (
        3498,
        crate::currencies::CurrencyTypeInfo {
            name: "[DNT] Class Talent Reset",
            description: "[DNT] Tracks recent talent resets.",
            icon_file_id: 0,
            max_quantity: 10,
            max_weekly_quantity: 0,
            quality: 1,
            transfer_percentage: None,
        },
    ),
    (
        3499,
        crate::currencies::CurrencyTypeInfo {
            name: "[DNT] Legacy Talent Reset",
            description: "[DNT] Tracks recent legacy resets.",
            icon_file_id: 0,
            max_quantity: 10,
            max_weekly_quantity: 0,
            quality: 1,
            transfer_percentage: None,
        },
    ),
];

fn currency_type_to_info(
    currency_id: i32,
    currency_type: &crate::currencies::CurrencyTypeInfo,
) -> crate::lua_api::state::CurrencyInfo {
    crate::lua_api::state::CurrencyInfo {
        currency_id,
        name: currency_type.name.to_string(),
        description: currency_type.description.to_string(),
        icon_file_id: currency_type.icon_file_id,
        max_quantity: currency_type.max_quantity,
        max_weekly_quantity: currency_type.max_weekly_quantity,
        quality: currency_type.quality,
        transfer_percentage: currency_type.transfer_percentage,
        discovered: true,
        ..crate::lua_api::state::CurrencyInfo::default()
    }
}

fn overlay_currency_list_entry(
    currencies: &mut std::collections::HashMap<i32, crate::lua_api::state::CurrencyInfo>,
    entry: &CurrencyEntry,
) {
    let info = currencies.entry(entry.currency_id).or_insert_with(|| {
        crate::lua_api::state::CurrencyInfo {
            currency_id: entry.currency_id,
            name: entry.name.to_string(),
            discovered: entry.is_discovered,
            ..crate::lua_api::state::CurrencyInfo::default()
        }
    });

    info.quantity = entry.quantity;
    info.name = entry.name.to_string();
    info.max_quantity = entry.max_quantity;
    info.icon_file_id = entry.icon_file_id;
    info.quality = entry.quality;
    info.is_show_in_backpack = entry.is_show_in_backpack;
    info.discovered = entry.is_discovered;
    info.currency_list_depth = entry.depth;
}
