# Secure environment of Forever

On Forever, as on Retail, the secure environment starts with the [fixed names](addon-load-phases.md)
and has nothing else that no registration gave it. There is no copy of `_G` and no metatable to it.

## What it must do

- [ ] The start list has 39 names; `math`, `string`, `table` and `bit` are copies. **VERIFIED** for Retail, PTR, Forever and Mists (clean-room answer 374).
- [ ] Each member has a flag: 1 only in `_G`, 2 only secure, 3 both with two functions. All 6,520 members that Forever shares with the Retail table have the same flag. **VERIFIED** (Forever 1.60.1.70707, answer 706).
- [ ] `data/project/secure-publication/forever-1-60-1-70707-difference.csv` has only what differs from Retail: 384 members with flag 3 (**VERIFIED**, 15 of `C_Item` **INFERRED**), six gamepad globals that are also on the login screens (**VERIFIED**), and 11 Retail members that Forever does not have (flag 0, **INFERRED**). `tools/gen_r88y_secure_publication.py` refuses a row that equals Retail.
- [ ] 232 Retail members have no recovered registration on Forever. They keep their Retail flag (**INFERRED**, answer 706).
- [ ] A part of both registration lists is unreadable. `data/project/secure-publication/unrecovered-globals.csv` has the native globals of the client captures without a row in the Retail table: 177 unit functions, such as `UnitClass` (answer 709), and 74 other ones, such as `SetPortraitTexture`. They get flag 3 in the game on Retail and Forever (**INFERRED**). Five of them, such as `UIReload`, are also on the login screens, as their Forever rows say.
- [ ] A member of the other screen kind is not in the secure environment. `_G` keeps the game functions on the login screens, as on Retail.
- [ ] GlobalStrings and the `LE_*` numbers are in both environments. **VERIFIED** on Retail, **INFERRED** on Forever.

## Implementation inventory

- `crates/sim-base/src/client_profile.rs::has_secure_publication_table`: Retail 12.1.5 and Forever.
- `crates/sim-loading/src/c_api/secure_publication.rs::publication_members`: the table of the client.
- `crates/sim-system/src/lua_api/env_init/enums.rs::publish_legacy_numbers`.

## Tests asserting this spec

- `tests/forever_secure_publication.rs`.

## Known gaps

- PTR is not measured and keeps the copy of `_G`.
