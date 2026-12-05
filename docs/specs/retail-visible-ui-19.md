# Retail visible UI audit 19 producer contracts

VERIFIED: The pinned original Retail consumer paths below are selected in audit 19. Native acknowledgement behavior is UNKNOWN where noted. The simulator contracts are INFERRED from those consumers and the existing model, not native parity assertions.

## What it must do

- [ ] **INFERRED:** `/cancelform` accepts an empty matching macro payload, clears the active form, refreshes the stance bar and updates player display power. A nonmatching clause is not selected. Consumer: `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:413–417`, `Blizzard_ActionBar/Shared/StanceBar.lua:104–125`.
- [ ] **INFERRED:** Original dungeon, raid and legacy raid size choices update the corresponding local preference without changing the current instance record. Existing instance-observation reads remain unchanged until a choice is supplied. The original `SetRaidDifficulties` mapping coordinates the two raid preferences. Consumer: `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1473–1604`, `Blizzard_UnitPopup/Mainline/UnitPopup.lua:20–60`. VERIFIED declarations: `InstanceDocumentation.lua:199–229`.
- [ ] **INFERRED:** Confirming reset records one permitted local reset request; cancellation does not submit one. No unsupplied raid-lock settlement is simulated. Consumer: `Blizzard_StaticPopup_Game/GameDialogDefs.lua:638–646`. VERIFIED declaration: `InstanceDocumentation.lua:195`.
- [ ] **INFERRED:** A permitted non-owner signature appends the player name once and disables further signing. An owner rename updates the charter title and preserves supplied signatures. Both refresh the original petition view. Consumer: `Blizzard_UIPanels_Game/Mainline/PetitionFrame.lua:2–73`, `Blizzard_StaticPopup_Game/GameDialogDefs.lua:884–908`.
- [ ] **INFERRED:** `/usetoy` resolves the catalog name and admits a use request only for a collected, usable toy; the ID and name routes share the request producer. Consumer: `Blizzard_ChatFrameBase/Mainline/SlashCommandsOverrides.lua:28–33`. No toy-specific cooldown or effect is fabricated.
- [ ] **INFERRED:** `/summonpet` resolves an owned pet by displayed name (case-insensitive), and the existing modeled summon route selects the GUID. Consumer: `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1620–1635`, `Blizzard_Collections/Shared/Blizzard_PetCollection.lua:315–331`. VERIFIED declaration: `PetJournalInfoDocumentation.lua:19,261`; UNKNOWN first `FindPetIDByName` return, supplied as nil.
- [ ] **INFERRED:** The transfer log defaults to ready empty history; host `A_Admin.SetCurrencyTransferHistory(ready, json)` supplies an ordered list of transaction records independently of source-character data. A refresh shows loading, empty, or original populated rows according to supplied data. Consumer: `Blizzard_TokenUI/Blizzard_CurrencyTransfer.lua:663–770`. VERIFIED declarations: `CurrencyInfoDocumentation.lua:79–85,467–473,713–727`.
- [ ] **INFERRED:** `/guildinfo` displays the supplied guild identity and roster counts as a local system message. `/owner` formats the original channel-owner string as a local system reply with the joined channel and supplied owner. Consumer: `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:972–990,1097–1099`. VERIFIED string: `GlobalStrings.csv`, ID 9961 (`CHAT_CHANNEL_OWNER_NOTICE`). The exact native guild message and dispatch format remain UNKNOWN.

## How it works

- [Lua API](../lua-api.md)
- [Chat and events](../event-system.md)

## Implementation inventory

- `src/lua_api/globals/security/cmd_option.rs`, `real/shapeshift.rs` — macro selection and form state.
- `src/lua_api/globals/real/instance_legacy.rs`, `register.rs` — instance selection and request.
- `src/lua_api/globals/real/interaction_dialogs/petition.rs` — charter operations.
- `src/lua_api/globals/font_strings_collection/toy_box.rs` — toy request.
- `src/c_api/c_pet_journal/summon.rs` — owned-pet lookup and summon.
- `src/c_api/item_spell/c_currency/history.rs` — host history and query projections.
- `src/lua_api/globals/guild_probes.rs`, `real/display_channels.rs` — chat outputs.

## Tests asserting this spec

`tests/retail_visible_ui_18.rs`, `tests/fixtures/retail_visible_ui_19/`: original Retail controls and chat submission.

## Known gaps (current cycle)

UNKNOWN: native protected-action gates, force/dynamic instance transition, persistence, server reset settlement, charter server validation and close timing, toy effects, pet-name ambiguity/eligibility, currency log server chronology, native guild and channel notice formats.

## Out of scope

Native server settlement and unsupplied observations; changes to Blizzard Lua/XML; new availability on profiles not selected by this audit.
