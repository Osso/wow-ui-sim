//! Profile/epoch selection stays above the feature-neutral event crate.
use crate::client_profile::{ACTIVE, ClientProfile, is_retail_profile};
use sim_event::product_events::{self, EventProduct};
use sim_event::valid_events::ValidationPolicy;

fn active_product() -> Option<EventProduct> {
    match ACTIVE {
        ClientProfile::Ptr => Some(EventProduct::Ptr),
        ClientProfile::WowForever => Some(EventProduct::Forever),
        ClientProfile::Retail if is_retail_profile() => Some(EventProduct::Retail),
        _ => None,
    }
}

pub fn is_callback_event(name: &str) -> bool {
    if let Some(product) = active_product() {
        return product_events::is_callback(product, name);
    }
    sim_event::is_callback_event(name)
}

pub fn is_restricted_event(name: &str) -> bool {
    if let Some(product) = active_product() {
        return product_events::is_restricted(product, name);
    }
    sim_event::is_restricted_event(name)
}

pub fn callback_events() -> &'static [&'static str] {
    if let Some(product) = active_product() {
        return product_events::callback_events(product);
    }
    sim_event::callback_events()
}

pub fn restricted_events() -> &'static [&'static str] {
    if let Some(product) = active_product() {
        return product_events::restricted_events(product);
    }
    sim_event::restricted_events()
}

/// W26: both the frame and global callback APIs use the same uppercase hash gates.
pub(crate) const STRICT_CALLBACKS: bool = matches!(
    crate::client_profile::ACTIVE,
    crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::WowForever
);

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "retail-12-0-0"
))]
pub(crate) fn callback_event_gated(event: &str) -> bool {
    matches!(event, "MINIMAP_PING" | "COMBAT_LOG_EVENT_UNFILTERED")
}

pub(crate) fn callback_eligible(event: &str, unit: bool) -> bool {
    if unit {
        event == "MINIMAP_PING"
    } else {
        is_callback_event(event)
    }
}

const POLICY: ValidationPolicy = ValidationPolicy {
    permissive: matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Wrath
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ),
    forever: matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::WowForever
    ),
    retail_12_0_0: {
        #[cfg(feature = "retail-12-0-0")]
        {
            true
        }
        #[cfg(not(feature = "retail-12-0-0"))]
        {
            false
        }
    },
    retail_12_0_5: {
        #[cfg(feature = "retail-12-0-5")]
        {
            true
        }
        #[cfg(not(feature = "retail-12-0-5"))]
        {
            false
        }
    },
    retail_12_0_7: {
        #[cfg(feature = "retail-12-0-7")]
        {
            true
        }
        #[cfg(not(feature = "retail-12-0-7"))]
        {
            false
        }
    },
    retail_12_1_0: {
        #[cfg(feature = "retail-12-1-0")]
        {
            true
        }
        #[cfg(not(feature = "retail-12-1-0"))]
        {
            false
        }
    },
    retail_12_1_5: {
        #[cfg(feature = "retail-12-1-5")]
        {
            true
        }
        #[cfg(not(feature = "retail-12-1-5"))]
        {
            false
        }
    },
};
fn is_ptr_event(name: &str) -> bool {
    crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr
        && super::ptr_documented_events::EVENTS
            .binary_search(&name)
            .is_ok()
}

fn is_world_loot_equipment_event(name: &str) -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) && name == "PLAYER_EQUIPED_SPELLS_CHANGED"
}

const SIMULATOR_RUNTIME_REGISTERABLE_EVENTS: &[&str] = &[
    "EXTERNAL_EVENT_LAUNCH_URL_FAILED",
    "SECURE_TRANSFER_CONFIRM_HOUSING_PURCHASE",
];

fn is_simulator_runtime_registerable(name: &str) -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) && SIMULATOR_RUNTIME_REGISTERABLE_EVENTS
        .binary_search(&name)
        .is_ok()
}

pub fn is_registerable_event(name: &str) -> bool {
    if let Some(product) = active_product() {
        return is_world_loot_equipment_event(name)
            || is_simulator_runtime_registerable(name)
            || is_ptr_event(name)
            || crate::c_api::forever_startup::accepts_event(name)
            || product_events::is_registerable(product, name);
    }
    is_world_loot_equipment_event(name)
        || is_ptr_event(name)
        || crate::c_api::forever_startup::accepts_event(name)
        || sim_event::is_registerable_event(name, POLICY)
}
pub fn is_valid_event(name: &str) -> bool {
    if let Some(product) = active_product() {
        return is_world_loot_equipment_event(name)
            || is_simulator_runtime_registerable(name)
            || is_ptr_event(name)
            || crate::c_api::forever_startup::accepts_event(name)
            || product_events::is_valid(product, name);
    }
    is_world_loot_equipment_event(name)
        || is_ptr_event(name)
        || crate::c_api::forever_startup::accepts_event(name)
        || sim_event::is_valid_event(name, POLICY)
}
pub(crate) fn unregister_unknown_event_error(name: &str) -> bool {
    let Some(product) = active_product() else {
        return false;
    };
    !is_simulator_runtime_registerable(name)
        && product_events::is_known_event(name)
        && !product_events::is_registerable(product, name)
        && !product_events::is_callback(product, name)
}

#[cfg(all(test, feature = "profile-retail"))]
mod retail_tests {
    use super::is_registerable_event;

    #[test]
    fn url_texture_request_result_is_registerable() {
        assert!(is_registerable_event("URL_TEXTURE_REQUEST_RESULT"));
    }

    #[cfg(feature = "retail-12-0-5")]
    #[test]
    fn patch_12_0_5_event_additions_and_removals() {
        assert!(is_registerable_event("HOUSE_EXTERIOR_DECOR_HIDDEN_CHANGED"));
        assert!(!is_registerable_event("CATALOG_SHOP_PMT_IMAGE_DOWNLOADED"));
    }

    #[cfg(feature = "retail-12-0-7")]
    #[test]
    fn patch_12_0_7_events_are_registerable() {
        assert!(is_registerable_event(
            "ENCOUNTER_TIMELINE_EVENT_COLOR_CHANGED"
        ));
    }
}

#[cfg(all(test, feature = "retail-12-1-0"))]
mod patch_12_1_tests {
    use super::is_registerable_event;

    #[test]
    fn patch_12_1_events_are_registerable() {
        assert!(is_registerable_event(
            "BATTLE_NET_FRIEND_TAG_ENABLED_STATUS_UPDATED"
        ));
        assert!(is_registerable_event("EXTERNAL_EVENT_LAUNCH_URL_FAILED"));
        assert!(is_registerable_event(
            "SECURE_TRANSFER_CONFIRM_HOUSING_PURCHASE"
        ));
        assert!(is_registerable_event("GROUP_BUFF_VISUAL_ALERTS_CHANGED"));
        assert!(is_registerable_event("HOUSING_BLUEPRINT_IMPORT_STARTED"));
        assert!(is_registerable_event("UNIT_PING_PIN_ADDED"));
        assert!(!is_registerable_event("BATTLETAG_INVITE_SHOW"));
    }
}
