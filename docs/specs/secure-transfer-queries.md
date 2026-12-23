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
`TakeMailMoney`. PTR also declares `GetVCPurchaseProductID`; its supplier is
INFERRED to be a host input, like the housing purchase quote.

Native mapping from secure-transfer state is INFERRED from the
`Blizzard_SecureTransferUI` consumer. Housing purchase members are out of scope.
