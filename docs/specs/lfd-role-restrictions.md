# Dungeon finder role restrictions

Retail, PTR, and Mists `GetLFDRoleRestrictions(dungeonID)` return three booleans in tank, healer, damage order, from host-supplied per-dungeon observations. `A_Admin.SetGlobalObservations` accepts `lfdRoleRestrictions` as a JSON object keyed by dungeon ID with three boolean entries in each value on Retail, PTR, and Mists. On Retail and PTR, unknown keys error before mutation; Mists does not reject unknown keys. Forever rejects `lfdRoleRestrictions` before mutation. A missing row means no observed role locks, preserving the prior offline scenario. Other profiles retain the previous compatibility path.

**INFERRED, native UNKNOWN:** The pinned Retail `Blizzard_GroupFinder_Mainline.toc:14` selects `Mainline/LFDFrame.lua`. Lines 260–273 read the three lock booleans and determine whether all selected roles are restricted. No declaration was found in the pinned generated API documentation. This model does not infer any native dungeon or group eligibility policy.

- `tests/lfd_role_restrictions_consumer.rs` checks distinct host inputs through the original `LFDCheckRolesRestricted` function.

## Specific-dungeon header and random-slot membership

- VERIFIED: original Retail `Blizzard_GroupFinder/Shared/LFGFrame.lua:1875–1890,2189–2233` consumes header state and random slot count/indexed members. `Mainline/LFDFrame.lua:342–345` invokes the header mutation from the actual button.
- INFERRED: collapse state follows supplied header IDs and their supplied child group IDs. A random slot has an independently supplied ordered list of specific dungeon IDs; absent membership yields zero, and an absent index yields nil. Do not infer membership from catalog order.
- UNKNOWN: native header hierarchy, persistence, random membership derivation, order and locks.
