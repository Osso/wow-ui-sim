/// One host-supplied entry from the UI cinematic catalog.
#[derive(Clone, Debug)]
pub struct UiCinematic {
    pub expansion: i32,
    pub movie_ids: Vec<i32>,
    pub button_up_atlas: String,
    pub button_down_atlas: String,
    pub title: Option<String>,
    pub disable_auto_play: bool,
    pub order_id: i32,
}
