# Retail and Forever `issecurevariable` call contract

Evidence: clean-room 2026-12-20 item 12, native Retail `0x14056fc90` and Forever `0x140583710`.

## What it must do

- [ ] Accept the global-key form or the table-and-key form. Invalid arguments, including a nil table or nil key, raise `Usage: issecurevariable([table,] "variable")`.
- [ ] A successful call returns two results. The first is the security boolean. The second is the taint source string, or explicit nil for a secure slot.
- [ ] Keep existing table-slot taint lookup, numeric table keys, and global shadow-slot lookup. A secure store clears the tag of a slot: see [table field taint](table-field-taint.md).
- [ ] Keep the previous behavior on other profiles. This evidence covers the Retail and Forever builds only.
- [ ] `issecurevalue()` and `issecurevalue(nil)` return true, nil for every caller and never raise. VERIFIED for Retail, PTR, Forever and Mists (answer 425 B1a).
- [ ] `issecurevariable` and `issecurevalue` are in `_G` only, not in the secure environment: VERIFIED on Retail, PTR, Forever and Mists (answer 375 c1), INFERRED on Era and Anniversary, UNKNOWN on Wrath.

## Tests

`tests/issecurevariable_native_contract.rs` checks the exact error text, the explicit second result for secure and missing variables, and a tainted numeric slot with a distinct source. See the [taint system](../wiki/systems/taint-system.md) for slot lookup. `tests/sandbox_dangerous_globals.rs` checks the secure environment.
