# Native name gate

An add-on asks `if SomeFunction then` to find the client version. A function that the real client does not have gives a wrong answer and hides an error. Retail, PTR and Forever publish only native names. Classic clients do not have the gate yet.

## What it must do

- [ ] Before the first stock Lua file, `_G` and each `C_*` table have only these functions: a name of the wowless list (`api_profile_<client>.rs`), a name of the keep list (`native_keep_<client>.rs`), or an internal name that starts with `__`. This applies to the login and character screens too.
- [ ] A `C_*` table that is not in the wowless list and has no member left is removed.
- [ ] A name that a stock or add-on file defines later stays. The gate runs once for each Lua environment, before the first stock file, so it removes only simulator registrations. Stock `Blizzard_Deprecated*` files define some removed names again if the CVar `loadDeprecationFallbacks` is on (default): `GetSpecialization` on Retail and PTR, `GuildInvite` and five other guild functions on all three clients, and the two old weapon option functions of `C_TransmogOutfitInfo` on PTR. Test: `a_stock_file_defines_a_removed_name_again`.
- [ ] PTR and Forever publish `C_TransmogOutfitInfo.GetOptionsForSlot` and `SetViewedOptionForSlot`, with the row field `type` and the event `VIEWED_TRANSMOG_OUTFIT_SLOT_OPTION_CHANGED`. Retail has the older weapon option names.
- [ ] No simulator code publishes another name later, also not after `Blizzard_EnvironmentCleanup`. Such code is corrected at its source; there is no second gate.
- [x] The keep list gives a reason for each name: a stock file uses or defines it, the API documentation declares it, the wowless list of the exact build has it, the census of native registrations has it, or it is a simulator tool. `tools/gen_native_keep.py` generates it.
- [ ] Simulator Lua sends events with `A_Admin.FireEvent`. No removed function stays available to add-on code.

`tests/native_name_gate.rs` examines both moments. The open points are not compiled yet.

## Limits

- The absence of a removed name is INFERRED, not VERIFIED: the name is in neither the wowless list nor the census, and neither source is proved complete.
- The census (`data/secure-publication`, Retail 70688) proves that the client image registers a name. It does not prove that a normal game session has the name. PTR and Forever use the same census (INFERRED). `C_CombatLog` is not taken from it: the client registers that table only under a condition, and the condition is not known.
- Undeclared members of `string`, `table` and `math` are not removed.
- The secure environment shares the `C_*` tables with `_G`. A name that only a secure file uses is visible in both.
