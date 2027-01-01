/// The spell that the server puts on the world map. The host supplies it.
#[derive(Clone, Copy, Debug)]
pub struct WorldMapSpell {
    pub spell_id: u32,
    pub visual_kit_id: Option<u32>,
}
