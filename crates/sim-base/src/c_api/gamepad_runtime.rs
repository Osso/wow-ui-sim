//! Virtual controller configuration and output state (Retail and Forever).
use super::gamepad_configuration::ConfigId;
use rilua::Val;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VirtualDevice {
    id: u32,
    vendor_id: u32,
    product_id: u32,
    name: String,
    label_style: String,
    pub default_led: [f64; 3],
}

#[derive(Debug, Default)]
pub struct GamepadRuntime {
    pub device: Option<VirtualDevice>,
    pub configs: BTreeMap<ConfigId, Value>,
    pub applied: BTreeMap<ConfigId, Value>,
    pub led_override: Option<[f64; 3]>,
    pub vibrations: BTreeMap<String, f64>,
}

impl GamepadRuntime {
    pub fn active_id(&self) -> Option<u32> {
        self.device.as_ref().map(|device| device.id)
    }

    pub fn request_matches(&self, requested: Val) -> bool {
        self.active_id()
            .is_none_or(|id| requested == Val::Nil || requested == Val::Num(f64::from(id)))
    }

    pub fn mapped_identity(&self) -> Option<(String, String)> {
        let device = self.device.as_ref()?;
        let config = self.applied.iter().filter(|(id, _)| id.matches(device));
        let best = config.max_by_key(|(id, _)| id.specificity());
        let label = best.and_then(|(_, value)| value["labelStyle"].as_str());
        Some((
            device.name.clone(),
            label.unwrap_or(&device.label_style).to_owned(),
        ))
    }

    pub fn led(&self) -> [f64; 3] {
        self.led_override
            .or_else(|| self.device.as_ref().map(|device| device.default_led))
            .unwrap_or([0.0; 3])
    }
}

impl ConfigId {
    fn matches(&self, device: &VirtualDevice) -> bool {
        self.vendor_id.is_none_or(|id| id == device.vendor_id)
            && self.product_id.is_none_or(|id| id == device.product_id)
    }

    fn specificity(&self) -> usize {
        usize::from(self.vendor_id.is_some()) + usize::from(self.product_id.is_some())
    }
}
