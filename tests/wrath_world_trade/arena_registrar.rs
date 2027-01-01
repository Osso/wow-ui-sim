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

#[test]
fn a_signed_charter_founds_a_team_with_the_chosen_banner() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(80)
        A_Admin.SetMoney(1000000)
        A_Admin.OpenPetitionVendor()
        assert(not RegistrationText:IsShown(), "no charter")
        ArenaRegistrar_ShowPurchaseFrame(ArenaRegistrarButton1)
        assert(ArenaRegistrarPurchaseFrame:IsShown() and ArenaRegistrarMoneyFrame.staticMoney == 800000)
        BuyPetition(1, "Gate Crashers")
        assert(GetMoney() == 200000 and GetItemCount(23560) == 1)
        TurnInArenaPetition(2, 1, 1, 1, 7, 1, 1, 1, 3, 1, 1, 1)
        assert(not GetArenaTeam(1), "one signature is missing")
        A_Admin.SignArenaCharter(2, {name = "Zala", level = 80, classID = 2, online = true, played = 0,
            won = 0, seasonPlayed = 0, seasonWon = 0, rating = 0})
        HideUIPanel(ArenaRegistrarFrame)
        A_Admin.OpenPetitionVendor()
        assert(RegistrationText:IsShown() and ArenaRegistrarButton4:IsShown(), "filled charter")
        ArenaRegistrar_TurnInPetition(ArenaRegistrarButton4)
        local r, g, b = PVPBannerFrameStandardBanner:GetVertexColor()
        local emblem = PVPBannerFrameStandardEmblem.id
        PVPBannerFrameAcceptButton:Click()
        local team = {GetArenaTeam(1)}
        assert(team[1] == "Gate Crashers" and team[3] == 0, "a new team without rating")
        assert(team[12] == r and team[13] == g and team[14] == b and team[15] == emblem, "banner")
        assert(IsArenaTeamCaptain(1) and GetArenaTeamRosterInfo(1, 2) == "Zala")
        assert(GetItemCount(23560) == 0 and not HasFilledPetition(), "the charter is gone")
        BuyPetition(1, "Second Team")
        assert(GetItemCount(23560) == 0, "one team of each size")
        "#,
    );
}

#[test]
fn a_used_charter_opens_its_window_with_the_signatures() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(80)
        A_Admin.SetMoney(2000000)
        BuyPetition(2, "Gate Crashers")
        local function use_charter()
            for bag = 0, 4 do
                for slot = 1, GetContainerNumSlots(bag) do
                    if GetContainerItemID(bag, slot) == 23561 then return UseContainerItem(bag, slot) end
                end
            end
            error("no charter in the bags")
        end
        local function sign(name)
            A_Admin.SignArenaCharter(3, {name = name, level = 80, classID = 2, online = true, played = 0,
                won = 0, seasonPlayed = 0, seasonWon = 0, rating = 0})
        end
        use_charter()
        assert(PetitionFrame:IsShown() and PetitionFrameRequestButton:IsShown())
        assert(PetitionFrameCharterName:GetText() == "Gate Crashers, " .. format(PVP_TEAMSIZE, 3, 3))
        assert(PetitionFrameMasterName:GetText() == UnitName("player"))
        assert(PetitionFrameMemberName1:GetText() == NOT_YET_SIGNED)
        sign("Zala")
        assert(PetitionFrameMemberName1:GetText() == "Zala", "the open window shows the signature")
        assert(PetitionFrameMemberName2:GetText() == NOT_YET_SIGNED)
        RenamePetition("Wall Breakers")
        HideUIPanel(PetitionFrame)
        assert(not GetPetitionInfo(), "closed")
        sign("Aster")
        assert(not PetitionFrame:IsShown() and not pcall(sign, "Birch"), "a full charter")
        use_charter()
        assert(PetitionFrameMemberName2:GetText() == "Aster" and PetitionFrameRequestButton:IsEnabled() == 0)
        TurnInArenaPetition(3, 1, 1, 1, 7, 1, 1, 1, 3, 1, 1, 1)
        assert(GetArenaTeam(2) == "Wall Breakers", "the new name")
        "#,
    );
}

#[test]
fn a_destroyed_charter_is_no_filled_charter() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(80)
        A_Admin.SetMoney(1000000)
        BuyPetition(1, "Gate Crashers")
        A_Admin.SignArenaCharter(2, {name = "Zala", level = 80, classID = 2, online = true, played = 0,
            won = 0, seasonPlayed = 0, seasonWon = 0, rating = 0})
        assert(HasFilledPetition())
        for bag = 0, 4 do
            for slot = 1, GetContainerNumSlots(bag) do
                if GetContainerItemID(bag, slot) == 23560 then PickupContainerItem(bag, slot) end
            end
        end
        DeleteCursorItem()
        assert(GetItemCount(23560) == 0 and not HasFilledPetition())
        TurnInArenaPetition(2, 1, 1, 1, 7, 1, 1, 1, 3, 1, 1, 1)
        assert(not GetArenaTeam(1), "no charter, no team")
        "#,
    );
}
