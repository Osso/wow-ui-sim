# Forever character-panel defense stats (audit ui63)

The original Camelot character panel Defense category must show
host-supplied dodge, parry, and defense-skill modifier values — never a
value silently reset by equipping gear, and never a defense modifier
that is structurally stuck at zero. **VERIFIED:** Forever 70707
`PlayerScriptDocumentation.lua` declares `GetDodgeChance`,
`GetParryChance`, `GetBlockChance`, `GetDodgeChanceFromAttribute`, and
`GetParryChanceFromAttribute` with one non-nil number return each, and
`UnitDocumentation.lua` declares `UnitDefenseSkill(unit)` returning
`(base, modifier)`. **VERIFIED:** the selected consumer reads these
producers at `Blizzard_UIPanels_Game/Camelot/PaperDollFrame.lua:800`
(dodge), `:840` (parry), and `Camelot/PaperDollFrameStats.lua:341-366`
(defense), with `hideAt = 0` rows in
`Camelot/PaperDollFrameConstants.lua:86-88`. No new API is registered;
all five producers were already published. Whether native Forever
computes these values or receives them as a server snapshot is
**UNKNOWN** (clean-room query sent; no native formula is claimed).

## What it must do

- [x] Dodge: `A_Admin.SetPlayerDodgeChance(percent)` supplies the final
  Forever dodge chance in percentage points. `GetDodgeChance()` returns
  the supplied value on Forever; with no supplied value it keeps the
  pre-existing agility-derived producer on every profile. The Camelot
  Dodge row and its hover show the supplied percent. **INFERRED:**
  host-input units and the agility fallback are simulator policy,
  mirroring the Forever block input (audit 52).
- [x] Parry: `A_Admin.SetPlayerParryChance(percent)` supplies the final
  Forever parry chance in percentage points. `GetParryChance()` returns
  it, and it survives `CharacterStats::compute` recomputes triggered by
  `A_Admin.EquipItem`/`UnequipItem` (previously reset to the seeded
  `5.0`). The Camelot Parry row and hover show the supplied percent.
  **INFERRED:** input units and survival policy.
- [x] Defense modifier: `A_Admin.SetPlayerDefenseModifier(points)`
  supplies the player defense-skill modifier (may be negative).
  `UnitDefenseSkill('player')` returns `(base, modifier)` with the
  supplied modifier; other units keep zero, and no supplied value keeps
  zero. The Camelot Defense row shows effective `base + modifier`
  (vendor color-wrapped) over `level * 5`, and its hover changes.
  **INFERRED:** host-input policy.
- [x] Refresh: each setter dispatches `COMBAT_RATING_UPDATE` on Forever
  so the open Camelot stat pane refreshes, mirroring
  `SetPlayerBlockChance` (audit 52).
- [x] Scope: setters, state fields, and producer overrides are
  `client-wowforever`-gated. Retail, PTR, Mists, and Wrath keep their
  existing producers and surfaces.
- [x] No fabrication: absent host state changes no output. Dodge keeps
  the agility-derived value; parry keeps the seeded `5.0` until
  supplied; defense modifier keeps zero until supplied.

## How it works

- [Explicit stat inputs](explicit-stat-inputs.md) — block-chance
  precedent for host-supplied percentages.
- [Forever character remaining stats](forever-character-remaining-stats.md)
  — defense-skill tuple shape and related Forever stat rows.

## Implementation inventory

- `crates/sim-base/src/lua_api/state_types/character_world.rs` — Forever-only
  `dodge_chance`/`defense_modifier` inputs and
  `recompute_preserving_defense_inputs`.
- `crates/sim-items/src/lua_api/globals/admin_equipment.rs` — the three `A_Admin`
  setters and equip-path recompute preservation.
- `src/lua_api/globals/admin.rs` — Forever-only setter registration.
- `src/lua_api/globals/unit_stats.rs` — Forever `GetDodgeChance`
  override and player `UnitDefenseSkill` modifier.

## Tests asserting this spec

- `tests/forever_ui63.rs` — two supplied values per defect through
  `ToggleCharacter('PaperDollFrame')`, the visible Defense-category
  rows, and bound hover handlers; equip-recompute survival is asserted
  for all three inputs. **VERIFIED** on `131d772b8f`: all six cases
  pass on Forever (`handoff/forever-ui63/wowforever/`), with stock
  `lua-errors` `[]`.
- RED at base `8268fa9363`: all six cases failed with
  `attempt to call field 'SetPlayerDodgeChance'/'SetPlayerParryChance'/
  'SetPlayerDefenseModifier' (a nil value)`. **VERIFIED** route line
  numbers (`red-*.json`): the dodge cases failed at line 8, after
  `ToggleCharacter` opened the panel (line 4); the parry and defense
  cases failed at line 4, where the missing setter was called *before*
  `ToggleCharacter` (line 5). Only the dodge RED therefore proves the
  panel opened before the defect (`handoff/forever-ui63/red-*.json`).

## Known gaps

- [ ] **UNKNOWN:** native Forever derivation of dodge/parry/defense,
  `GetDodgeChanceFromAttribute` fraction units beyond the vendor
  `* 100.0` tooltip use, and native refresh-event choices. The block
  precedent's `COMBAT_RATING_UPDATE` dispatch is **INFERRED**.

## Out of scope

Retail/PTR/Mists/Wrath producer changes; new API publication; native
stat formulas; pet defense rows (`GetPetDodgeChance` already has its
own Forever input).
