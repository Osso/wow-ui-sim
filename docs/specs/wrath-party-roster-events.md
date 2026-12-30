# Wrath party roster events

Wrath is client 3.3.5a (build 12340, interface 30300). `FrameXML/PartyMemberFrame.lua` listens to `PARTY_MEMBERS_CHANGED`, not to `GROUP_ROSTER_UPDATE`.

## What it must do

- [ ] A group change sends `PARTY_MEMBERS_CHANGED` and `RAID_ROSTER_UPDATE`, and no `GROUP_ROSTER_UPDATE`: no file of the 3.3.5a UI names that event. INFERRED: native order and conditions.
- [ ] Party frames show one frame for each party member.

## Tests asserting this spec

- `tests/wrath_party_roster.rs`: the party frames.
- `tests/group_verbs.rs`: the events of each group function.
