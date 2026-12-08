# Trade cursor money

**VERIFIED:** Forever `Blizzard_APIDocumentationGenerated/TradeInfoDocumentation.lua:11–15` declares `C_TradeInfo.AddTradeMoney`; lines 59–62 declare synchronous `PLAYER_TRADE_MONEY`. `Blizzard_UIPanels_Game.toc:116–117` selects `Mainline/TradeFrame.lua/xml`; Lua lines 231–273 handle cancellation, cursor drops and typed money. XML lines 455–460 register the money input for `PLAYER_TRADE_MONEY` and read the offer.

## Required simulator behavior

- **INFERRED:** A cursor deposit moves its copper into the active trade offer. Publish `PLAYER_TRADE_MONEY` after the cursor clears so the original money input reads the changed offer. Without an active trade, leave the cursor intact.
- **INFERRED:** Track copper already deducted from the wallet separately from the typed offer. On successful cancellation or closing, restore only the outstanding deposit and publish `PLAYER_MONEY`. A decrease in the offer returns any excess deposited copper; pickup of deposited copper transfers its custody to the cursor.
- **INFERRED:** A typed offer alone does not debit the wallet; cancellation must not credit it. Do not alter bag item rollback or the attachment model.

- **INFERRED (R88h210, Retail only):** While a trade is open, `GetMoney()` includes wallet, cursor, and deposited copper. Retail `Blizzard_UIPanels_Game_Mainline.toc:35–36` selects `Mainline/TradeFrame.lua:252–263`, where the whole offer is compared with `GetMoney() - GetCursorMoney()`. The projection does not credit the wallet or relax the bound for a typed offer.

**UNKNOWN:** Native wallet reservation policy, event ordering beyond the documented synchronous trade-money event, and server settlement.

## Tests

`tests/forever_visible_ui_16.rs::original_trade_cancel_restores_cursor_money` exercises the original incoming popup, TradeFrame mouse-up, Cancel button and money input with 12,345 and 23,456 copper.
