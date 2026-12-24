//! Retail 12.1.5.70783 Covenant and UiCovenantDisplayInfo observations.
use crate::lua_api::methods::{create_string, table_set};
use rilua::Val;
use rilua::vm::state::LuaState;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Display {
    id: i32,
    name: String,
    texture_kit: String,
    faction_id: u32,
    sounds: [u32; 10],
}

#[cfg(not(feature = "client-ptr"))]
const DISPLAYS_JSON: &str =
    include_str!("../../data/db2/retail-12.1.5.70783/covenant-display.json");
#[cfg(feature = "client-ptr")]
const DISPLAYS_JSON: &str = include_str!("../../data/db2/ptr-12.1.7.70493/covenant-display.json");

static DISPLAYS: LazyLock<Vec<Display>> = LazyLock::new(|| {
    serde_json::from_str(DISPLAYS_JSON)
        .expect("pinned Retail covenant display records must be valid")
});

const SOUND_FIELDS: [&str; 10] = [
    "celebrationSoundKit",
    "animaChannelSelectSoundKit",
    "animaChannelActiveSoundKit",
    "animaGemsFullSoundKit",
    "animaNewGemSoundKit",
    "animaReinforceSelectSoundKit",
    "upgradeTabSelectSoundKitID",
    "reservoirFullSoundKitID",
    "beginResearchSoundKitID",
    "renownFanfareSoundKitID",
];

pub(crate) fn publish(state: &mut LuaState, target: Val, covenant_id: i32) {
    let Some(display) = DISPLAYS.iter().find(|display| display.id == covenant_id) else {
        return;
    };
    let name = create_string(state, &display.name);
    let texture = create_string(state, &display.texture_kit);
    table_set(state, target, "name", name);
    table_set(state, target, "textureKit", texture);
    table_set(
        state,
        target,
        "factionID",
        Val::Num(display.faction_id.into()),
    );
    for (field, sound) in SOUND_FIELDS.into_iter().zip(display.sounds) {
        table_set(state, target, field, Val::Num(sound.into()));
    }
}
