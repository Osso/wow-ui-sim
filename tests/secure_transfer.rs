//! `C_SecureTransfer` of Mists, Era and Anniversary: `docs/specs/secure-transfer-queries.md`.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn the_trade_members_use_the_running_trade() {
    let env = env();
    env.exec(
        r#"
        assert(C_SecureTransfer.GetTradePartner() == nil)
        assert(C_SecureTransfer.ShouldShowTradeOfferWarning() == false)
        InitiateTrade("Jaina")
        assert(C_SecureTransfer.GetTradePartner() == "Jaina")
        A_Admin.SetSecureTransferTradeOfferWarning(true)
        assert(C_SecureTransfer.ShouldShowTradeOfferWarning())
        assert(C_TradeInfo.ShouldShowTradeOfferWarning())
        C_SecureTransfer.AcceptTrade()
        "#,
    )
    .unwrap();
    let accepted = |env: &WowLuaEnv| {
        let sim = env.state().borrow();
        sim.active_trade.as_ref().map(|trade| trade.player_accepted)
    };
    assert_eq!(accepted(&env), Some(true));
    env.exec("C_SecureTransfer.Cancel()").unwrap();
    assert_eq!(accepted(&env), None);
}

#[test]
fn the_mail_members_use_the_mail_that_is_written() {
    env()
        .exec(
            r#"
            CreateFrame("EditBox", "SendMailNameEditBox"):SetText("Alt-Illidan")
            A_Admin.SetMoney(20000)
            SetSendMailMoney(12345)
            local info = C_SecureTransfer.GetMailInfo()
            assert(info.target == "Alt-Illidan" and info.sendMoney == 12345, info.sendMoney)
            local sent = 0
            function SendMailFrame_SendMail() sent = sent + 1 end
            C_SecureTransfer.SendMail()
            assert(sent == 1)
            "#,
        )
        .unwrap();
}

#[test]
fn the_housing_members_do_not_exist() {
    env()
        .exec(
            r#"
            for _, name in ipairs({ "CompleteHousingPurchase", "GetHousingPurchaseCost", "_state" }) do
                assert(rawget(C_SecureTransfer, name) == nil, name)
            end
            "#,
        )
        .unwrap();
}
