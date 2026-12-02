# Camelot visible UI audit 8

Seven producer defects from the original 70707 UI. R88h149 verifies the selected consumers and numeric purchase completion payload, but not native transaction settlement or resource transition order.

## Producer boundaries

- [Loot item claims](../../specs/loot-claim.md): An item claim must transfer the supplied stack into an available player bag before clearing its original loot slot.
- [Inbox payload claims](../../specs/mail-claim.md): An attachment claim must transfer the supplied item and count into a player bag; a money claim must credit the supplied copper balance before clearing the source. A failed bag insertion retains the attachment.
- [Auction item buyout](../../specs/auction-item-buyout.md): A successful buyout must debit the buyout price, remove the purchased item search record, deliver its item/count by mail, and publish the matching numeric auction ID after the original confirmation registers for completion.
- [Primary class and form power](../../specs/unit-primary-power.md): Warrior and Bear display Rage; Rogue and Cat display Energy. Druid outside those forms displays Mana. The simulated prior pools are retained when the displayed resource changes.
- [Trade slot notification](../../specs/trade-slot-notification.md): A successful player item placement must publish TRADE_PLAYER_ITEM_CHANGED with the one-based slot after the model changes.
- [Guild bank item withdrawal](../../specs/guild-bank-item-withdrawal.md): Right-click withdrawal must transfer the supplied stack into player bags, consume one permitted stack withdrawal, and retain the source if storage is unavailable.
- [Spell description alternatives](../../specs/spell-description-alternatives.md): The compound alternatives in spell 19750 must render exactly one of the two numeric expressions, never their concatenation.

INFERRED: local inventory receipt uses an empty general bag slot, auction mail is immediate, and class/form resource pools retain their previous supplied values. The compound description selects one branch; R88h149 establishes neither native predicate meanings nor live heal scaling.

The first exact loot replay exposed the original scroll-box row identity mismatch: clearing slot 1 must not renumber the visible slot 2. The local backlog retains cleared slot indices until close/exhaustion. The first corrected CLI power captures then exposed the shipped scenario incorrectly overwriting the selected resource capacity with the authored Mana fixture; that fixture now fills only the Mana pool.

## Sources

- Pinned Forever 70707 original UI: LootFrame, MailFrame, AuctionHouseFrame, UnitFrame, TradeFrame, GuildBankUI and ActionButton.
- R88h149 native evidence request: original UI selected consumers, comparison catalogs, and native-unknown settlement limits.

## See Also

- [[retail-visible-ui-audit9]]
- [[forever-visible-ui-audit7]]
- [[consumer-selection-and-red-proof]]
