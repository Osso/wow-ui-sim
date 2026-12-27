//! `C_NamePlateManager` for the original nameplate unit frame of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::common::panel_fixtures::blizzard_ui_dir;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The simulator makes no nameplates, thus the test supplies the unit frame and its children.
/// The methods under test are those of `Blizzard_NamePlateUnitFrame.lua`.
const UNIT_FRAME: &str = r#"
    CompactUnitFrame_UpdateName = function() end
    local child = { SetIsSimplified = function(self, value) self.simplified = value end }
    unitFrame = setmetatable({
        unit = 'nameplate1',
        explicitIsMinion = false,
        explicitIsMinusMob = true,
        IsPlayer = function() return false end,
        IsFriend = function() return false end,
        AurasFrame = child,
        HealthBarsContainer = { healthBar = child },
        behindCameraIcon = { SetShown = function(self, shown) self.shown = shown end },
    }, { __index = NamePlateUnitFrameMixin })
"#;

fn unit_frame_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        simplifyMinusMobs = true
        CVarCallbackRegistry = {
            SetCVarCachable = function() end,
            GetCVarBitfieldIndex = function(_, name, index)
                assert(name == 'nameplateSimplifiedTypes')
                return simplifyMinusMobs and index == Enum.NamePlateSimplifiedType.MinusMob
            end,
        }
        "#,
    )
    .expect("CVar input");
    for file in [
        "Blizzard_NamePlateConstants.lua",
        "Blizzard_NamePlateUnitFrame.lua",
    ] {
        let path = blizzard_ui_dir().join("Blizzard_NamePlates").join(file);
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        env.exec(&source)
            .unwrap_or_else(|error| panic!("load {}: {error}", path.display()));
    }
    env.exec(UNIT_FRAME).expect("unit frame");
    env
}

fn is_simplified(env: &WowLuaEnv) -> bool {
    env.state()
        .borrow()
        .nameplate_configuration
        .simplified
        .contains("nameplate1")
}

#[test]
fn the_original_unit_frame_publishes_its_simplified_state() {
    let env = unit_frame_env();
    env.exec("unitFrame:UpdateIsSimplified(); assert(unitFrame.AurasFrame.simplified == true)")
        .expect("simplified minus mob");
    assert!(is_simplified(&env));
    env.exec(
        "simplifyMinusMobs = false; unitFrame:UpdateIsSimplified()
         assert(unitFrame.AurasFrame.simplified == false)",
    )
    .expect("full minus mob");
    assert!(!is_simplified(&env));
}

#[test]
fn the_original_unit_frame_reads_the_first_behind_camera_state() {
    let env = unit_frame_env();
    env.exec("unitFrame:UpdateBehindCamera(); assert(unitFrame.behindCameraIcon.shown == false)")
        .expect("in front of the camera");
    env.state()
        .borrow_mut()
        .nameplate_configuration
        .behind_camera
        .insert("nameplate1".into());
    env.exec(
        "unitFrame.isBehindCamera = nil; unitFrame:UpdateBehindCamera()
         assert(unitFrame.behindCameraIcon.shown == true)",
    )
    .expect("behind the camera");
}
