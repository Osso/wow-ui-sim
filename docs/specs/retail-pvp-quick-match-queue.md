# Retail Quick Match queue

The original PvP panel submits arena and battleground requests to the battlefield queue model.

## What it must do

- [ ] Arena Skirmish selection and Join Battle enter a visible queue slot; leaving clears it.
- [ ] Random Battlegrounds requests with ID zero enter a visible slot, not slot zero. QueueStatusFrame observes both join and leave. INFERRED: publish the status change synchronously after updating the model, consistent with other simulator UI-facing mutations.
- [ ] INFERRED: a supplied skirmish catalog record projects all documented `BattlemasterListInfo` fields; absent records return no values. The original button declares bracket 4, which can submit when no catalog record is supplied. Native group eligibility and slot allocation are unknown.
- [ ] INFERRED: retain existing single-queue slot behavior for IDs in range; requests outside that range use slot 1.

## Implementation inventory

- `src/c_api/c_pvp/skirmish.rs` — supplied records and skirmish submission.
- `src/lua_api/globals/battlefield_verbs.rs` — visible queue producer.

## Evidence

VERIFIED: Retail/PTR/Forever `Blizzard_APIDocumentationGenerated/PvpInfoDocumentation.lua:759` declares `GetSkirmishInfo`; Retail `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.xml:1248` declares bracket 4 and its Lua:738–749,844,853 reads and submits it. `Blizzard_QueueStatusFrame/Mainline/QueueStatusFrame.lua:684–685` enumerates positive queue slots.

## Tests asserting this spec

- `tests/blizzard_pvp_state_consumers.rs`

## Out of scope

Server matchmaking and simultaneous queues.
