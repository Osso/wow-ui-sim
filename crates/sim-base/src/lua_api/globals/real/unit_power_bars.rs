use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PowerBars {
    pub bars: BTreeMap<u32, PowerBar>,
    pub units: BTreeMap<String, u32>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PowerBar {
    pub bar_type: u32,
    /// `MaxPower` of the bar. No query gives it; a cost in percent reads it.
    #[serde(default)]
    max_power: i32,
    pub min_power: f64,
    pub start_inset: f64,
    pub end_inset: f64,
    pub smooth: bool,
    pub hide_from_others: bool,
    pub show_on_raid: bool,
    pub opaque_spark: bool,
    pub opaque_flash: bool,
    pub anchor_top: bool,
    pub force_percentage: bool,
    pub spark_under_frame: bool,
    pub flash_at_min_power: bool,
    pub fractional_counter: bool,
    pub animate_numbers: bool,
    pub attach_tooltip_to_bar: bool,
    pub name: Option<String>,
    pub tooltip: Option<String>,
    pub cost: Option<String>,
    pub textures: BTreeMap<u32, BarTexture>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BarTexture {
    pub file_id: u32,
    pub color: [f64; 4],
}

impl PowerBars {
    /// The maximum of the alternate power (type 10) of the player: 0 without a bar.
    pub fn player_maximum(&self) -> i32 {
        let bar = self.units.get("player").and_then(|id| self.bars.get(id));
        bar.map_or(0, |bar| bar.max_power)
    }
}
