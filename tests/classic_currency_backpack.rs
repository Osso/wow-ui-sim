//! The original Era and Anniversary token UI lists the supplied currencies and shows the
//! watched ones below the backpack.
#![cfg(any(feature = "client-era", feature = "client-anniversary"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::globals::real::wrath_currency::{CurrencyCategory, CurrencyToken};

const ICON: &str = "Interface\\Icons\\INV_Misc_Token_ArgentDawn";

fn token(name: &str, count: i32, item_id: i32, watched: bool) -> CurrencyToken {
    CurrencyToken {
        name: name.into(),
        count,
        item_id: Some(item_id),
        watched,
        extra_currency_type: 0,
        icon: ICON.into(),
    }
}

#[test]
fn token_ui_reads_the_supplied_currencies() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_TokenUI"]);
    env.exec("OpenBag(0); BackpackTokenFrame_Update(); ManageBackpackTokenFrame(); assert(not BackpackTokenFrame:IsShown(), 'no currency by default')")
        .unwrap();
    env.state().borrow_mut().wrath_currency.categories = vec![CurrencyCategory {
        name: "Player vs. Player".into(),
        expanded: true,
        currencies: vec![
            token("Warsong Gulch Mark", 12, 20558, true),
            token("Arathi Basin Mark", 100_001, 20559, false),
        ],
    }];
    env.exec(TOKEN_UI).expect("token UI");
}

const TOKEN_UI: &str = r##"
    TokenFrame_Update()
    local rows = TokenFrameContainer.buttons
    assert(GetCurrencyListSize() == 3 and rows[1]:GetText() == "Player vs. Player")
    assert(rows[2].name:GetText() == "Warsong Gulch Mark" and rows[2].count:GetText() == "12")
    assert(rows[2].itemID == 20558 and rows[2].check:IsShown() and not rows[3].check:IsShown())

    BackpackTokenFrame_Update()
    ManageBackpackTokenFrame()
    assert(BackpackTokenFrame:IsVisible(), "the watched currency opens the frame")
    assert(BackpackTokenFrameToken1.itemID == 20558 and BackpackTokenFrameToken1.count:GetText() == "12")
    assert(BackpackTokenFrameToken1.icon:GetTexture() == rows[2].icon:GetTexture())
    assert(not BackpackTokenFrameToken2:IsShown())

    SetCurrencyBackpack(3, 1)
    BackpackTokenFrame_Update()
    assert(GetNumWatchedTokens() == 2 and BackpackTokenFrameToken2.itemID == 20559)
    assert(BackpackTokenFrameToken2.count:GetText() == "*", "more than five digits")

    assert(select("#", GetCurrencyListInfo(1)) == 5 and select("#", GetCurrencyListInfo(2)) == 12)
    assert(select(8, GetCurrencyListInfo(2)) == 0 and select(9, GetCurrencyListInfo(2)) == false)
    assert(select("#", GetCurrencyListInfo(0)) == 0 and select("#", GetCurrencyListInfo(4)) == 0)
    assert(select("#", GetBackpackCurrencyInfo(3)) == 4 and GetBackpackCurrencyInfo(3) == nil)
    assert(select("#", GetBackpackCurrencyInfo(0)) == 4)

    TokenButton_OnClick(rows[1])
    assert(GetCurrencyListSize() == 1 and not rows[2]:IsShown(), "the category closes")
    assert(GetBackpackCurrencyInfo(1) == "Warsong Gulch Mark", "a closed category keeps its watches")
"##;
