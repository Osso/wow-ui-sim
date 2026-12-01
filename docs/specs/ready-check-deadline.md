# Ready-check deadline

The original slash command starts a ready check. The original party portraits consume its status and finish events. Camelot 70707 selects `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1275–1278` and `Blizzard_UnitFrame/Mainline/PartyMemberFrame.lua:573–580,682–693`; `PartyInfoDocumentation.lua:838–870` declares the events, including the `preempted` Boolean on `READY_CHECK_FINISHED`.

## What it must do

- [ ] A started check counts down from its stored deadline. It returns remaining whole seconds rounded down, including zero during the last partial second. **VERIFIED** for the native 70707 and 70688 time reads (R88h141).
- [ ] Unanswered modeled party members remain waiting until expiration. After expiration, `GetReadyCheckStatus` gives zero values. **VERIFIED** for the native deadline read; the simulator does not change its existing manual confirmation projection here.
- [ ] **INFERRED** event order (R88h141): retire the check before sending one `READY_CHECK_FINISHED(false)` at the first simulation tick at or after expiration; do not synthesize per-member confirmation. The original portrait owns the transition from waiting to its AFK display; that icon is not an API status.

## Tests asserting this spec

- `tests/forever_audit6_consumers.rs`: `party_ready_check_icons_finish_at_the_deadline`.
