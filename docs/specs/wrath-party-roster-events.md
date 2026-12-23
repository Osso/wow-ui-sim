# Wrath party roster events

Wrath is client 3.3.5a (build 12340, interface 30300). `FrameXML/PartyMemberFrame.lua` listens to `PARTY_MEMBERS_CHANGED`, not to `GROUP_ROSTER_UPDATE`.

## What it must do

- [ ] Each `GROUP_ROSTER_UPDATE` is followed by `PARTY_MEMBERS_CHANGED` and `RAID_ROSTER_UPDATE`. INFERRED: native order and conditions.
- [ ] Party frames show one frame for each party member.

## Tests asserting this spec

`tests/wrath_party_roster.rs`. Not run yet: the source was written without a build.
