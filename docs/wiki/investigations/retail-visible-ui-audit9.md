# Retail visible UI audit 9: producer boundaries

Two lanes fixed this audit: ui-fix-25 (ranks 4, 5, 11, 13–15, below) and ui-fix-24 (inventory and copper transactions, last section).

The 70783 original consumers expose six producer failures in this lane. No Blizzard files are changed. The other audit ranks belong to a separate lane.

## Content

| Rank | Original consumer and failure | Producer boundary |
|---:|---|---|
| 4 | `Blizzard_PlayerSpells.toc:21` selects `ClassTalents/Blizzard_ClassTalentsFrame.lua:1133–1155`; Apply entered pending visuals but called an unpublished endpoint. | The active working and committed rank maps live in `TalentState`. Retail uses the same combat commit producer as Forever and retains the distinct optional saved destination. `TRAIT_CONFIG_UPDATED` carries the working ID. The local settlement timing is INFERRED. |
| 5 | `Blizzard_ChallengesUI_Mainline.toc:4–5` selects the receptacle and `Mainline/Blizzard_ChallengesUI.lua:721–725`; Activate called a missing endpoint. | The selected owned key supplies challenge map, level and affixes. The shared run applicator publishes state before `CHALLENGE_MODE_START`. Only the simulated start is modeled; consumption, countdown and native replies remain unknown (R88h154). |
| 11 | `Blizzard_PlayerSpells.toc:12,21` selects `Blizzard_ClassTalentLoadoutCreateDialog.lua:19–26` and the class frame callback at `:501–523`; Save closed before a row was created. | `RequestNewConfig` copies the current working state, reserves an ID, and publishes a populated combat config on the next UI tick. The original event handler refreshes and selects the row. Snapshot and reply timing are INFERRED. |
| 13 | `Blizzard_UnitFrame_Mainline.toc:42` selects `Mainline/EssenceFramePlayer.lua:8–43`; an absent partial-power getter stopped the pip update. The host power setter also wrote Essence to the primary pool. | The separate Essence pool advances on the simulator tick. The 70783 power row supplies the base rate; the original HUD establishes the raw 1000-unit scale. Haste and native award timing are unknown. |
| 14 | `Blizzard_ActionBar.toc:38–42` selects the shared action hover; the generic resolver left periodic, uppercase, ceiling and off-hand operands unresolved. | The shared resolver uses the indexed 70783 effect rows and Frost Strike variable row 609. The preview stat and weapon predicates are INFERRED, not per-character native results. |
| 15 | `Blizzard_EditMode.toc:17–19,23` selects `Shared/EditModeDialogs.lua:130–134` and `Shared/EditModeManager.lua:1473–1494`; Save copied presets and left selection unchanged because its add notification was absent. | The cache stores customs only. The add callback keeps the one-based combined index and respects `activateNewLayout`, including when the original saved callback selects a different pending layout. Local event timing is INFERRED. |

The cases in `tests/retail_visible_ui_9.rs` use the selected original controls and the manual clock. The handoff records RED results and final proof separately from native conclusions.

## Sources

- [Talents panel contracts](../../specs/talents-panel.md) — staged Apply and named loadouts.
- [Keystone interaction](../../specs/keystone-interaction.md) and [challenge run](../../specs/challenge-mode-run.md) — selected key and active-run state.
- [Evoker Essence recharge](../../specs/evoker-essence-recharge.md) — partial power and supplied starting points.
- [Spell tooltip composition](../../specs/tooltip-spell-composition.md) — shared token resolution and amount limits.
- [Edit Mode layout selection](../../specs/edit-mode-layout-selection.md) — combined indices and custom cache.
- R88h154 — bounded native reconstruction (12.1.5.70688), pinned declarations and original UI (12.1.5.70783), and spell data row identities.

## See Also

- [[consumer-selection-and-red-proof]] — how original consumers and regression selectors qualify.
- [[retail-visible-ui-audit8]] — preceding audit and evidence boundaries.

## Inventory and copper transactions (ui-fix-24)

Eight Retail 70783 inventory and copper failures reached their original controls. The [transaction spec](../../specs/retail-inventory-transactions.md) states the local contract; R88h153 distinguishes Retail 70783 consumer behavior from Retail 70688 request paths.

### Producer boundaries

- **VERIFIED (R88h153):** The ordinary open-trade Cancel hides the frame, and its OnHide calls `CloseTrade`. Rollback therefore belongs to both `CloseTrade` and the cancellation path. `TRADE_PLAYER_ITEM_CHANGED` carries a one-based offer slot, not a bag slot.
- **VERIFIED (R88h153):** `PostItem` and `PostCommodity` return `needsConfirmation`, not success. The prior producer recorded a listing and debit without taking its stack. **INFERRED:** Local posting settles immediately into escrow; local cancellation returns the escrowed item directly and leaves the listing intact if there is no free slot.
- **VERIFIED (R88h153):** Send supplies staged copper and C.O.D. separately from its Lua arguments. The inbox claim already credits the wallet. **INFERRED:** Debit staged copper and the existing postage quote before delivery; `MAIL_FAILED()` permits a retry when the debit cannot complete.
- **VERIFIED (R88h153):** The fourth `UseContainerItem` argument is a bank type, while a bank-slot right-click omits it. The Warband checkbox writes `bankAutoDepositReagents`; the bulk API receives only the type. **INFERRED:** Deposit or withdraw to a vacant slot, and classify bulk reagents with catalog Tradegoods plus items used by the existing blacksmithing recipe catalog. The refund prompt projects the existing owned-item refund observations.
- **VERIFIED (R88h153):** Personal Repair All passes no guild argument; the quote's second value controls enablement. The Bag and Merchant panels use `UseContainerItem` for a sale and `BuybackItem(index)` for repurchase. Guild Bank slot left-click calls `PickupGuildBankItem`. **INFERRED:** Quote from vendor value and lost durability, retain a sold stack in the existing buyback list, and require view plus deposit permission for the target guild tab.

### Evidence limits

**UNKNOWN:** Native slot collisions, auction escrow/return timing, outgoing postage failure event, exact Warband reagent eligibility and placement, durability pricing, and transfer acknowledgement order. These are simulator policies, not live service conformance.

**VERIFIED (separate branch):** `merge/api-gaps-48` has the original War Mode button test for both desired-state directions and the atlas response. There is no duplicate War Mode code in this lane.

### Sources

- Pinned Retail 70783: `Blizzard_UIPanels_Game_Mainline.toc`, `Blizzard_AuctionHouseUI.toc`, `Blizzard_MailFrame.toc`, and `Blizzard_GuildBankUI_Mainline.toc` select the original controls. The selected bank and container declarations are `BankDocumentation.lua:20`, `ItemDocumentation.lua:19`, `ContainerDocumentation.lua:584`; `AuctionHouseDocumentation.lua:847–885` declares the posting calls. The merchant and guild deposit legacy calls are cited by original consumer in R88h153.
- R88h153: original 70783 calls and comparison native 70688 request boundaries; no live settlement trace.

### See Also

- [[forever-visible-ui-audit8]]
- [[consumer-selection-and-red-proof]]
