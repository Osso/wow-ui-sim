//! Frame setup: CreateFrame execution, XML property application, error propagation.

use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::table_get;
use rilua::Val;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

pub struct SetupFrame<'a> {
    pub widget_type: &'a str,
    pub name: &'a str,
    pub explicit_parent: Option<&'a str>,
    pub frame: &'a crate::xml::FrameXml,
    pub inherits: &'a str,
    pub parent: &'a str,
    /// `$parent` text for the name and the anchors of the frame itself.
    pub name_parent: &'a str,
    pub parent_id: u64,
    pub intrinsic_base: Option<&'a str>,
}

#[derive(Default)]
struct FastCreateFrameProfile {
    fast_hits: u64,
    slow_fallbacks: u64,
    miss_reasons: BTreeMap<&'static str, u64>,
    miss_bodies: BTreeMap<String, u64>,
}

pub fn parent_array_contains_child(
    state: &mut rilua::vm::state::LuaState,
    parent_id: u64,
    key: &str,
    child_id: u64,
) -> Result<bool, crate::Error> {
    let parent =
        frame_ref(state, parent_id).map_err(|error| crate::Error::Other(error.to_string()))?;
    let Val::Table(array_ref) = table_get(state, parent, key) else {
        return Ok(false);
    };
    Ok(state
        .gc
        .tables
        .get(array_ref)
        .map(|table| {
            table.array_slice().iter().copied().any(|entry| {
                crate::lua_api::methods::extract_frame_id(state, entry) == Some(child_id)
            })
        })
        .unwrap_or(false))
}

pub fn fast_create_miss_reasons(
    setup: &SetupFrame<'_>,
    scripts_need_slow_path: bool,
) -> Vec<&'static str> {
    let mut miss_reasons = Vec::new();
    append_fast_create_miss_reasons(setup, scripts_need_slow_path, &mut miss_reasons);
    miss_reasons
}

fn append_fast_create_miss_reasons(
    setup: &SetupFrame<'_>,
    scripts_need_slow_path: bool,
    miss_reasons: &mut Vec<&'static str>,
) {
    append_fast_create_parent_misses(setup, miss_reasons);
    append_fast_create_xml_misses(setup, miss_reasons);
    if scripts_need_slow_path {
        miss_reasons.push("scripts");
    }
}

fn append_fast_create_parent_misses(setup: &SetupFrame<'_>, miss_reasons: &mut Vec<&'static str>) {
    if setup.explicit_parent.is_none() {
        miss_reasons.push("no_explicit_parent");
    }
    if setup.name == setup.parent {
        miss_reasons.push("root_frame_reuse");
    }
}

fn append_fast_create_xml_misses(setup: &SetupFrame<'_>, miss_reasons: &mut Vec<&'static str>) {
    if setup.frame.xml_attributes().is_some() {
        miss_reasons.push("xml_attributes");
    }
    if setup.frame.mixins().is_some() {
        miss_reasons.push("mixins_block");
    }
    if setup.frame.key_values().is_some() {
        miss_reasons.push("key_values");
    }
}

pub fn fast_create_widget_type(
    widget_type: &str,
) -> Result<crate::widget::WidgetType, crate::Error> {
    crate::widget::WidgetType::from_str(widget_type)
        .ok_or_else(|| crate::Error::Other(format!("unknown widget type '{}'", widget_type)))
}

pub fn fast_create_frame_profiling_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("WOW_SIM_PROFILE_XML_FAST_PATH").is_ok())
}

fn fast_create_frame_profile() -> &'static Mutex<FastCreateFrameProfile> {
    static PROFILE: OnceLock<Mutex<FastCreateFrameProfile>> = OnceLock::new();
    PROFILE.get_or_init(|| Mutex::new(FastCreateFrameProfile::default()))
}

pub fn record_fast_create_frame_profile(miss_reasons: &[&'static str], miss_body: Option<&str>) {
    if !fast_create_frame_profiling_enabled() {
        return;
    }
    let Ok(mut profile) = fast_create_frame_profile().lock() else {
        return;
    };
    if miss_reasons.is_empty() {
        profile.fast_hits += 1;
        return;
    }
    profile.slow_fallbacks += 1;
    for reason in miss_reasons {
        *profile.miss_reasons.entry(reason).or_default() += 1;
    }
    if let Some(miss_body) = miss_body {
        *profile
            .miss_bodies
            .entry(miss_body.to_string())
            .or_default() += 1;
    }
}

pub(super) fn fast_create_frame_profile_report() -> Option<String> {
    if !fast_create_frame_profiling_enabled() {
        return None;
    }
    let Ok(profile) = fast_create_frame_profile().lock() else {
        return None;
    };
    let total = profile.fast_hits + profile.slow_fallbacks;
    if total == 0 {
        return Some("xml fast path: no frames recorded".to_string());
    }

    let mut reasons = profile
        .miss_reasons
        .iter()
        .map(|(reason, count)| (*reason, *count))
        .collect::<Vec<_>>();
    reasons.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    let top = reasons
        .into_iter()
        .take(8)
        .map(|(reason, count)| format!("{reason}={count}"))
        .collect::<Vec<_>>()
        .join(", ");

    Some(format!(
        "xml fast path: hits={} slow={} total={} misses: {}",
        profile.fast_hits,
        profile.slow_fallbacks,
        total,
        if top.is_empty() {
            "none".to_string()
        } else {
            top
        }
    ))
}

pub(super) fn fast_create_frame_profile_body_report() -> Option<String> {
    if !fast_create_frame_profiling_enabled() {
        return None;
    }
    let Ok(profile) = fast_create_frame_profile().lock() else {
        return None;
    };
    if profile.miss_bodies.is_empty() {
        return None;
    }
    let mut bodies = profile
        .miss_bodies
        .iter()
        .map(|(body, count)| (body.as_str(), *count))
        .collect::<Vec<_>>();
    bodies.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let top = bodies
        .into_iter()
        .take(8)
        .map(|(body, count)| format!("{count}x {body}"))
        .collect::<Vec<_>>()
        .join(" | ");
    Some(format!("xml fast path script misses: {top}"))
}
