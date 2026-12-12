# API gaps 89 — five Retail globals

Lane `lane/api-gaps-89`. Five `# not-yet` entries from
`tests/data/api_surface/retail-missing.txt` implemented on the Retail
profile only (Forever keeps its own `wowforever-missing.txt` rows).

## APIs

| API | Model (backing data) | Selected Retail consumer |
|---|---|---|
| `UnitHasRelicSlot(unit)` | Pinned `ChrClasses.csv` `HasRelicSlot` column: Paladin 2, Shaman 7, Druid 11 = 1 (Retail 70783). `resolve_unit_snapshot` + `is_player` gate. | `ItemUtil.DisplayEquipSlotTooltip` (Blizzard_FrameXMLUtil, no game-type suffix = Retail-selected), `EquipmentFlyout.lua` (`[AllowLoadGameType cata, mists, mainline]`), Inspect paper doll (`Blizzard_InspectUI_Mainline.toc`, `## AllowLoadGameType: mainline`). TOC expansion `[Family]`->Mainline, `[Game]`->Standard per `src/toc/mod.rs` `ActiveSelection`. |
| `UnitBattlePetSpeciesID(unit)` | `SimState.battle_pet_species: HashMap<String,u32>` (host-supplied, empty by default). | `UnitPopupPetShowInJournalButtonMixin:OnClick` (Blizzard_UnitPopupShared, `Blizzard_UnitPopupShared_Mainline.toc`, `## AllowLoadGameType: mainline`). |
| `GetMasterLootCandidate(slot, index)` | `LootMethodState.method == "master"` + roster (index 1 = player, then `party_members`) + `loot_slots`. Returns `(name, classFile, className)` via `class_info_by_index`, else nil. | `MasterLooterFrame_UpdatePlayers` (Blizzard_UIPanels_Game, `Blizzard_UIPanels_Game_Mainline.toc`, `## AllowLoadGameType: mainline`). |
| `GiveMasterLoot(slot, index)` | Shared `c_loot::claim_slot` path (bag receipt + `LOOT_SLOT_CLEARED`). | `MasterLooterFrame_GiveMasterLoot` (same addon/toc as above). |
| `SetChatColorNameByClass(group, on)` | Fires `UPDATE_CHAT_COLOR_NAME_BY_CLASS(group, bool)`; ChatFrameBase handler writes `ChatTypeInfo[group].colorNameByClass` (WHISPER mirrors REPLY). | `ToggleChatColorNamesByClassGroup` (Blizzard_ChatFrame, `Mainline\\ChatConfigFrame.lua [AllowLoadGameType mainline]`); handler in Blizzard_ChatFrameBase `Mainline\\ChatFrameOverrides.lua` (`[Family]`->Mainline). |

The secure-publication rows for `GetMasterLootCandidate`, `GiveMasterLoot`,
`SetChatColorNameByClass` in `src/c_api/secure_publication_data.rs` stay in
place: that generated table mirrors the source CSV (`VERIFIED_MEMBERS.len()
+ INFERRED_ROW_COUNT == SOURCE_ROW_COUNT` is asserted at startup), and the
new Retail registrations are ordinary functions under the same names.
Patch 5.1.0 sweep rows for `UnitBattlePetSpeciesID`
removed from `tests/data/patch_5_1_0_sweep_known_gaps.json` (Retail sweep).

## Evidence labels

- VERIFIED: `ChrClasses.csv` pinned rows (Retail 70783 and Forever 70707
  agree: Paladin/Shaman/Druid `HasRelicSlot=1`, all others 0). Documented
  signatures: `UnitHasRelicSlot` bool (UnitDocumentation.lua);
  `UnitBattlePetSpeciesID` number,nilable (UnitDocumentation.lua);
  `UPDATE_CHAT_COLOR_NAME_BY_CLASS(name cstring, colorNameByClass bool)`
  (ChatInfoDocumentation.lua). All five consumers above are runtime-selected
  on Retail through the TOC rules cited.
- INFERRED: `UnitHasRelicSlot` bad-argument behavior (false for
  unknown/missing units; converter error for non-string args) and player-only
  gating; `UnitBattlePetSpeciesID` token lookup (exact then lowercase) and
  nil for unsupplied units; `GetMasterLootCandidate` 1-based roster order and
  nil-on-invalid shape; `GiveMasterLoot` delivery via the shared claim path
  with no native event claim; `SetChatColorNameByClass` synchronous event
  dispatch. A batched decompilation question covering all five was sent to
  Pi session `623b7b8c-22b8-437c-8327-b9ed1c76b728`; no answer had arrived
  at implementation time.
- UNKNOWN: native `UnitHasRelicSlot` return for nil/non-string arguments
  (Wrath lane documented numeric-1/nil usage errors — Retail bool path may
  differ); native `UnitBattlePetSpeciesID` coverage (wild vs owned vs
  critter species) and GUID-token acceptance; whether Retail master loot is
  reachable end-to-end (`legacy_loot_mode` interplay) and native
  `GiveMasterLoot` events/errors; `SetChatColorNameByClass` acceptance of
  prefixed (`CHAT_MSG_SAY`) or unknown group names and its return value.

## Tests

`tests/api_gaps_89.rs` (Retail-only): one direct two-input test and one
original-consumer test per API. RED recorded before implementation
(all eight selectors failed: nil-value calls / missing mixin); GREEN run
through the slot-0 runtime harness.

## Out of scope

Forever/Wrath/PTR registration (Forever keeps its class-triple inference
and its `UnitBattlePetSpeciesID` allowlist row), `GetSoundEntryCount`,
`DoesCurrentLocaleSellExpansionLevels`, `GetJournalInfoForSpellConfirmation`
(deferred: no pinned sound-kit/journal backing in-repo).
