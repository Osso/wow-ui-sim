//! Original Classic and Wrath `Blizzard_BarberShopUI` over the barber-chair styles.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

fn assert_flow_has_no_lua_errors(label: &str, script: &str) {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            script,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "wow-sim failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors(label, &stdout, &stderr);
}

/// `Classic/Blizzard_BarberShopUI.lua`: a changed style enables Accept, Accept wears it
/// and Cancel closes the chair.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn classic_barber_shop_changes_and_wears_a_hair_style() {
    assert_flow_has_no_lua_errors(
        "barber shop",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_BarberShopUI"))
        ShowUIPanel(BarberShopFrame)
        assert(BarberShopFrame:IsShown())
        local frame = BarberShopFrame
        assert(frame.HairStyleSelector.Category:GetText() == HAIR_NORMAL_STYLE)
        assert(not BarberShopFrameOkayButton:IsEnabled())
        frame.HairStyleSelector.Next:Click()
        assert(BarberShopFrameOkayButton:IsEnabled())
        assert(BarberShopBannerFrameCaption:GetText() == HAIR_NORMAL_STYLE .. " 2",
            BarberShopBannerFrameCaption:GetText())
        BarberShopFrameOkayButton:Click()
        assert(not BarberShopFrameOkayButton:IsEnabled())
        frame.HairStyleSelector.Prev:Click()
        BarberShopFrameResetButton:Click()
        assert(select(2, C_BarberShop.GetCustomizationTypeInfo(Enum.CharCustomizationType.Hair))
            == HAIR_NORMAL_STYLE .. " 2")
        BarberShopFrameCancelButton:Click()
        assert(not BarberShopFrame:IsShown())
        "#,
    );
}

/// `isCurrent` and `HasAnyChanges` both report a preview that differs.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn classic_barber_shop_previewed_style_is_a_change() {
    assert_flow_has_no_lua_errors(
        "barber shop changes",
        r#"
        local hair = Enum.CharCustomizationType.Hair
        local function differs()
            return select(3, C_BarberShop.GetCustomizationTypeInfo(hair))
        end
        assert(not differs() and not C_BarberShop.HasAnyChanges())
        C_BarberShop.CycleCharCustomization(hair, false)
        assert(differs() and C_BarberShop.HasAnyChanges())
        C_BarberShop.CycleCharCustomization(hair, true)
        assert(not differs() and not C_BarberShop.HasAnyChanges())
        "#,
    );
}

/// Wrath `Blizzard_BarberShopUI.lua`: a changed style has a price that Accept pays.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_barber_shop_charges_for_a_new_hair_style() {
    assert_flow_has_no_lua_errors(
        "wrath barber shop",
        r#"
        assert(LoadAddOn("Blizzard_BarberShopUI"))
        ShowUIPanel(BarberShopFrame)
        assert(BarberShopFrame:IsShown())
        assert(BarberShopFrameSelector1Category:GetText() == HAIR_NORMAL_STYLE)
        assert(BarberShopFrameSelector3Category:GetText() == FACIAL_HAIR_NORMAL)
        assert(BarberShopFrameOkayButton:IsEnabled() == 0)
        BarberShopFrameSelector1Next:Click()
        assert(BarberShopFrameOkayButton:IsEnabled() == 1)
        assert(GetBarberShopTotalCost() == 10000)
        local money = GetMoney()
        BarberShopFrameOkayButton:Click()
        if money >= 10000 then
            assert(GetMoney() == money - 10000)
            assert(GetBarberShopTotalCost() == 0)
        else
            assert(GetBarberShopTotalCost() == 10000)
        end
        BarberShopFrameSelector1Prev:Click()
        BarberShopFrameResetButton:Click()
        assert(GetBarberShopTotalCost() == 0 or money < 10000)
        BarberShopFrameCancelButton:Click()
        assert(not BarberShopFrame:IsShown())
        "#,
    );
}
