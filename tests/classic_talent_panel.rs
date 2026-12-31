//! The original talent frame of the client shows the class trees and learns talents.
//! Names, icons and ranks are the Talent DB2 rows of each client for a Paladin.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::WowLuaEnv;

/// Seeded Paladin: level 70 on Wrath, level 60 on Era and Anniversary.
const POINTS: u32 = if cfg!(feature = "client-wrath") {
    61
} else {
    51
};
/// Values of `CHARACTER_POINTS_CHANGED` for one learned rank.
const CHANGE: &str = if cfg!(feature = "client-wrath") {
    "-1,0"
} else {
    "-1"
};
/// Holy talent button of a tier-1 talent with five ranks.
const FIRST_TIER: (u32, &str) = if cfg!(feature = "client-wrath") {
    (1, "Spiritual Focus")
} else {
    (7, "Divine Intellect")
};
/// Holy talent button of a tier-2 talent, locked without five points.
const SECOND_TIER: u32 = if cfg!(feature = "client-wrath") { 5 } else { 1 };

/// First talent icon of the Holy, Protection and Retribution trees.
/// Wrath `GetTexture` gives the path of a file.
const ICONS: [&str; 3] = if cfg!(feature = "client-wrath") {
    [
        r"[[Interface\Icons\Spell_Arcane_Blink]]",
        r"[[Interface\Icons\Ability_Defend]]",
        r"[[Interface\Icons\Spell_Holy_FistOfJustice]]",
    ]
} else {
    ["135736", "132110", "135906"]
};

fn open_talents() -> WowLuaEnv {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(
        r#"
        SetCVar("previewTalents", "0")
        SetCVar("previewTalentsOption", "0")
        ToggleTalentFrame()
        assert(PlayerTalentFrame:IsVisible(), "talent frame opens")
    "#,
    )
    .expect("original talent frame");
    env
}

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "{errors:?}");
}

