# Dungeon finder role restrictions

Retail `GetLFDRoleRestrictions(dungeonID)` returns three booleans in tank, healer, damage order, from host-supplied per-dungeon observations. `A_Admin.SetGlobalObservations` accepts `lfdRoleRestrictions` as a JSON object keyed by dungeon ID with three boolean entries in each value. A missing row means no observed role locks, preserving the prior offline scenario. Other profiles retain the previous compatibility path.

**INFERRED, native UNKNOWN:** The pinned Retail `Blizzard_GroupFinder_Mainline.toc:14` selects `Mainline/LFDFrame.lua`. Lines 260–273 read the three lock booleans and determine whether all selected roles are restricted. No declaration was found in the pinned generated API documentation. This model does not infer any native dungeon or group eligibility policy.

- `tests/lfd_role_restrictions_consumer.rs` checks distinct host inputs through the original `LFDCheckRolesRestricted` function.
