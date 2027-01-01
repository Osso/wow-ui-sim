#[derive(Clone, Debug)]
pub struct Graveyard {
    pub area_poi_id: u32,
    pub x: f64,
    pub y: f64,
    pub name: String,
    pub texture_index: u32,
    pub graveyard_id: u32,
    pub selectable: bool,
}
