#![cfg(not(modern_retail_api))]
//! `docs/specs/native-name-gate.md`: the `C_*` names that an older client does not have.

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const SAMPLE: &str = "return table.concat({
    tostring(C_TooltipInfo), tostring(__secureenv.C_TooltipInfo),
    tostring(C_Covenants), tostring(C_ClickBindings), type(C_Timer) }, ' ')";

fn assert_absent(env: &WowLuaEnv) {
    let found: String = env.eval(SAMPLE).unwrap();
    // Wrath: there is no evidence for the other names.
    let expected = match ACTIVE {
        ClientProfile::Wrath => "nil nil table: table: table",
        _ => "nil nil nil nil table",
    };
    let kinds: Vec<_> = found
        .split(' ')
        .filter(|word| !word.starts_with("0x"))
        .collect();
    assert_eq!(kinds.join(" "), expected);
    let artifact: String = env.eval("return type(C_ArtifactUI)").unwrap();
    let expected = if ACTIVE == ClientProfile::Mists {
        "nil"
    } else {
        "table"
    };
    assert_eq!(artifact, expected);
}

#[test]
fn an_older_client_has_no_later_namespace_before_and_after_the_stock_files() {
    assert_absent(&WowLuaEnv::new().unwrap());
    assert_absent(&setup_full_env());
}

#[test]
fn the_tooltip_methods_work_without_the_global() {
    let env = setup_full_env();
    let title: String = env
        .eval(
            "assert(C_TooltipInfo == nil)
             GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
             GameTooltip:SetHyperlink('item:6948')
             return GameTooltipTextLeft1:GetText()",
        )
        .unwrap();
    assert_eq!(title, "Hearthstone");
}
