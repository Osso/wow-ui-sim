# Secure transfer queries (Retail, PTR, WoW Forever)

`C_SecureTransfer` trade/mail members are published to the secure environment
only. The simulator models them over active trade and mail-compose state:

- `GetTradePartner()` returns the active trade target name, or nil.
- `ShouldShowTradeOfferWarning()` returns the host-supplied warning flag.
- `GetMailInfo()` returns `{target, sendMoney}` from the mail compose box.
- `AcceptTrade()` / `SendMail()` / `Cancel()` invoke the host trade/mail actions.

PTR 12.1.7 and WoW Forever declare no `GetMailInfo`. They publish
`GetMailSendInfo` (`{target, sendMoney}`), `GetMailReceiveInfo`
(`{sender, money}` of the open message), `ShouldShowTradeRMTWarning` and
`TakeMailMoney`. PTR also declares `GetVCPurchaseProductID`: the first product of
the pending virtual-currency purchase, 0 for none; `Cancel()` and
`CompleteHousingPurchase()` drop it (VERIFIED, clean-room request 97).
`C_CatalogShop.ConfirmVCProductPurchase` sets it ([ptr-functions.md](ptr-functions.md)).

Native mapping from secure-transfer state is INFERRED from the
`Blizzard_SecureTransferUI` consumer. Housing purchase members are out of scope.
