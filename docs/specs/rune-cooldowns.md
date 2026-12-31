# Rune cooldowns

The original Death Knight `Blizzard_UnitFrame/Mainline/RuneFrame.lua:37–56,171–189` reads six rune slots on startup, specialization changes, and rune updates.

## What it must do

- [ ] Publish `GetRuneCooldown(runeIndex)` for Retail. Valid Death Knight slots return numeric start and duration and Boolean readiness; invalid or inapplicable slots return no values (`PlayerScriptDocumentation.lua:807–823`).
- [ ] A host can spend a slot with `A_Admin.SpendRune(runeIndex, baseRechargeSeconds)`. No default native base recharge duration is assumed. VERIFIED (R88h142; 70783 enUS `GlobalStrings` 22667, 24551): at most three recharge at once, and haste increases regeneration.
- [ ] INFERRED (R88h142): At spend time, divide base duration by `1 + hastePercent / 100`; assign the first available recharge lane. A queued rune exposes its future numeric start, and an idle rune exposes `(0, 0, true)`. Timing uses the simulation clock.
- [ ] INFERRED (R88h142): Notify the original frame after spending and recharging, with `RUNE_POWER_UPDATE(runeIndex, added)` (`UnitDocumentation.lua:3905–3916`). `added` is false on spend and true on expiry.

- [ ] INFERRED: on Wrath `GetRuneType(slot)` returns Blood (1) for slots 1 and 2, Unholy (2) for 3 and 4, Frost (3) for 5 and 6, else nil. The stock `RuneFrame.lua:3-6` has these numbers; the later clients exchange 2 and 3.

Forever `PlayerScriptDocumentation.lua:997` declares `GetRuneCooldown`. `Blizzard_UIPanels_Game.toc:53` selects `Camelot/PaperDollFrame.lua`, whose rune statistic reads the duration at line 1221. **INFERRED:** use the same supplied rechargeable-slot model for this profile. The original stat line must display different durations for two host-supplied spends of slot 1.

## Mists

`Blizzard_UnitFrame/Cata/RuneFrame.lua` and `Classic/RuneFrame_Shared.lua` read the runes. VERIFIED (capture `wow_classic`): `GetRuneCooldown` and `GetRuneType` exist, `GetRuneCount` does not. `wow_classic_era` has the same names, so Era and Anniversary register them too; no class there has runes.

- [ ] `GetRuneType(slot)` gives 1 Blood for slots 1 and 2, 3 Unholy for slots 3 and 4, 2 Frost for slots 5 and 6 (INFERRED from the order of the buttons in `Cata/RuneFrame.xml`), and nil for other classes.
- [ ] The two runes of a pair recharge one after the other; the three pairs recharge at the same time (INFERRED).
- [ ] The second value of `RUNE_POWER_UPDATE` is `isEnergize` in the stock frame. A normal recharge sends false (INFERRED).
- Gaps: death runes, `RUNE_TYPE_UPDATE`, spells that spend runes. Wrath has no `GetRuneCooldown` yet.

## Tests asserting this spec

- `tests/mists_rune_frame.rs`
- `tests/visible_ui_defects.rs`: `retail_rune_frame_follows_two_recharge_deadlines`.
- `tests/forever_startup_services.rs`: `forever_paper_doll_displays_supplied_rune_recharge`.
- `tests/wrath_rune_types.rs`: the kind of each slot and the pictures of the stock rune buttons on Wrath.

## Out of scope

- Death runes on Wrath.
- UNKNOWN: Native recharge constants, full haste and modifier rules, exact ready and queued return tuples, and event order. Combat spell execution does not consume runes in this fixture.
