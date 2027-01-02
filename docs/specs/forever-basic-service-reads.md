# Forever basic service reads and tutorial choices

The Forever 70707 simulator projects supplied raid-list and warning data, converts display names for player links, and records tutorial start choices. The pinned generated declarations describe call shapes, not server policy.

## What it must do

- [ ] **INFERRED:** Return independent raid-list support and enabled flags. Start with both false until the host supplies a status through `A_Admin.SetRaidListStatus`. Notify the original Social UI when either flag changes. The original tab requires both flags.
- [ ] **INFERRED:** Convert the surname separator in a display name to the existing Forever link separator before the original modified-click player link submits a `/who` request. Do not change the realm suffix or names without a surname separator.
- [ ] Return the supplied deadly-debuff warning for the resolved spell if a player is present and the supplied condition passes. R88h196 verifies those criteria and positive thresholds for Forever 70707; no return on a miss and the Retail projection are INFERRED. `A_Admin.SetDeadlyDebuffInfo(spellID, warningText, priority [, criticalTimeRemainingMs, criticalStacks, soundKitID, conditionMet])` supplies the catalogue row independently of the aura. The simulator does not populate `UIDeadlyDebuff` automatically.
- [ ] **INFERRED:** Retain the ordered choices submitted by the original Forever tutorial buttons, including `false` for continue and `true` for skip. `A_Admin.GetTutorialStartChoices()` reads the local submissions; it does not send telemetry.

**VERIFIED declarations:** Forever `PartyInfoSystemStatusDocumentation.lua:11–36`, `NameUtilDocumentation.lua:11–23`, `SpellDocumentation.lua:106–119,1162–1171`, and `TutorialDocumentation.lua:28–36`; Retail `SpellDocumentation.lua:82–95`.

## How it works

- [Selected Forever consumers](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_party_info/raid_list.rs` — raid-list status and event.
- `crates/sim-system/src/c_api/forever_tutorial_and_names.rs` — player link names and tutorial choice submissions.
- `src/c_api/c_spell_deadly_debuff.rs` — spell warning records and query.

## Tests asserting this spec

- `tests/forever_startup_services.rs` — selected Social UI tabs, player links, debuff warnings and tutorial buttons.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native default availability, native warning catalog and unknown-input behavior, malformed name conversion, and tutorial telemetry acknowledgement.

## Out of scope

Actual telemetry transmission, server-backed raid listing, or automatic creation of harmful auras.

## Additional selected Forever observations

- **VERIFIED (70707, R88h225):** Ten voice-status message records occupy API indices 1090–1099 and the absent sound/vocal optionals publish nil on the ordinary path. **INFERRED:** The matching symbolic `LE_GAME_ERR_*` constants select these rows; the original channel status formatter resolves their names. `GetGameMessageInfo` returns the seeded or supplied metadata row (or no values if absent), as declared in `GameErrorDocumentation.lua:10–24`. The native named-constant publication was not independently measured.
- **INFERRED:** `SetTaxiBenchmarkMode` updates the existing query's local setting (PlayerScriptDocumentation.lua:1719–1727); the original benchmark slash command sets and clears the value. No benchmark telemetry is modeled.
- **INFERRED:** `TargetNearestEnemyPlayer` selects living hostile player snapshots from the supplied ordered enemy pool, excluding creatures (TargetScriptDocumentation.lua:128); the original secure slash command cycles those candidates.
- **INFERRED:** `UnitInAnyGroup` resolves the unit identity against the local roster and supplied category membership (UnitDocumentation.lua:1589). `A_Admin.SetUnitGroupMembershipObservation(guid, category, grouped)` changes the independent observed membership. The original invitation menu distinguishes grouped and solo remote players.
- **VERIFIED (Forever 70707 executable and retained enUS data):** `GetStablePetFoodTypes` looks up the selected stable pet's family and selects food rows using bit `foodID - 1` of its family mask. A null slot lookup returns a cleared output; a selected row with a zero name displacement contributes an empty string. The committed `data/blizzard/db2/wowforever-1.60.1.70707/FamilyDiet.tsv` contains 27 family rows and their selected food names. **INFERRED:** the historical root matches build 70707; the simulator uses food-ID order and its existing exact enUS family-name identity. Native iteration order remains UNKNOWN. The original PetHappiness tooltip displays the list or NONE.

## Forever 70707 documented queries (lane 29)

VERIFIED declarations in the pinned `Blizzard_APIDocumentationGenerated` files; the following behavior is INFERRED from the simulator's existing, supplied state. Native failure and secret-argument policies remain UNKNOWN.

| API | Declaration | Contract |
|---|---|---|
| `C_GuildInfo.GetGuildRankOrder` | `GuildInfoDocumentation.lua:77` | Read roster rank by member GUID. |
| `C_MajorFactions.IsWeeklyRenownCapped` | `MajorFactionsDocumentation.lua:172` | Compare the supplied weekly cap with the faction's current renown. No cap implies false. |
| `C_PartyInfo.GetMinItemLevel` | `PartyInfoDocumentation.lua:307` | Find minimum category-specific item level and member name in the active group. |
| `C_ModifiedInstance.GetModifiedInstanceInfoFromMapID` | `UIModifiedInstanceDocumentation.lua:11` | Return the supplied map's modified-instance fields; no values for an absent record. |
| `C_LFGInfo.GetRoleCheckDifficultyDetails` | `LFGInfoDocumentation.lua:185` | Read active role check maximum level and level-reduction flag independently. |
| `C_LFGInfo.CanPlayerUseScenarioFinder` | `LFGInfoDocumentation.lua:76` | Return supplied availability and reason; no service observation implies unavailable. |
| `C_KeyBindings.GetTurnStrafeStyle` | `KeyBindingsDocumentation.lua:109` | Classify working A/D bindings; do not depend on temporary overrides. |
| `C_ProfSpecs.CanUnlockTab` | `ProfessionSpecUIDocumentation.lua:27` | Read supplied tab eligibility; only Unlockable is true. |
| `C_ProfSpecs.CanRefundPath` | `ProfessionSpecUIDocumentation.lua:11` | Compare current path ranks with staged config baseline; rollback removes the difference. |
| `C_Spell.IsClassTalentSpell` | `SpellDocumentation.lua:710` | Resolve the public spell identifier and test supplied class-talent membership. |
| `C_Spell.IsPvPTalentSpell` | `SpellDocumentation.lua:805` | Resolve the public spell identifier and test the supplied PvP talent catalog. |

The two spell classifiers also publish on Retail (`SpellDocumentation.lua:641` and `:736`).
