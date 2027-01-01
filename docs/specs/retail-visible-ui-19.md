# Retail visible UI audit 19 producer contracts

VERIFIED: The pinned original Retail consumer paths below are selected in audit 19. Native acknowledgement behavior is UNKNOWN where noted. R88h175 adds native evidence for Retail 70688. Where not measured, the simulator contracts remain INFERRED from the consumers and existing model.

## What it must do

- [ ] **VERIFIED R88h175:** a matched empty macro payload returns two values and wins; a failed match returns zero values. `CancelShapeshiftForm` returns zero values and requires a local player and a current form with a matching effect. Refreshing the stance bar and display power remains an INFERRED simulator policy. Consumer: `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:413–417`, `Blizzard_ActionBar/Shared/StanceBar.lua:104–125`.
- [ ] **INFERRED:** Original dungeon, raid and legacy raid size choices update the corresponding local preference without changing the current instance record. Existing instance-observation reads remain unchanged until a choice is supplied. The original `SetRaidDifficulties` mapping coordinates the two raid preferences. Consumer: `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1473–1604`, `Blizzard_UnitPopup/Mainline/UnitPopup.lua:20–60`. VERIFIED declarations: `InstanceDocumentation.lua:199–229`.
- [ ] **INFERRED:** Confirming reset records one permitted local reset request; cancellation does not submit one. No unsupplied raid-lock settlement is simulated. Consumer: `Blizzard_StaticPopup_Game/GameDialogDefs.lua:638–646`. VERIFIED declaration: `InstanceDocumentation.lua:195`.
- [ ] **INFERRED:** A permitted non-owner signature appends the player name once and disables further signing. **VERIFIED R88h175:** a rename requires a current petition GUID and a passing name validator, reports a validation error on failure, and submits the name and GUID on acceptance. The wrapper does not authenticate the owner. The existing local owner-only title update, signer retention, and petition refresh remain INFERRED settlement policy; complete locale validation is UNKNOWN. Consumer: `Blizzard_UIPanels_Game/Mainline/PetitionFrame.lua:2–73`, `Blizzard_StaticPopup_Game/GameDialogDefs.lua:884–908`. All clients have both functions; test of the Classic windows: `tests/classic_item_text_and_petition.rs`.
- [ ] **VERIFIED R88h175:** `UseToyByName` accepts item links or full names using ASCII case folding and first equal catalog entry; a miss submits ID zero. Both wrappers return zero values and share a query. `UseToy` requires a player and a per-item precheck; exact precheck semantics are UNKNOWN (existing simulator collection and usability check retained). Consumer: `Blizzard_ChatFrameBase/Mainline/SlashCommandsOverrides.lua:28–33`. No toy-specific cooldown or effect is fabricated.
- [ ] **VERIFIED R88h175:** `FindPetIDByName` matches each owned entry by two full ASCII case-insensitive names in entry order, then searches the catalog. Return two results on success (numeric species ID and pet GUID or explicit nil), zero on miss. Custom name then species name and the field meanings are INFERRED from native and consumer evidence. The modeled summon route selects the GUID. Consumer: `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1620–1635`, `Blizzard_Collections/Shared/Blizzard_PetCollection.lua:315–331`. VERIFIED declaration: `PetJournalInfoDocumentation.lua:19,261`.
- [ ] **INFERRED:** The transfer log defaults to ready empty history; host `A_Admin.SetCurrencyTransferHistory(ready, json)` supplies an ordered list of transaction records independently of source-character data. A refresh shows loading, empty, or original populated rows according to supplied data. Consumer: `Blizzard_TokenUI/Blizzard_CurrencyTransfer.lua:663–770`. VERIFIED declarations: `CurrencyInfoDocumentation.lua:79–85,467–473,713–727`.
- [ ] **VERIFIED R88h175:** `GuildInfo` returns zero values and publishes two local lines (`GUILD_NAME_TEMPLATE`, then `GUILD_INFO_TEMPLATE` with month, day, year and two counts) only when player and guild resolve. Supply creation date and account count via `A_Admin.SetGuildInfo`; the simulator does not invent missing observations and displays only the name if those fields are absent. `DisplayChannelOwner` returns no owner string; the existing local system reply uses `CHAT_CHANNEL_OWNER_NOTICE` for the supplied owner. Consumer: `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:972–990,1097–1099`. VERIFIED string: `GlobalStrings.csv`, ID 9961 (`CHAT_CHANNEL_OWNER_NOTICE`). The downstream native chat event remains UNKNOWN for both.

## How it works

- [Lua API](../lua-api.md)
- [Chat and events](../event-system.md)

## Implementation inventory

- `src/lua_api/globals/security/cmd_option.rs`, `real/shapeshift.rs` — macro selection and form state.
- `src/lua_api/globals/real/instance_legacy.rs`, `register.rs` — instance selection and request.
- `src/lua_api/globals/real/interaction_dialogs/petition.rs` — charter operations.
- `src/lua_api/globals/font_strings_collection/toy_box.rs` — toy request.
- `crates/sim-housing/src/c_api/c_pet_journal/summon.rs` — owned-pet lookup and summon.
- `crates/sim-items/src/c_api/item_spell/c_currency/history.rs` — host history and query projections.
- `src/lua_api/globals/guild_probes.rs`, `real/display_channels.rs` — chat outputs.

## Tests asserting this spec

`tests/retail_visible_ui_18.rs`, `tests/fixtures/retail_visible_ui_19/`: original Retail controls and chat submission.

## Known gaps (current cycle)

UNKNOWN: native protected-action gates, force/dynamic instance transition, persistence, server reset settlement, charter server validation and close timing, toy effects, pet-name ambiguity/eligibility, currency log server chronology, native guild and channel notice delivery, name validation rules, exact toy admission and cooldown timing, and missing guild creation/account observations.

## Out of scope

Native server settlement and unsupplied observations; changes to Blizzard Lua/XML; new availability on profiles not selected by this audit.
