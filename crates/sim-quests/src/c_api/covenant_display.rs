//! `C_Covenants.GetCovenantIDs` and `GetCovenantData`: every row of the client table Covenant.
//! The records come from `tools/gen_covenant_display.py`. VERIFIED on Retail, PTR and Forever
//! (clean-room 416): no filter and no player data; Mists does not have these functions.
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{create_string, create_table, table_set};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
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

#[cfg(feature = "client-retail")]
const DISPLAYS_JSON: &str =
    include_str!("../../../../data/db2/retail-12.1.5.70783/covenant-display.json");
#[cfg(feature = "client-ptr")]
const DISPLAYS_JSON: &str =
    include_str!("../../../../data/db2/ptr-12.1.7.70493/covenant-display.json");
#[cfg(feature = "client-wowforever")]
const DISPLAYS_JSON: &str =
    include_str!("../../../../data/db2/wowforever-1.60.1.70707/covenant-display.json");

static DISPLAYS: LazyLock<Vec<Display>> = LazyLock::new(|| {
    serde_json::from_str(DISPLAYS_JSON).expect("pinned covenant records must be valid")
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

pub const METHODS: &[(&str, rilua::vm::closure::RustFn)] = &[
    ("GetCovenantData", get_covenant_data),
    ("GetCovenantIDs", get_covenant_ids),
];

/// One array from 1 to n. INFERRED: ascending ID order.
fn get_covenant_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = create_table(state);
    state.push(ids);
    for (index, display) in (1..).zip(DISPLAYS.iter()) {
        set_table_array(state, ids, index, Val::Num(display.id.into()));
    }
    Ok(1)
}

/// A table for each ID of `GetCovenantIDs`, one nil for another one.
fn get_covenant_data(state: &mut LuaState) -> LuaResult<u32> {
    let id = match stack_val(state, 1) {
        Val::Num(value) if value.is_finite() => value as i32,
        _ => 0,
    };
    let Some(display) = DISPLAYS.iter().find(|display| display.id == id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let covenant = create_table(state);
    state.push(covenant);
    publish(state, covenant, display);
    Ok(1)
}

fn publish(state: &mut LuaState, target: Val, display: &Display) {
    let name = create_string(state, &display.name);
    table_set(state, target, "name", name);
    let texture = create_string(state, &display.texture_kit);
    table_set(state, target, "textureKit", texture);
    table_set(state, target, "ID", Val::Num(display.id.into()));
    let faction = Val::Num(display.faction_id.into());
    table_set(state, target, "factionID", faction);
    for (field, sound) in SOUND_FIELDS.into_iter().zip(display.sounds) {
        table_set(state, target, field, Val::Num(sound.into()));
    }
    let soulbinds = create_table(state);
    table_set(state, target, "soulbindIDs", soulbinds);
    for (index, soulbind) in (1..).zip(soulbind_ids(display.id)) {
        set_table_array(state, soulbinds, index, Val::Num(soulbind.into()));
    }
}

/// The IDs of the `C_Soulbinds` model, three for each Shadowlands covenant. They are not the IDs
/// of the client table Soulbind.
fn soulbind_ids(covenant: i32) -> std::ops::Range<i32> {
    match covenant {
        1..=4 => covenant * 3 - 2..covenant * 3 + 1,
        _ => 0..0,
    }
}
