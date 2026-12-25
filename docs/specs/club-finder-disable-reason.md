# Club finder disable reason

Clients: all except Wrath, which has no club finder.

- `C_ClubFinder.GetClubFinderDisableReason()` returns nil when nothing disables the finder, so the stock guild and community finder entries open. Muted is 0, which is true in Lua.
- It returns `Enum.ClubFinderDisableReason` from the account state: Muted (0), Silenced (1), VeteranTrial (2). Only Retail, PTR and Forever have a silence input.
- INFERRED: with several restrictions, the lowest value is returned.

Test: `tests/club_finder_disable_reason.rs`.
