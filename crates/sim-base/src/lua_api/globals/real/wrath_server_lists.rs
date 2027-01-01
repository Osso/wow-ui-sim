#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WrathServerLists {
    /// Members of the player's battleground team outside the raid of the player.
    pub team: Vec<TeamMember>,
    pub flags: Vec<Flag>,
    pub vehicles: Vec<Vehicle>,
    pub world_states: Vec<WorldState>,
}

/// A position in `[0, 1]` on one map. Another shown map does not list it.
pub trait OnMap {
    fn ui_map_id(&self) -> i32;
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TeamMember {
    #[serde(rename = "uiMapID")]
    ui_map_id: i32,
    pub x: f64,
    pub y: f64,
    pub name: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Flag {
    #[serde(rename = "uiMapID")]
    ui_map_id: i32,
    pub x: f64,
    pub y: f64,
    /// A file of `Interface\\WorldStateFrame`.
    pub texture: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Vehicle {
    #[serde(rename = "uiMapID")]
    ui_map_id: i32,
    pub x: f64,
    pub y: f64,
    pub name: String,
    /// A key of `VEHICLE_TEXTURES`.
    pub vehicle_type: String,
    #[serde(default)]
    pub orientation: f64,
    #[serde(default)]
    pub is_possessed: bool,
    /// The vehicle of the player; the map shows the player arrow for it.
    #[serde(default)]
    pub is_player: bool,
    #[serde(default = "alive")]
    pub is_alive: bool,
}

fn alive() -> bool {
    true
}

impl OnMap for TeamMember {
    fn ui_map_id(&self) -> i32 {
        self.ui_map_id
    }
}

impl OnMap for Flag {
    fn ui_map_id(&self) -> i32 {
        self.ui_map_id
    }
}

impl OnMap for Vehicle {
    fn ui_map_id(&self) -> i32 {
        self.ui_map_id
    }
}

/// The fields of `GetWorldStateUIInfo` in their order.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WorldState {
    /// 1 is an objective of a zone, which the option of the player can hide.
    pub ui_type: i32,
    /// 0 hidden, 1 shown, 2 with a flashing dynamic icon, 3 with the dynamic icon.
    pub state: i32,
    pub text: String,
    pub icon: String,
    pub dynamic_icon: String,
    pub tooltip: String,
    pub dynamic_tooltip: String,
    /// A key of `ExtendedUI`, as `CAPTUREPOINT`.
    pub extended_ui: String,
    pub extended_ui_states: [f64; 3],
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            ui_type: 0,
            state: 1,
            text: String::new(),
            icon: String::new(),
            dynamic_icon: String::new(),
            tooltip: String::new(),
            dynamic_tooltip: String::new(),
            extended_ui: String::new(),
            extended_ui_states: [0.0; 3],
        }
    }
}
