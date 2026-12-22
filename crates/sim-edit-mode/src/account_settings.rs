//! Account setting defaults and merge order.

use crate::value::{EditModeValue, setting_record};

/// VERIFIED (Q5, 70688 seed): non-zero defaults are exactly ids
/// {1:100, 2:1, 22:1, 28:1, 30:1, 31:1, 32:1}; every other id is 0.
/// Ids come from shipped `Enum.EditModeAccountSetting` (sequential), so
/// 1=GridSpacing, 2=SettingsExpanded, 22=EnableSnap,
/// 28=ShowCooldownViewer, 29=ShowPersonalResourceDisplay,
/// 30=ShowEncounterEvents, 31=ShowDamageMeter,
/// 32=ShowExternalDefensives. Name mapping itself
/// is INFERRED; the id set is VERIFIED. Per-profile seeds beyond 70688
/// are UNKNOWN and recorded in the spec.
pub fn default_account_settings(ids: &[f64]) -> Vec<EditModeValue> {
    ids.iter()
        .map(|&setting| setting_record(setting, default_setting_value(setting)))
        .collect()
}

fn default_setting_value(setting: f64) -> f64 {
    match setting {
        1.0 => 100.0,
        2.0 | 22.0 | 28.0 | 30.0 | 31.0 | 32.0 => 1.0,
        _ => 0.0,
    }
}

pub(crate) fn merge_account_settings(
    supplied: Vec<EditModeValue>,
    defaults: Vec<EditModeValue>,
) -> Vec<EditModeValue> {
    let mut merged = defaults;
    for setting in supplied {
        replace_or_append_setting(&mut merged, setting);
    }
    sort_account_settings(&mut merged);
    merged
}

pub(crate) fn replace_or_append_setting(
    settings: &mut Vec<EditModeValue>,
    incoming: EditModeValue,
) {
    let Some(setting) = incoming.field("setting") else {
        settings.push(incoming);
        return;
    };
    if let Some(existing) = settings
        .iter_mut()
        .find(|row| row.field("setting") == Some(setting))
    {
        *existing = incoming;
    } else {
        settings.push(incoming);
    }
}

pub(crate) fn sort_account_settings(settings: &mut [EditModeValue]) {
    settings.sort_by(|left, right| {
        left.field("setting")
            .and_then(EditModeValue::number)
            .unwrap_or(f64::NAN)
            .total_cmp(
                &right
                    .field("setting")
                    .and_then(EditModeValue::number)
                    .unwrap_or(f64::NAN),
            )
    });
}
