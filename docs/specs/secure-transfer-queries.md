# Secure transfer queries (Retail)

`C_SecureTransfer` trade/mail members are published to the secure environment
only. The simulator models them over active trade and mail-compose state:

- `GetTradePartner()` returns the active trade target name, or nil.
- `ShouldShowTradeOfferWarning()` returns the host-supplied warning flag.
- `GetMailInfo()` returns `{target, sendMoney}` from the mail compose box.
- `AcceptTrade()` / `SendMail()` / `Cancel()` invoke the host trade/mail actions.

Native mapping from secure-transfer state is INFERRED from the
`Blizzard_SecureTransferUI` consumer. Housing purchase members are out of scope.
