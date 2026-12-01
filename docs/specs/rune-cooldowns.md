# Retail rune cooldowns

The original Death Knight `Blizzard_UnitFrame/Mainline/RuneFrame.lua:37–56,171–189` reads six rune slots on startup, specialization changes, and rune updates.

## What it must do

- [ ] Publish `GetRuneCooldown(runeIndex)` for Retail. Valid Death Knight slots return numeric start and duration and Boolean readiness; invalid or inapplicable slots return no values (`PlayerScriptDocumentation.lua:807–823`).
- [ ] A host can spend a slot with `A_Admin.SpendRune(runeIndex, baseRechargeSeconds)`. No default native base recharge duration is assumed. VERIFIED (R88h142; 70783 enUS `GlobalStrings` 22667, 24551): at most three recharge at once, and haste increases regeneration.
- [ ] INFERRED (R88h142): At spend time, divide base duration by `1 + hastePercent / 100`; assign the first available recharge lane. A queued rune exposes its future numeric start, and an idle rune exposes `(0, 0, true)`. Timing uses the simulation clock.
- [ ] INFERRED (R88h142): Notify the original frame after spending and recharging, with `RUNE_POWER_UPDATE(runeIndex, added)` (`UnitDocumentation.lua:3905–3916`). `added` is false on spend and true on expiry.

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `retail_rune_frame_follows_two_recharge_deadlines`.

## Out of scope

- UNKNOWN: Native recharge constants, full haste and modifier rules, exact ready and queued return tuples, and event order. Combat spell execution does not consume runes in this fixture.
