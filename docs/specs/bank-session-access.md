Bank capability and tab APIs expose host-supplied bank session records in Retail and Forever. The additional operations move scenario copper and edit purchased tab records, rather than returning a constant result.

## What it must do

- [ ] Query open bank types, their use and lock policy, money and auto-deposit capabilities, and purchased tab records.
- [ ] Transfer copper only through an unlocked, viewable bank that supports money transfers. Reject amounts outside the available balance.
- [ ] Purchase the supplied next tab when the offer is valid and the player can afford its price. Update purchased tab metadata and flags by tab ID.
- [ ] Reject items explicitly prohibited by the host's bank policy; do not allow an empty item location.
- [ ] `C_Bank.CloseBankFrame` on an open bank sends, in the same call, `BANKFRAME_CLOSED` while the bank is still open, then `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(8)` and `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(0)` with the bank closed. Without an open bank it sends nothing. VERIFIED for Retail, PTR and Forever (clean room answer 346, part 3).
- [ ] An `OnEvent` handler of `BANKFRAME_CLOSED` that calls `C_Bank.CloseBankFrame` without a condition starts itself again until the call depth limit of the Lua VM (200) ends it with a Lua error. The bank is closed after that.
- [ ] Known gaps: the bank model has no character banker (67) or account banker (68), so the type is always 8. The CVar `enableImmersiveInteractions` and its event `IMMERSIVE_INTERACTION_END` are not modeled.
- [x] Forever `FetchMaxNumBankTabs` projects supplied capacity, bounded below by purchased count. The unseeded scenario uses the published nine-tab character/account BagIndex ranges (INFERRED R88h90; not native capacity proof).
- [x] Retail, PTR and Forever return zero slots for a tab that is not purchased. A purchased tab has 98 slots; INFERRED on PTR and Forever from the shared 14-column panel.
- [x] `C_Bank.ShouldUsePlayerBagsInBank` is `true` on Forever and `false` on PTR: VERIFIED (answer 656, Q19). In this mode a purchased character tab has the slots of its bag, and the first tab has the 24 slots of the bank without bags (INFERRED from Vanilla).
- [ ] Known gap: a click on a bag button of the Forever bank does not put the bag of the cursor into the bank (`Camelot/BankFrame.lua:378`, containers `Characterbanktab` and `Accountbanktab`), so later character tabs have no slots.

## Sources

VERIFIED Retail `Blizzard_APIDocumentationGenerated/BankDocumentation.lua`:11,30,45,60,75,90,105,109,120,135,150,180,210,225,249,264,280,291,305. Forever declarations:11,46,61,76,91,106,121,125,136,151,166,211,241,256,280,295,311,331,345. INFERRED best-guess behavior from `Blizzard_UIPanels_Game/Mainline/BankFrame.lua`:82-97,146,168-201,696,859,888,927,1245-1279,1456-1477 and `Blizzard_FrameXMLUtil/ItemUtil.lua`:163. No matching native evidence in R88h answer files. All balances, prices, IDs and policy flags are host inputs; no native price constants introduced.

Warcraft Wiki: https://warcraft.wiki.gg/wiki/Warband_Bank (Warband money and item storage, configurable deposit filters) and https://warcraft.wiki.gg/wiki/C_Bank . No bank price constants are inferred: test prices are supplied scenario values.

## Implementation inventory

- `src/c_api/forever_startup.rs`: existing bank type and tab catalog shared across the profiles.
- `src/c_api/forever_startup/bank_access.rs`: local model of a bank session, purchase, settings and gold transfer.
- `A_Admin.SetBankViewableTypes({bankType,...})` and `A_Admin.SetPurchasedBankTabData(bankType, rows)` supply existing bank types and tab rows.
- `A_Admin.SetBankAccess(bankType, json)` replaces that bank's `money` (copper), `moneyTransfer`, `autoDeposit`, `disallowedItemIds`, optional `lockedReason`, `maxTabs`, `maximumTabs` (Forever bag capacity, independent of `maxTabs` eligibility), `offer` (declared PurchasableBankTabData) and `nextTab` (declared BankTabData minus bankType).

## Tests asserting this spec

- `bank_access_transfers_and_tab_catalog` (lib)
- `bank_interaction_uses_supplied_tab_catalog_and_closes` (original bank panel)
- `tests/modern_bank_close.rs`: close events

## Out of scope

Retail item movement is covered by [Retail inventory transactions](retail-inventory-transactions.md). Native placement priority and authoritative live bank restrictions are out of scope here.
