//! Hidden-panel update behavior for `Blizzard_ArtifactUI`.

use crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape;
use wow_ui_sim::lua_api::state::ArtifactInfo;

const ROOT: &str = "Blizzard_ArtifactUI";
const ARTIFACT_ICON: &str = "Interface/Icons/inv_sword_2h_artifactashbringer_d_01";

// ArtifactUI vendor handlers/templates do not ship in Wrath; modeled API probes stay enabled.
retail_ptr_forever_toc_fixture! {
/// INFERRED (clean room answer 311): the client does not have `C_ArtifactRelicForgeUI`, so
/// `Blizzard_ArtifactUI.lua:115` raises an error before it shows the panel.
#[test]
fn artifact_update_when_hidden_raises_the_stock_error() {
    with_blizzard_addon_smoke_shape(&[], &[], |env, _loaded| {
        seed_hidden_artifact_panel(env);
        load_artifact_ui(env);
        env.exec(HIDDEN_UPDATE_PROBE)
            .expect("the hidden update must stop at the missing relic forge query");
    });
}
}

fn seed_hidden_artifact_panel(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.viewed_artifact.info = Some(sample_artifact());
    state.viewed_artifact.total_purchased_ranks = 3;
    state.viewed_artifact.is_at_forge = true;
}

fn sample_artifact() -> ArtifactInfo {
    ArtifactInfo {
        item_id: 128_910,
        alt_item_id: 128_911,
        name: "Ashbringer".to_string(),
        icon: ARTIFACT_ICON.to_string(),
        total_xp: 12_500,
        points_spent: 3,
        quality: 6,
        artifact_appearance_id: 41,
        appearance_mod_id: 0,
        item_appearance_id: 0,
        alt_item_appearance_id: 0,
        alt_on_top: false,
        tier: 1,
        maxed: false,
        disabled: false,
        category: 1,
    }
}

fn load_artifact_ui(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    let (loaded, error): (bool, Option<String>) = env
        .eval(r#"return C_AddOns.LoadAddOn("Blizzard_ArtifactUI")"#)
        .expect("C_AddOns.LoadAddOn probe should run cleanly");
    assert!(
        loaded,
        "`{ROOT}` must load before hidden update probe; error={error:?}"
    );
}

const HIDDEN_UPDATE_PROBE: &str = r#"
assert(C_ArtifactRelicForgeUI == nil)
assert(not ArtifactFrame:IsShown(), "ArtifactFrame should start hidden")
local ok, message = pcall(ArtifactFrame.OnEvent, ArtifactFrame, "ARTIFACT_UPDATE", false)
assert(not ok and message:find("C_ArtifactRelicForgeUI", 1, true), tostring(message))
assert(not ArtifactFrame:IsShown(), "ArtifactFrame should stay hidden")
"#;
