# Forever gaps 33: talent configs, macro callback, closest game object, battle pet species

Five Forever 1.60.1.70707 functions over existing simulator models. Pinned
declarations are under `Blizzard_APIDocumentationGenerated/` in the Forever
cache. Retail publication is unchanged: every new registration is compiled
only for `client-wowforever`.

## What it must do

- [ ] **VERIFIED** `C_ClassTalents.RequestNewConfig(name)` takes one required
  string argument and returns one bool — INFERRED (answer:41-46)
  (`ClassTalentsDocumentation.lua:287–300`; forever-gaps33 answer:41-46).
  **INFERRED simulator guess** (keep code, unverified natively): stages a
  copy of the active config under the supplied name; blank names, a
  second request while a reply is pending, and the 40-config cap return
  false. Native blank-name, pending-window, and max-config behavior are
  UNKNOWN (answer:47-51,63-69) — do not read the guesses as VERIFIED. The
  staged row appears after `TRAIT_CONFIG_CREATED` on the next tick,
  matching the original consumer
  (`Blizzard_ClassTalentsFrame.lua:529–541`, Camelot `[Game]` selection in
  `Blizzard_PlayerSpells.toc:25`).
- [ ] **VERIFIED** `C_ClassTalents.IsConfigPopulated(configID)` returns one
  bool (`ClassTalentsDocumentation.lua:237–250`). **INFERRED**: a staged row
  is not populated until its reply is published; a known config with
  committed state is populated; unknown IDs are false (consumer
  `Blizzard_ClassTalentsFrame.lua:325–333`).
- [ ] **VERIFIED** `C_Macro.SetMacroExecuteLineCallback(cb)` takes one
  callback argument, installs synchronously, and is replaceable by a
  second call (`UIMacrosDocumentation.lua:53–63,78–85`; forever-gaps33
  answer:9-14,35-37).
  **INFERRED** (keep labels; native per-line/nil/error semantics UNKNOWN,
  answer:15-34): with a callback installed, `C_Macro.RunMacroText` invokes it
  once per line (verbatim, including comments and non-slash lines) instead of
  native line execution; nil clears it; a non-function, non-nil argument
  errors with a usage message and keeps the previous callback. Consumer:
  `Blizzard_ChatFrameBase/Shared/MacroExecutionManager.lua:16–26` (Game
  startup, `Blizzard_ChatFrameBase.toc` `Shared\MacroExecutionManager.lua`).
  The original consumer captures the setter at load and nils the field
  (`:16–17`), so after full startup it is nil in native WoW too; the audit
  allowlist therefore keeps this name as
  `not-yet: consumed once by MacroExecutionManager at startup` even though
  the registration and dispatch are implemented.
- [ ] **VERIFIED** `ClosestGameObjectPosition(gameObjectID)` returns
  `xPos, yPos, distance` or nothing (`UnitDocumentation.lua:34–51`).
  **INFERRED**: coordinates and closest-by-distance selection reuse the
  supplied `nearbyGameObjects` scene positions (same model as
  `ClosestUnitPosition`); an absent ID returns no values; a non-integer,
  negative, or non-numeric ID errors. Consumer:
  `Blizzard_TutorialRangeManager.lua:30,55–62` (non-LoD Game startup).
- [ ] The owned-house and House Finder calls of `C_Housing` are native functions and use the
  supplied scenario rows, as on Retail (`docs/admin-api/housing.md`). **VERIFIED**: Forever
  documents them (`HousingUIDocumentation.lua`), and its dashboard, tutorial and House Finder
  addons do not load (`AllowLoadGameType: standard`). Without rows the list is empty.
- [ ] **VERIFIED** `UnitBattlePetSpeciesID(unit)` returns a nilable number
  (`UnitDocumentation.lua:715–728`). **INFERRED**: `"pet"` resolves through
  the supplied summoned battle-pet GUID to its owned pet record; other
  tokens resolve through their GUID, then through the Forever 70707
  `BattlePetSpecies.CreatureID` join in
  `data/db2/wowforever-1.60.1.70707/CompanionSpeciesNames.tsv`; no match
  returns one nil. Consumer:
  `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1187` (Game
  startup). Retail and PTR do the same with the `BattlePetSpecies` rows of
  `data/db2/retail-12.1.5.70783/BattlePetSpecies-pet-icon-subset.csv`: only those creatures have a species.

Consumer selection follows `src/toc/mod.rs`: Forever game types are
`camelot` + `mainline`, `[Family]` is `Mainline`, `[Game]` is `Camelot`.
`Blizzard_PlayerSpells` is LoadOnDemand; its Camelot ClassTalents files are
runtime-selected when the panel loads, as in
[forever-class-talent-commit](forever-class-talent-commit.md).

## How it works

- [Selected Forever consumers](../wiki/investigations/consumer-selection-and-red-proof.md)
- [Forever talents](../wiki/systems/forever-talents.md), [macro execution](wow-lua-stdlib-deviations.md)

## Implementation inventory

- `src/c_api/class_talent_configs/retail.rs` — saved-loadout staging and
  population query, now compiled for Retail and Forever; Forever registers
  only `RequestNewConfig`/`IsConfigPopulated`.
- `src/lua_api/talent_state.rs` — `saved_loadouts` state on Forever.
- `src/lua_api/on_update.rs` — publishes `TRAIT_CONFIG_CREATED` on Forever.
- `src/lua_api/globals/spell_macro_verbs.rs` — callback setter and per-line
  dispatch on Forever.
- `src/lua_api/globals/real/closest_unit_position.rs`,
  `src/c_api/scenario_observations/group_activity.rs` — supplied
  game-object positions on Forever.
- `src/lua_api/globals/unit_misc.rs` — battle-pet species resolution on
  Forever.

## Tests asserting this spec

- `tests/forever_gaps33.rs` — direct contracts plus original-consumer
  checks (`TutorialRangeManager` object watch; `MacroExecutionManager`
  capture state).

## Known gaps (current cycle)

- [ ] UNKNOWN: native macro-callback per-line invocation, one-string
  argument, empty/`#`/non-slash handling, return consumption, and
  nil/non-function behavior (forever-gaps33 answer:15-34); relationship
  to `RunMacro` (vs `RunMacroText`). Install is VERIFIED synchronous and
  replaceable (answer:9-14,35-37).
- [ ] UNKNOWN: native `RequestNewConfig` pending-reply window, name limits
  (blank/whitespace/length), and the 40-config cap (answer:47-51,63-69);
  the simulator's blank/cap/pending refusals are labeled guesses above.
  `SaveConfig` is in [class talent loadouts](class-talent-loadouts.md).
- [ ] UNKNOWN: native coordinate space and distance definition for
  `ClosestGameObjectPosition`; secret-return enforcement.
- [ ] UNKNOWN: native nil-vs-no-values result for `UnitBattlePetSpeciesID`
  misses and secret-argument behavior.

## Out of scope

- Retail publication of any of the five names.
- `C_ClassTalents.ImportLoadout`, `ViewLoadout`,
  `DeleteConfig`, `RenameConfig`, `SetUsesSharedActionBars` on Forever
  (still allowlisted `not-yet`).
- Native server settlement for talent configs, macro execution, or pet
  summoning.
