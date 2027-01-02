# Group Finder queue and service availability

The Retail Group Finder reads dungeon-specific cross-faction restrictions and a live party size. Its Scenario Finder tab reads a scenario service observation. The Raid Finder slash command on Retail and Forever reads general service availability, separately from player eligibility for raid finder.

## What it must do

- [x] **INFERRED simulator policy (R88h272 Q5):** `C_LFGInfo.GetAllEntriesForCategory` returns supplied IDs for the requested category in input order. If none are supplied, return positive IDs from the seeded dungeon catalog in catalog order: `LE_LFG_CATEGORY_LFD` (`1`) takes rows with a maximum of five players or fewer; `LE_LFG_CATEGORY_RF` (`3`) takes rows with a maximum above five. Other categories stay supplied-only. The implementation is shared by Retail and Forever; the stock category test runs on Retail only.
- [ ] On Retail, look up `lfgDungeonID` in pinned `LFGDungeons`. `AreCrossFactionGroupQueuesAllowed` tests bit 18 clear and `DoesCrossFactionQueueRequireFullPremade` tests bit 13 clear in `Flags_0`. Both return false for missing rows. Exact 70783 mapping from older machine behavior is **INFERRED**.
- [ ] On Retail, `DoesActivePartyMeetPremadeLaunchCount` compares the current home party, including its player, with the supplied requirement in `A_Admin.SetLfgQueueData`. The launch requirement is optional; without it, the simulator does not claim that the requirement is met. This count policy is **INFERRED**.
- [ ] On Retail and Forever, `IsLFREnabled` returns the independently supplied Boolean without checking eligibility for an individual character. The Retail stock service is on; the Forever stock service is off. Both defaults are **INFERRED**. On Forever an enabled original slash command routes through the selected LFG presentation style, not the excluded Raid Finder panel.
- [ ] On Retail, `CanPlayerUseScenarioFinder` returns the supplied Boolean and failure text; without input it returns false and an empty string. The view still selects the tab only in the Pandaria timerunning ruleset. This eligibility policy is **INFERRED**.

- [x] `C_LFGInfo.IsLFDEnabled()` is true when the `LFGDungeons` rows of the client have a random dungeon queue: Retail, PTR and Mists. It is false on Era, Anniversary and Forever, which have none. The Classic `PVEFrame.lua:215` hides the Dungeon Finder button when it is false. The rule is **INFERRED**.

## Evidence and applicability

- **VERIFIED declarations:** `LFGInfoDocumentation.lua:11,76,90,105,261` in both pins. The Forever Group Finder TOC excludes Camelot at line 10, so this contract does not publish the cross-faction and Scenario Finder methods for Forever.
- **VERIFIED consumers:** Retail `Blizzard_GroupFinder_Mainline.toc:10,12` selects `Mainline/PVEFrame.lua:248–259,263–269` and `Shared/LFGFrame.lua:1925–1939`. Retail and Forever `Blizzard_ChatFrameBase.toc` select `Shared/SlashCommands.lua:1433–1437` and `:1484–1488` respectively; Forever dispatches via `Blizzard_Game/Shared/Game.lua:74`.
- **INFERRED (R88h272 Q5, retained Retail Lua):** the consumer expects resolvable entry IDs and applies level and expansion checks in the UI. Live native list contents and order are **UNKNOWN**. The category values above are simulator constants; do not use the category list in R88h272 to interpret these values.
- **VERIFIED native scope (R88h139):** Retail 70688 and Forever 70707 use dungeon rows and the two bit tests. An additional native rejection for `AreCrossFactionGroupQueuesAllowed` was observed, but its conditions were not identified. This is not evidence about availability defaults or premade count criteria.

## How it works

- [Raid Finder access](raid-finder-access.md)

## Implementation inventory

- `crates/sim-quests/src/c_api/c_lfg_info/cross_faction_queue.rs`: Retail DB2 flags and supplied party launch requirements.
- `src/c_api/{c_lfg_info,lfr_availability,scenario_finder_availability}.rs`: C API publication and admin inputs.
- `data/blizzard/db2/retail-12.1.5.70783/LFGDungeons.provenance.json`: pinned source and digest for the row projection. The source is CSV; extract `ID` and signed `Flags_0`, then sort numerically by ID.

## Tests asserting this spec

- `tests/lfg_queue_consumers.rs`: Retail prefork `stock_lfg_categories_publish_seeded_dungeon_entries` checks seeded LFD and RF membership, empty unsupplied Scenario, and calls the original LFD queue menu builder. `supplied_entries_reach_selected_queue_status_rows` preserves supplied Lair and Scenario IDs and menu labels; it does not test overrides for LFD or RF.
- `tests/api_gaps_45_consumers.rs`: selected error texts for three Retail dungeon policies, two live roster sizes, the original Scenario Finder tab, and the original Raid Finder slash command on both profiles.

## Known gaps

- [ ] Native separate row rejection, roster eligibility rules behind the premade count, and unsupplied Retail/Forever service defaults are unknown.

## Out of scope

- Queue submission, restrictions imposed by the server, and Mists, PTR or Wrath behavior changes.
