use super::{open_env, run};

#[test]
fn the_arena_registrar_opens_and_closes_with_its_vendor() {
    let env = open_env();
    run(
        &env,
        r#"
        ClosedCount = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("PETITION_VENDOR_CLOSED")
        watcher:SetScript("OnEvent", function() ClosedCount = ClosedCount + 1 end)
        ClosePetitionVendor()
        assert(ClosedCount == 0, "no vendor was open")
        A_Admin.OpenPetitionVendor()
        assert(ArenaRegistrarFrame:IsVisible())
        ClosePetitionVendor()
        assert(not ArenaRegistrarFrame:IsShown())
        assert(ClosedCount == 1, ClosedCount)
        A_Admin.OpenPetitionVendor()
        HideUIPanel(ArenaRegistrarFrame)
        assert(ClosedCount == 2, ClosedCount)
        "#,
    );
}
