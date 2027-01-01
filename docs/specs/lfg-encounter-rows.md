# LFG encounter rows

Retail Group Finder reward hover and proposal dialog consume ordered encounter observations. Forever Camelot uses a different listing hover.

## What it must do

- [ ] VERIFIED (70688, handoffs 6b866f42/d3cf639c and R88h254): reward hover does not request a tooltip with zero completed. For positive completed counts, it requests rows in input order and colors each by its killed result. The fourth result does not control the color.
- [x] **VERIFIED (Retail, R88h254):** `GetLFGDungeonEncounterInfo` returns zero values for a missing dungeon and four explicit nils for an exhausted index on a known dungeon. The simulator recognizes positive IDs in either the seeded dungeon list or the supplied encounter records.
- [ ] VERIFIED (R88h254): a selected dungeon/proposal encounter returns `(name, nil, killed, maskBit)`. The bit is tested on the current mask at publication. INFERRED: local row order, killed flags, bit selectors and optional mask are supplied observations; absence of a mask means zero. Do not infer native encounter membership from a dungeon ID.
- [x] VERIFIED (Forever 70707): the GroupFinder TOC excludes Camelot. The selected VanillaStyle listing XML hover requests one aggregate count line even at supplied 0/0. Retail IDs 1201/1204 are Darkheart Thicket/Black Rook Hold in the LFGDungeons table only; their Forever meanings are UNKNOWN.
- [x] VERIFIED (R88h277/R88h281, Forever direct contract; no selected cached-Lua consumer exists since the GroupFinder TOC excludes Camelot): valid numeric calls to either encounter getter publish exactly four values (string-or-nil, opener, boolean, boolean). Missing dungeon and no active proposal reach the filler (VERIFIED); that an exhausted index reaches the lookup failure is INFERRED, filler arity VERIFIED. Invalid arguments raise through the shared error helper with the literal `Usage: GetLFGDungeonEncounterInfo(dungeonID, encounterIndex)` / `Usage: GetLFGProposalEncounter(index)` text (optional location prefix allowed); Lua-level pcall false is INFERRED. Field values beyond the count and position types are UNKNOWN and stay INFERRED where the sim supplies them.

## How it works

- [Selected original consumers](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes.rs` — dungeon count and row projection.
- `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes/queue.rs` — active proposal row selection.

## Tests asserting this spec

- `tests/keep_models_80.rs` — direct query for an unknown dungeon versus index 99 on dungeon 1203.
- `tests/panel_harness_runtime.rs` — original Retail reward hover, mask outputs, Forever listing hover.
- `tests/keep_models_81.rs` — Forever direct encounter contract (four-value filler, usage errors).

## Known gaps (current cycle)

- [ ] UNKNOWN: native per-row mask selector mapping, live mask values, missing-name behavior and catalog rows not retained in the model.

## Out of scope

Native server matchmaking, Forever dungeon/encounter identifier mapping, other profile producers.
