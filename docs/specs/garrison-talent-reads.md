# Garrison talent and tree reads

`C_Garrison.GetTalentTreeInfo` and `GetTalentInfo` expose the static talent catalog and supplied player progress on Retail and Forever. The evidence is R88h152, Retail native 70688, and the selected generated declarations (`GarrisonInfoDocumentation.lua:313–327,360–374`, `GarrisonSharedDocumentation.lua:5–100` in Retail 70783 and Forever 70707).

## What it must do

- [x] VERIFIED: a catalog tree selects all its talent rows. The standalone lookup returns the same talent fields for the same ID. A talent without a progress row stays in the catalog. Native sort order is UNKNOWN.
- [x] VERIFIED: a numeric catalog miss initializes IDs, tier, UI order, type, rank, max rank and times to zero; title, name and description to empty strings; and research and selection flags to false. The missing tree has no talents and the missing talent has no costs. INFERRED: both misses publish one record. UNKNOWN: miss availability; the simulator does not publish it.
- [x] INFERRED: without progress, rank is zero and max rank is the associated rank-row count. With progress, completion compares the observed rank with that count. Selection is independent. Availability is supplied explicitly, not synthesized, and is absent when unobserved.
- [x] INFERRED: active research reports the supplied start and duration and uses elapsed simulator time since the observation to reduce time remaining. Expiry clears `isBeingResearched`, `startTime`, and `timeRemaining` without awarding a rank.
- [x] VERIFIED (original UI): the Sanctum reads the same data for the travel tile, list and intro. The unactivated tree shows its first row; an activated tree shows all rows in tier order and identifies the researching row and cooldown.

- [x] `GetTalentTreeIDsByClassID(garrisonType, classID)` reads the catalog. VERIFIED (Retail 70688, answer 688): the class has to be equal, class 0 is no wildcard, garrison type 9 always looks for class 0, and the order is the UI order. INFERRED: PTR and Forever, no value without a match, and the ID as the order of equal rows. Forever has no client table, so its trees are supplied.
- [x] The friendship faction of a tree is supplied: `GarrTalentTree` has no such column.

Test: `tests/patch_7_2_5_garrison_trees.rs`.

### Research

Code: `crates/sim-quests/src/c_api/c_garrison_talents/research.rs`.

- [ ] VERIFIED (answer 523-E): `ResearchTalent(talentID, rank [, flag])` has no results. UNKNOWN: the meaning of the flag.
- [ ] INFERRED: the simulated server starts the research when the talent NPC (35) or the Sanctum (51) is open, the rank is the next one, the supplied availability is absent or 0, the tree has no other research, and the player can pay. The gold cost of a rank is in gold, because the original UI shows it with the gold icon.
- [ ] INFERRED: a rank without a research time comes at once with `GARRISON_TALENT_UPDATE(garrisonType)`. Other research sends `GARRISON_TALENT_RESEARCH_STARTED(garrisonType, treeID, talentID)` and gives its rank when its time is over. Supplied research keeps the rule above: its end gives no rank.
- [ ] The simulator sends no `GARRISON_TALENT_COMPLETE` at the end of the research.

Test: `tests/garrison_recruiter.rs`.

### Tree currency and Order Hall layout

- [x] INFERRED (R88h155): `GetGarrisonTalentTreeCurrencyTypes(treeID)` publishes one number from `GarrTalentTree.CurrencyID`, or one nil when the tree is absent or has currency zero. The original Retail panel then uses the garrison type's currency only when the tree has none.
- [x] INFERRED (R88h155): `GetGarrisonTalentTreeType(treeID)` uses the catalog type; an unknown numeric tree returns zero. R88h155 verifies that nil is an argument error, not an unknown ID.
- [ ] INFERRED (R88h155, original Order Hall): Retail `GetCompleteTalent(garrisonType)` reads the matching completion ID from the existing completion settings, or zero on mismatch or absence. `ClearCompleteTalent(garrisonType)` acknowledges a matching ID; it does not change research rank. The source and timing of native completion assignment are UNKNOWN.

### Record fields

VERIFIED (declarations): the tree fields are `treeID`, `title`, `textureKit`, `talents`, `isClassAgnostic`, `isThemed`, `featureType`, and `featureSubtype`. The talent fields are:

