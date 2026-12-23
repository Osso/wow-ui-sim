//! The original Wrath display options read and change the cloak and helm state.
#![cfg(feature = "client-wrath")]

mod common;

#[test]
fn display_options_toggle_cloak_and_helm() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        for _, item in ipairs({ "Cloak", "Helm" }) do
            local button = _G["InterfaceOptionsDisplayPanelShow" .. item]
            local showing = _G["Showing" .. item]
            assert(showing() == 1 and button:GetValue() == "1", item .. " starts shown")
            button:SetValue("0")
            assert(showing() == nil and button:GetValue() == "0", item .. " is hidden")
            assert(not button:GetChecked(), item .. " is not checked")
            button:SetValue("1")
            assert(showing() == 1 and button:GetChecked(), item .. " is shown again")
        end
        "#,
    )
    .expect("cloak and helm options");
}
