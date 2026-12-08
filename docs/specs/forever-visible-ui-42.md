# Forever merchant hover, timed quests, and Hearthstone

The selected Blizzard UI reads these producers on Forever 70707. See [consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md#forever-merchant-quest-timer-chat-and-spellbook-consumers) for the runtime boundaries. The [hyperlink](tooltip-hyperlink.md) and [download observations](performance-download-observations.md) specs cover the other fixes from this audit.

## What it must do

- [ ] **INFERRED (R88h212):** Merchant hover must show the same item as the visible offer at its one-based index, before and after filter selection. **VERIFIED:** `MerchantFrame.lua:274–328,756–759` passes the same index to the list and `SetMerchantItem`; `TooltipInfoDocumentation.lua:603` declares `GetMerchantItem`.
- [ ] **VERIFIED (R88h212 native producer):** Publish timer rows in a dense array. A positive stored timer with zero remaining time contributes a row, but one with negative time remaining does not. A zero stored timer also does not contribute a row. **VERIFIED (Blizzard UI):** At exact zero the original row stays visible with blank countdown text. `QuestLogDocumentation.lua:540,1620` declares the list and row.
- [ ] **INFERRED (R88h212):** A Forever spell description with `$z` uses the supplied bind destination. The original Hearthstone spellbook hover must retain its title and action-bar status. `TooltipInfoDocumentation.lua:1028` declares the getter used by this hover.

## How it works

- [Consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md#forever-merchant-quest-timer-chat-and-spellbook-consumers).

## Tests asserting this spec

- `tests/forever_visible_ui_42.rs`: original filter selection and hover for two merchant pairs, original rows at zero and after expiry for two timed quests, and the original Hearthstone spellbook hover for two bind locations.

## Known gaps (current cycle)

- **VERIFIED (R88h212):** Native timer collection compacts when an earlier timer is cleared; the original UI reuses rows without changing their hover quest ID. **UNKNOWN:** A separate native lifecycle or event that rebuilds those rows. Do not change the dense producer or patch the vendor UI to refresh the title.
- **UNKNOWN:** Native behavior for an unset bind location and player-debuff tooltip time text. The original debuff button's duration text does not establish a tooltip line.
