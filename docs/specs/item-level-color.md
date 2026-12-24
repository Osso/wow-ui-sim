# Item-level color

The Retail `GetItemLevelColor` global supplies RGB values to the original Paper Doll consumer at `Blizzard_UIPanels_Game/Mainline/PaperDollFrame.lua:1907`. The contract follows R88l.1 in `pr46-49-decomp-answers.md`; color-provider state is described in [C_ColorOverrides](../wiki/systems/color-overrides.md).

## What it must do

- [x] VERIFIED (R88l.1, Retail 12.1.5.70688): `GetItemLevelColor` ignores its arguments and returns three numeric channels in red, green, blue order. It normalizes each selected channel through single-precision arithmetic before publication.
- [x] VERIFIED (R88l.1, Retail 12.1.5.70688): select `ITEM_EPIC_COLOR` when condition set 24 passes; otherwise select `ITEM_SUPERIOR_COLOR` when condition set 23 passes; otherwise select `ITEM_STANDARD_COLOR`. Condition 24 has priority over condition 23.
- [x] VERIFIED (R88l.1, Retail 12.1.5.70688): resolve an active color-provider entry before the selected named color. Return magenta when neither yields RGB channels.
- [ ] VERIFIED (clean-room answer 177, Retail 70688): the named color is the GlobalColor row; a changed Lua global has no effect.
- [ ] UNKNOWN: what the two native conditions (`0x18`, `0x17`) mean. The simulator keeps its own two condition inputs and the priority above.
- [x] VERIFIED (simulator behavior): absent condition-result host inputs select no override. This neutral input does not prove the native default condition result.

### PTR 12.1.7.70493

- **VERIFIED (PTR 70493 source):** `Blizzard_UIPanels_Game/Blizzard_UIPanels_Game.toc:52` selects `Mainline/PaperDollFrame.lua` for the standard game type. At line 2150, `PaperDollFrame_UpdateStats` calls the undocumented `GetItemLevelColor()` global and passes its results to `CharacterStatsPane.ItemLevelFrame.Value:SetTextColor`. The pinned generated API documentation has no declaration for this global.
- [ ] **INFERRED (PTR simulator contract):** reuse the Retail RGB projection, including the priority of supplied condition 24 over condition 23. The Paper Doll call does not establish native PTR color selection or condition values.

## How it works

- [C_ColorOverrides state and GlobalColor data](../wiki/systems/color-overrides.md)
- [GlobalColor catalog](../wiki/systems/global-color-catalog.md)

## Implementation inventory

- `src/lua_api/globals/real/item_legacy.rs` — registers and publishes the legacy global for Retail and PTR.
- `src/c_api/c_color_overrides.rs` — resolves explicit quality-color override records.
- `src/lua_api/state/sim_state.rs` and `src/lua_api/state.rs` — hold empty-default condition-result inputs.
- `src/lua_api/workarounds/temporary/inert_global_defaults.rs` — no longer supplies a guessed white result.

## Tests asserting this spec

- `tests/blizzard_ui_unit.rs` — calls the original `PaperDollFrame_UpdateStats` and checks the displayed item-level color for absent, condition-23, condition-24, provider, and unresolved-color inputs.
- PTR regression target: `tests/ptr_item_level_color.rs` — calls the original Paper Doll update and checks the displayed standard, superior, and epic colors.

## Known gaps (current cycle)

- [ ] UNKNOWN (R88l.1, Retail 12.1.5.70688): native condition-set records, their live values, and the subject accessor are not modeled. The condition results remain explicit host inputs.

## Out of scope

- Native behavior outside the cited Retail build is UNKNOWN. The PTR source establishes consumer use only.
- Evaluating the underlying player-condition records.
