use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::duration_text;
use sim_data::garrison_buildings::Building as BuildingRow;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchitectSnapshot {
    pub level: u32,
    pub map_texture_kit: String,
    pub town_hall_x: f64,
    pub town_hall_y: f64,
    #[serde(flatten)]
    pub catalog: ArchitectCatalog,
    pub material_upgrade_cost: u32,
    pub gold_upgrade_cost: u32,
    pub can_upgrade: bool,
    pub spec_change_currency: Option<u32>,
    pub spec_change_cost: Option<u32>,
    #[serde(default)]
    pub owned_buildings: Vec<OwnedBuilding>,
    #[serde(default)]
    pub plots: Vec<Plot>,
    /// Buildings whose plans the player has.
    #[serde(default)]
    pub known_plans: Vec<u32>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct ArchitectCatalog {
    pub sizes: Vec<BuildingSize>,
    pub buildings: Vec<Building>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct BuildingSize {
    pub id: u32,
    pub name: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Building {
    #[serde(rename = "buildingID")]
    pub building_id: u32,
    #[serde(rename = "sizeID")]
    pub size_id: u32,
    pub name: String,
    pub(super) horde_name: Option<String>,
    pub icon: u32,
    pub description: String,
    pub rank: u32,
    #[serde(rename = "currencyID")]
    pub currency_id: u32,
    pub currency_qty: u32,
    pub gold_qty: u32,
    pub build_time: String,
    pub needs_plan: bool,
    pub(super) texture_kit: Option<String>,
    pub(super) horde_texture_kit: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedBuilding {
    #[serde(rename = "buildingID")]
    pub building_id: u32,
    pub ui_tab: u32,
    #[serde(rename = "plotID")]
    pub plot_id: u32,
    /// Server time at which the construction began.
    #[serde(default)]
    pub start_time: i64,
    /// The player has activated the finished building.
    #[serde(default = "already_active")]
    pub active: bool,
}

fn already_active() -> bool {
    true
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plot {
    pub id: u32,
    pub size: u32,
    #[serde(rename = "categoryID")]
    pub category_id: u32,
    pub x: f64,
    pub y: f64,
}

impl super::GarrisonLandingPage {
    pub fn owned_building_ids(&self) -> impl Iterator<Item = u32> {
        let owned = self.architect.iter();
        owned
            .flat_map(|snapshot| &snapshot.owned_buildings)
            .map(|building| building.building_id)
    }

    pub fn building_on_plot(&self, plot: u32) -> Option<u32> {
        let snapshot = self.architect.as_ref()?;
        let mut owned = snapshot.owned_buildings.iter();
        let building = owned.find(|building| building.plot_id == plot)?;
        Some(building.building_id)
    }
}

impl Building {
    /// INFERRED: a building needs its plan as long as the player does not know it.
    pub fn of_row(id: u32, row: &BuildingRow, known_plans: &[u32]) -> Option<Self> {
        let mut plots = garrison_catalogue::buildings()?.plot_buildings.iter();
        let size_id = plots.find(|link| link.building_id == id)?.plot_id;
        let kit = |name: &String| (!name.is_empty()).then(|| name.clone());
        Some(Self {
            building_id: id,
            size_id,
            name: row.alliance_name.clone(),
            horde_name: Some(row.horde_name.clone()),
            icon: row.icon,
            description: row.description.clone(),
            rank: row.level,
            currency_id: row.currency_id,
            currency_qty: row.currency_cost,
            gold_qty: row.gold_cost,
            build_time: duration_text(i64::from(row.build_seconds)),
            needs_plan: !known_plans.contains(&id),
            texture_kit: kit(&row.alliance_texture_kit),
            horde_texture_kit: kit(&row.horde_texture_kit),
        })
    }

    pub fn name(&self, horde: bool) -> &str {
        if horde {
            self.horde_name.as_deref().unwrap_or(&self.name)
        } else {
            &self.name
        }
    }

    pub fn kit(&self, horde: bool) -> Option<&str> {
        if horde {
            self.horde_texture_kit
                .as_deref()
                .or(self.texture_kit.as_deref())
        } else {
            self.texture_kit.as_deref()
        }
    }
}
