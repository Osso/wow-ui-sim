# Classic pet action, possession and totem tooltips

The `GameTooltip` setters of pet bar, possess bar and totem buttons, and the possess bar data that shows them, on Mists, Era, Anniversary and Wrath. Source: `src/lua_api/frame/methods/widgets/tooltip/pet_totem.rs`.

## What it must do

| Method | Registered on | Stock caller |
|---|---|---|
| `SetPetAction(slot)` | all four clients | `Blizzard_ActionBar/Shared/PetActionBar.lua:320`; Wrath `PetActionBarFrame.lua:336` |
| `SetPossession(slot)` | all four clients | `Blizzard_ActionBar/Shared/PossessActionBar.lua:115`; Wrath `BonusActionBarFrame.lua:298` |
| `SetTotem(slot)` | Mists, Wrath | `Blizzard_UnitFrame/Classic/TotemFrame.lua:77,83`; Wrath `TotemFrame.lua:109` |

The rules are VERIFIED for Mists 5.5.4.70631 (clean room answer 195, static analysis). Era, Anniversary and Wrath were not examined: INFERRED there.

### Pet action

- [ ] The slot is the one that `GetPetActionInfo` reads (1 to 10). The method returns one boolean.
- [ ] A command (`PET_MODE_*`, `PET_ACTION_*`) adds its title in `HIGHLIGHT_FONT_COLOR` and its wrapped `_TOOLTIP` string in `NORMAL_FONT_COLOR`, shows the tooltip and returns `false`. It does not clear the present lines and runs no setter script.
- [ ] A spell shows the lines of `C_TooltipInfo.GetSpellByID`, runs `OnTooltipSetSpell` before the tooltip shows and returns `true`.
- [ ] An empty, invalid or unknown slot returns `false` and keeps the old content.

### Possession

`A_Admin.SetPossessActionSlot` and `A_Admin.SetPossessBarVisible` supply the data. All rules here are INFERRED from the stock possess bar code.

- [ ] `GetPossessInfo(slot)` returns `texture, spellID, enabled` on Mists, Era and Anniversary and `texture, name, enabled` on Wrath. An empty slot returns `nil, nil, false`. A slot other than 1 or 2 returns no value.
- [ ] A change of the bar visibility or of a slot sends `UPDATE_POSSESS_BAR` (Mists, Era, Anniversary) or `UPDATE_BONUS_ACTIONBAR` (Wrath), and the stock bar follows.
- [ ] `SetPossession(slot)` returns no value. A supplied slot shows the lines of its spell and runs `OnTooltipSetSpell`. An empty slot keeps the old content.

### Totem

- [ ] The method returns no value. The slots are 1 to 5.
- [ ] An active totem replaces the lines with its name in `NORMAL_FONT_COLOR` and the remaining time in `HIGHLIGHT_FONT_COLOR`, then shows the tooltip. No setter script runs.
- [ ] An empty, expired or invalid slot keeps the old content.
- [ ] INFERRED: the time unit follows the Retail totem tooltip (`SPELL_TIME_REMAINING_*`).

## Tests asserting this spec

- `tests/classic_action_tooltips.rs` (Mists, Era, Anniversary)
- `tests/wrath_world_trade/action_tooltips.rs` (Wrath)

## Known gaps (current cycle)

Not registered, because the simulator has no state for them. A hover on the stock button raises a Lua error where the button is visible.

- [ ] `SetTracking` (Wrath): no tracking types are supplied; `GetTrackingTexture` gives nil.
- [ ] `SetTrackingSpell` (Era, Anniversary): the same.
