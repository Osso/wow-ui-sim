# Party invites

`C_PartyInfo.InviteUnit(targetName)` attempts a party invitation. Retail and Forever declare the function in their cached `PartyInfoDocumentation.lua` files.

## What it must do

- [ ] All clients except Wrath: `C_PartyInfo.InviteUnit` has one required `cstring` argument and no return values (Mists, Era and Anniversary `PartyInfoDocumentation.lua:139`). **INFERRED:** no other player exists, so the invited one joins at once and `GROUP_ROSTER_UPDATE` follows. A member who does not lead, a full group (5, raid 40) and a present member change nothing. The rows of an inactive group are not members of the new party.
- [x] Mists, Era and Anniversary show pending requests with `GetInviteConfirmationInvalidQueues` (`:90`) and the globals `GetNextPendingInviteConfirmation`, `GetInviteConfirmationInfo`, `GetInviteReferralInfo` and `RespondToInviteConfirmation` (`InviteConfirmationDialog.lua:8–49`). Result 4 of the info query is a table of role tokens (`GameDialogDefs.lua:439`), not a flag. **UNKNOWN:** results 7 to 11 on these clients.
- [ ] `A_Admin.SetPartyInvite(name)` supplies an invitation to the player: `PARTY_INVITE_REQUEST` opens the stock dialog, and without a name `PARTY_INVITE_CANCEL` closes it. `DeclineGroup()` ends it. INFERRED: `AcceptGroup()` joins the group of the inviter, who leads it.
- [ ] Native confirmation, event, and taint behavior remain UNKNOWN pending R88bl.

## How it works

- [Party API](../admin-api/party.md).
- [Party conversion](party-conversion.md).

## Implementation inventory

- `src/c_api/c_party_info.rs` — profile-gated registration.
- `src/lua_api/globals/group_verbs.rs` — the invited player joins the one party state.

## Tests asserting this spec

- `tests/classic_party_commands.rs` — classic invitation, limits and the pending request dialog.
- `tests/group_verbs.rs::the_invitation_dialog_joins_the_group_or_ends_the_offer` — invitation to the player, all clients.
- `tests/party_invite.rs` — Retail, PTR and Forever: required argument, zero return values, the new member, one `GROUP_ROSTER_UPDATE`, the party limit.
- AllTheThings wrapper probe — confirms the original wrapper finds `C_PartyInfo.InviteUnit` on Retail.

## Known gaps (current cycle)

- [ ] The invited player always accepts; replace this when R88bl provides native evidence. A name with a realm stays one name.

## Out of scope

Party request transport, confirmation UI, and taint behavior; native behavior remains under investigation.

## Outgoing confirmation requests

- VERIFIED declarations: Retail/Forever `PartyInfoDocumentation.lua:69,80,114,519`; PTR `:78,89,123,528`.
- INFERRED: `ConfirmInviteTravelPass(name,guid)`, `ConfirmInviteUnit(name)`, `ConfirmRequestInviteFromUnit(name,tank,healer,dps)` and `RequestInviteFromUnit(name,tank,healer,dps)` record the corresponding outgoing command, preserving omitted roles. `A_Admin.GetOutgoingPartyInvite()` reads the latest command, target, GUID and roles. No remote acceptance is simulated.
- [ ] Mists, Era and Anniversary have only the global `RequestInviteFromUnit(name)` (slash command and unit menu); it records the same request.
- UNKNOWN: native confirmation policy, validation and remote settlement.
- Original Retail consumers: `LFGUtil.lua:119`, `UnitPopupUtils.lua:102`, `QuestSession.lua:892,900`. Tests: `retail_namespace_consumers::original_party_invite_commands` and `original_quest_session_invite_confirmations`.