| Type | Fields |
|---|---|
| Number | `id`, `treeID`, `icon`, `tier`, `uiOrder`, `type`, `researchGoldCost`, `talentRank`, `talentMaxRank`, `perkSpellID`; optional `prerequisiteTalentID` |
| Boolean | `selected`, `researched`, `ignoreTalent`, `isBeingResearched` |
| Time | `researchDuration`, `startTime`, `timeRemaining` |
| String | `name`, `description`; optional `researchDescription`, `playerConditionReason` |
| Enum or record | `talentAvailability`, `ability`, `researchCurrencyCosts`, `socketInfo` |

VERIFIED (declarations): `ability` has `id`, `name`, `description`, `icon`, `isTrait`, `isSpecialization`, `temporary`, optional `category`, `counters`, and `isEmptySlot`. Counters have `name`, `description`, `icon`, and `factor`; currency costs have `currencyType` and `currencyQuantity`; sockets have `socketType`, `socketSubtype`, `misc0`, and `misc1`.

INFERRED (original Sanctum): an unassigned tile passes nil to the tree getter and expects no record. This is distinct from a numeric catalog miss. A disabled talent row uses `IsTalentConditionMet` (`GarrisonInfoDocumentation.lua:492–505`) with the host's independent condition observation; no observation does not authorize research. `hasInstantResearch` is not part of the record.

## How it works

- [Garrison talent model](../wiki/systems/garrison-talent-reads.md)
- [Host inputs](../admin-api/scenario-observations.md#garrison-talent-catalog-and-progress)

## Implementation inventory

- `src/c_api/c_garrison_talents/` — catalog lookup, progress projection and Lua records.
- `tools/gen_garrison_talent_catalog.py` — deterministic Retail CSV joins.
- `data/blizzard/db2/retail-12.1.5.70783/garrison-talent-catalog.provenance.json` — source URLs, build, row counts and SHA-256 hashes.

## Tests asserting this spec

- `tests/garrison_talent_reads.rs` — numeric misses, Class Hall data, and shared clock-driven progress.
- `tests/covenant_deposit_consumer.rs` — original Sanctum rows and research state, and Retail Order Hall rows and both currency paths.

## Known gaps (current cycle)

- [ ] UNKNOWN: native availability rules and the source, lifetime and reset of live progress snapshots.
- [ ] UNKNOWN: the complete exact-build Forever catalog; supply rows on Forever.
- [ ] UNKNOWN: all alternate research duration/cost conditions and the publication mapping of all ability and socket metadata. Stock data uses the primary rank duration and costs; the simulator does not infer conditions, specialization/temporary flags or socket misc fields that are not in the export.

## Out of scope

- Research commands, garrison transitions, automatic completion assignment, and other Garrison Landing Page producers.

## Current Sanctum tree

**VERIFIED (Retail 70783 and Forever 70707):** `CovenantSanctumDocumentation.lua:47–53` declares a nilable numeric tree ID. The selected `Blizzard_CovenantSanctum` XML binds the talent row's `OnEnter`; `Blizzard_CovenantSanctumUpgrades.lua:665–731` uses the current tree type to determine whether to show research costs and instructions.

**VERIFIED (R88h166, Retail 70688 and Forever 70707):** when the current ID is zero and the fallback interaction identifier is empty, the getter marks the optional result absent; the absent publisher pushes one nil and returns count 1. INFERRED normal Lua result: one nil, not zero values or numeric zero. A nonzero current ID takes priority. A nonempty fallback identifier selects the stored fallback tree ID without testing it for zero; both `GarrTalent` and `CovenantSanctum` interaction types are considered. No native window-visibility test was found.

**INFERRED:** the simulator reads the existing current-tree host observation (`A_Admin.SetCurrentGarrisonTalentTree`). Clearing it returns one nil, distinct from a supplied numeric tree. The tree-type query accepts that nil as no current tree. No client selection or research mutation is inferred. The separate fallback interaction identifier and tree ID are not modeled. UNKNOWN: their assignment and clear lifecycles, whether a fallback with ID zero occurs in a live session, the state after a window closes, and the native nil argument policy of the tree-type query.