fn check(env: &WowLuaEnv, lua: &str) {
    let (button, name) = FIRST_TIER;
    let code = lua
        .replace("%POINTS%", &POINTS.to_string())
        .replace("%CHANGE%", CHANGE)
        .replace("ICON_HOLY", ICONS[0])
        .replace("ICON_PROTECTION", ICONS[1])
        .replace("ICON_RETRIBUTION", ICONS[2])
        .replace("FIRST_BUTTON", &format!("PlayerTalentFrameTalent{button}"))
        .replace("FIRST_NAME", name)
        .replace(
            "SECOND_BUTTON",
            &format!("PlayerTalentFrameTalent{SECOND_TIER}"),
        );
    env.exec(&code).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn talent_frame_shows_the_paladin_trees() {
    let env = open_talents();
    check(
        &env,
        r#"
        assert(GetNumTalentTabs() == 3)
        assert(PlayerTalentFrameTab1:GetText() == "Holy")
        assert(PlayerTalentFrameTab2:GetText() == "Protection")
        assert(PlayerTalentFrameTab3:GetText() == "Retribution")
        assert(GetUnspentTalentPoints() == %POINTS%)
        assert(PlayerTalentFrameTalent1:IsVisible())
        assert(PlayerTalentFrameTalent1IconTexture:GetTexture() == ICON_HOLY)
        PlayerTalentFrameTab3:Click()
        assert(PlayerTalentFrameTalent1IconTexture:GetTexture() == ICON_RETRIBUTION)
        PlayerTalentFrameTab2:Click()
        assert(PlayerTalentFrameTalent1IconTexture:GetTexture() == ICON_PROTECTION)
    "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn clicking_a_talent_learns_one_rank_within_the_tier_rules() {
    let env = open_talents();
    check(
        &env,
        r#"
        local changes = {}
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("CHARACTER_POINTS_CHANGED")
        watcher:SetScript("OnEvent", function(_, _, ...) changes[#changes + 1] = strjoin(",", tostringall(...)) end)

        SECOND_BUTTON:Click()
        assert(GetUnspentTalentPoints() == %POINTS%, "tier 2 needs five points")
        assert(#changes == 0)

        for _ = 1, 6 do FIRST_BUTTON:Click() end
        assert(_G[FIRST_BUTTON:GetName() .. "Rank"]:GetText() == "5", "five ranks at most")
        assert(GetUnspentTalentPoints() == %POINTS% - 5)
        assert(#changes == 5 and changes[1] == "%CHANGE%", tostring(changes[1]))

        SECOND_BUTTON:Click()
        assert(GetUnspentTalentPoints() == %POINTS% - 6, "tier 2 is open")
        assert(_G[SECOND_BUTTON:GetName() .. "Rank"]:GetText() == "1")
    "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn preview_points_are_learned_only_after_confirmation() {
    let env = open_talents();
    check(
        &env,
        r#"
        SetCVar("previewTalents", "1")
        SetCVar("previewTalentsOption", "1")
        PlayerTalentFrame_Refresh()
        local rank = _G[FIRST_BUTTON:GetName() .. "Rank"]

        FIRST_BUTTON:Click()
        FIRST_BUTTON:Click()
        assert(rank:GetText() == "2")
        assert(GetGroupPreviewTalentPointsSpent(false, 1) == 2)
        assert(GetUnspentTalentPoints() == %POINTS%, "preview spends nothing")
        FIRST_BUTTON:Click("RightButton")
        assert(rank:GetText() == "1")

        assert(PlayerTalentFrameLearnButton:IsVisible())
        PlayerTalentFrameLearnButton:Click()
        assert(GetUnspentTalentPoints() == %POINTS%, "the dialog has not been accepted")
        StaticPopup1Button1:Click()
        assert(GetUnspentTalentPoints() == %POINTS% - 1)
        assert(GetGroupPreviewTalentPointsSpent(false, 1) == 0)
        assert(rank:GetText() == "1")
    "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn talent_tooltip_names_the_talent_and_its_rank() {
    let env = open_talents();
    check(
        &env,
        r#"
        local function hover()
            FIRST_BUTTON:GetScript("OnEnter")(FIRST_BUTTON)
            return GameTooltipTextLeft1:GetText(), GameTooltipTextLeft2:GetText()
        end
        local name, rank = hover()
        assert(name == "FIRST_NAME" and rank == "Rank 0/5", tostring(name) .. " " .. tostring(rank))
        FIRST_BUTTON:Click()
        name, rank = hover()
        assert(rank == "Rank 1/5", tostring(rank))
    "#,
    );
    assert_no_lua_errors(&env);
}

#[test]
fn trainer_dialog_gives_the_points_back_for_its_price() {
    let env = open_talents();
    check(
        &env,
        r#"
        A_Admin.SetManualClock(100)
        for _ = 1, 3 do FIRST_BUTTON:Click() end
        A_Admin.SetMoney(20000)
        A_Admin.FireEvent("CONFIRM_TALENT_WIPE", 5000, 1)
        assert(not CheckTalentMasterDist())
        A_Admin.AdvanceTime(.1)
        assert(not StaticPopup_FindVisible("CONFIRM_TALENT_WIPE"), "no trainer is near")
        ConfirmTalentWipe()
        assert(GetMoney() == 20000 and GetUnspentTalentPoints() == %POINTS% - 3)

        A_Admin.SetTalentMasterInRange(true)
        A_Admin.FireEvent("CONFIRM_TALENT_WIPE", 5000, 1)
        A_Admin.AdvanceTime(.1)
        assert(StaticPopup_FindVisible("CONFIRM_TALENT_WIPE") == StaticPopup1)
        StaticPopup1Button1:Click()
        assert(not StaticPopup_FindVisible("CONFIRM_TALENT_WIPE"))
        assert(GetMoney() == 15000 and GetUnspentTalentPoints() == %POINTS%)
        assert(_G[FIRST_BUTTON:GetName() .. "Rank"]:GetText() == "0")
        ConfirmTalentWipe()
        assert(GetMoney() == 15000, "one offer is one reset")
    "#,
    );
    assert_no_lua_errors(&env);
}
