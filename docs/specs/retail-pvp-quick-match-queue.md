# Retail Quick Match queue

The original PvP panel submits arena and battleground requests to the battlefield queue model.

## What it must do

- [ ] Arena Skirmish selection and Join Battle enter a visible queue slot; leaving clears it.
- [ ] Random Battlegrounds requests with ID zero enter a visible slot, not slot zero. QueueStatusFrame observes both join and leave. INFERRED: publish the status change synchronously after updating the model, consistent with other simulator UI-facing mutations.
- [ ] INFERRED: a supplied skirmish catalog record projects all documented `BattlemasterListInfo` fields; absent records return no values. The original button declares bracket 4, which can submit when no catalog record is supplied. Native group eligibility and slot allocation are unknown.
- [ ] VERIFIED (clean-room 541, 508-A): `JoinRatedBattlefield`, `JoinArena`, `JoinRatedSoloShuffle`, `C_PvP.JoinRatedBGBlitz` and `RequeueSkirmish` read no argument and return nothing. Without a selected role they report `ERR_LFG_NO_ROLES_SELECTED` and send no request.
- [ ] VERIFIED: `JoinArena` sends only for the selections 2, 3 and 5. INFERRED: the selection is the group size.
- [ ] VERIFIED: `RequeueSkirmish` does not ask for an earlier skirmish.
- [ ] INFERRED: a rated queue has the name of its stock button, and `GetBattlefieldStatus` gives its team size and the rated flag.
- [ ] VERIFIED: `BattlefieldMgrQueueRequest`, `BattlefieldMgrQueueInviteResponse`, `BattlefieldMgrEntryInviteResponse` and `BattlefieldMgrExitRequest` are empty in the client itself.
- [ ] INFERRED: retain existing single-queue slot behavior for IDs in range; requests outside that range use slot 1.

## Implementation inventory

- `crates/sim-social/src/c_api/c_pvp/rated_queues.rs` — rated queues, requeue and the empty battlefield manager calls.
- `crates/sim-social/src/c_api/c_pvp/skirmish.rs` — supplied records and skirmish submission.
- `crates/sim-social/src/lua_api/globals/battlefield_verbs.rs` — visible queue producer.

## Evidence

VERIFIED: Retail/PTR/Forever `Blizzard_APIDocumentationGenerated/PvpInfoDocumentation.lua:759` declares `GetSkirmishInfo`; Retail `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.xml:1248` declares bracket 4 and its Lua:738–749,844,853 reads and submits it. `Blizzard_QueueStatusFrame/Mainline/QueueStatusFrame.lua:684–685` enumerates positive queue slots.

## Tests asserting this spec

- `tests/blizzard_pvp_state_consumers.rs`
- `tests/documented_client_functions.rs`

## Out of scope

Server matchmaking and simultaneous queues.
