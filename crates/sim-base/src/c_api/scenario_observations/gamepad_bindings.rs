use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct GamepadBindings {
    pub axis_config_names: BTreeMap<u32, String>,
    pub buttons: BTreeMap<u32, ButtonMapping>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ButtonMapping {
    pub config_name: Option<String>,
    pub binding_name: Option<String>,
}
