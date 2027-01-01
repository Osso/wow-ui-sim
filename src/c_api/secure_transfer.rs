pub(crate) use sim_system::c_api::secure_transfer::register;
pub(crate) use sim_system::c_api::secure_transfer::register_admin;
#[cfg(all(test, feature = "client-ptr"))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    // PTR 12.1.7 SecureTransferDocumentation.lua and Blizzard_SecureTransferUI.lua.
    const PTR_CONTRACT: &str = r#"
        assert(C_SecureTransfer.GetMailInfo == nil)
        CreateFrame("EditBox", "SendMailNameEditBox"):SetText("Alt")
        assert(C_SecureTransfer.GetMailSendInfo().target == "Alt")
        assert(C_SecureTransfer.ShouldShowTradeOfferWarning() == false)
        A_Admin.SetSecureTransferTradeOfferWarning(true)
        assert(C_SecureTransfer.ShouldShowTradeOfferWarning() == true)
        assert(C_TradeInfo.ShouldShowTradeOfferWarning() == true)
        assert(C_SecureTransfer.ShouldShowTradeRMTWarning() == false)
        assert(C_SecureTransfer.GetVCPurchaseProductID() == 0)
        for _, name in ipairs({ "GetMailReceiveInfo", "GetVCPurchaseProductID", "TakeMailMoney" }) do
            assert(type(C_SecureTransfer[name]) == "function", name)
        end
    "#;

    #[test]
    fn ptr_publishes_the_documented_members_over_simulator_state() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(PTR_CONTRACT)
            .expect("PTR secure transfer contract");
    }
}
