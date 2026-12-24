# Party invites

`C_PartyInfo.InviteUnit(targetName)` attempts a party invitation. Retail and Forever declare the function in their cached `PartyInfoDocumentation.lua` files.

## What it must do

- [x] Publish `C_PartyInfo.InviteUnit` on Retail and Forever with one required `cstring` argument and no return values.
- [x] **INFERRED (simulator mapping):** do not change local group state, fire events, or show popups; group membership changes only after server acceptance.
- [x] Mists, Era and Anniversary: `C_PartyInfo.InviteUnit` (`PartyInfoDocumentation.lua:139`). **INFERRED:** no other player exists, so the invited one joins at once and `GROUP_ROSTER_UPDATE` follows. A member who does not lead, a full group (5, raid 40) and a present member change nothing. The rows of an inactive group are not members of the new party.
- [x] The same clients show pending requests with `GetInviteConfirmationInvalidQueues` (`:90`) and the globals `GetNextPendingInviteConfirmation`, `GetInviteConfirmationInfo`, `GetInviteReferralInfo` and `RespondToInviteConfirmation` (`InviteConfirmationDialog.lua:8–49`). Result 4 of the info query is a table of role tokens (`GameDialogDefs.lua:439`), not a flag. **UNKNOWN:** results 7 to 11 on these clients.
- [ ] Native confirmation, event, and taint behavior remain UNKNOWN pending R88bl.

## How it works

- [Party API](../admin-api/party.md).
- [Party conversion](party-conversion.md).

## Implementation inventory

- `src/c_api/c_party_info.rs` — profile-gated registration and server-mediated no-local-mutation mapping.

## Tests asserting this spec

- `tests/classic_party_commands.rs` — classic invitation, limits and the pending request dialog.
- `tests/party_invite.rs` — required argument, zero return values, unchanged group state, no invite-related events or popups.
- AllTheThings wrapper probe — confirms the original wrapper finds `C_PartyInfo.InviteUnit` on Retail.

## Known gaps (current cycle)

- [ ] Replace the inferred no-local-mutation mapping when R88bl provides native evidence.

## Out of scope

Party request transport, confirmation UI, event emission, and taint behavior; native behavior remains under investigation.

## Outgoing confirmation requests

- VERIFIED declarations: Retail/Forever `PartyInfoDocumentation.lua:69,80,114,519`; PTR `:78,89,123,528`.
- INFERRED: `ConfirmInviteTravelPass(name,guid)`, `ConfirmInviteUnit(name)`, `ConfirmRequestInviteFromUnit(name,tank,healer,dps)` and `RequestInviteFromUnit(name,tank,healer,dps)` record the corresponding outgoing command, preserving omitted roles. `A_Admin.GetOutgoingPartyInvite()` reads the latest command, target, GUID and roles. No remote acceptance is simulated.
- UNKNOWN: native confirmation policy, validation and remote settlement.
- Original Retail consumers: `LFGUtil.lua:119`, `UnitPopupUtils.lua:102`, `QuestSession.lua:892,900`. Tests: `retail_namespace_consumers::original_party_invite_commands` and `original_quest_session_invite_confirmations`.
