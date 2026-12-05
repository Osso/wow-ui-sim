#![cfg(feature = "client-wowforever")]

#[test]
fn original_currency_confirm_moves_two_distinct_balances() {
    for (source, expected) in [(100, 79), (200, 159)] {
        let env = crate::common::forever_game_env();
        env.exec(&OPEN_TRANSFER.replace("SOURCE_QUANTITY", &source.to_string()))
            .unwrap();
        env.exec(&CONFIRM_TRANSFER.replace("EXPECTED_CREDIT", &expected.to_string()))
            .unwrap();
    }
}

const OPEN_TRANSFER: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetAccountCurrencyTransferEnabled(true)
    A_Admin.SetCurrencyTransferRules(1792,{award_condition_met=true,quantity_cap_reached=false,weekly_cap_reached=false})
    ToggleCharacter('TokenFrame')
    A_Admin.AdvanceTime(0.1)
    A_Admin.AdvanceTime(0.1)
    local row = assert(TokenFrame.ScrollBox:FindFrameByPredicate(function(_,data) return data.currencyID == 1792 end))
    row:Click('LeftButton')
    A_Admin.SetAccountCharacterCurrencyData(1792,{{characterGUID='Player-2-00000002',characterName='Audit Source',fullCharacterName='Audit Source-Realm',quantity=SOURCE_QUANTITY}})
    A_Admin.CompleteAccountCurrencyData()
    local detail = TokenFrame.DetailFrame or TokenDetailFrame
    if not detail then
        local f = EnumerateFrames()
        while f and not f.CurrencyTransferToggleButton do f = EnumerateFrames(f) end
        detail = f
    end
    assert(detail.CurrencyTransferToggleButton:IsVisible())
    detail.CurrencyTransferToggleButton:Click('LeftButton')
    assert(CurrencyTransferMenu:IsVisible())
"#;

const CONFIRM_TRANSFER: &str = r#"
    local id = 1792
    local content = CurrencyTransferMenu.Content
    local selector = content.AmountSelector
    selector.MaxQuantityButton:Click('LeftButton')
    A_Admin.AdvanceTime(1)
    selector.InputBox:SetFocus()
    selector.InputBox:ClearFocus()
    A_Admin.AdvanceTime(0.1)
    local amount = EXPECTED_CREDIT
    assert(content.ConfirmButton:IsEnabled() and tonumber(selector.InputBox:GetText()) == amount)
    local initial = C_CurrencyInfo.GetCurrencyInfo(id).quantity
    local cost = C_CurrencyInfo.GetCostToTransferCurrency(id, amount)
    local source = CurrencyTransferMenu:GetSourceCharacterCurrencyQuantity()
    content.ConfirmButton:Click('LeftButton')
    assert(not C_CurrencyInfo.IsCurrencyTransferInProgress())
    assert(C_CurrencyInfo.GetCurrencyInfo(id).quantity == initial + amount)
    assert(C_CurrencyInfo.FetchCurrencyDataFromAccountCharacters(id)[1].quantity == source - cost)
    assert(not CurrencyTransferMenu:IsVisible() or not content.ConfirmButton:IsEnabled(), 'original menu did not receive completion')
"#;

#[test]
fn original_currency_log_renders_readiness_and_supplied_history() {
    let env = crate::common::forever_game_env();
    env.exec(include_str!("fixtures/forever_currency_log.lua")).unwrap();
}
