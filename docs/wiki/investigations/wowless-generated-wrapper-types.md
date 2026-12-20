# Wowless generated wrapper types

The `wowless-pass-v2` fixture can report an `impltype` failure for a Blizzard Lua wrapper that upstream Wowless expects to be Lua. Check fixture metadata before changing the simulator.

## Cause

VERIFIED: The pinned Wowless `wow` and `wowf` configurations list names under `addon.overwritten_apis` with empty YAML values. The upstream parser supplies a truthy empty table for an empty mapping value. `tools/gentest.lua` sets `overwritten`, and `generated.lua` selects `checkLuaFunc` rather than testing for a native function.

VERIFIED: The v2 fixture generator checks `tpath(...) is not None`. Its YAML reader represents a present empty value and a missing key as `None`. The fixture emits plain `true`, so its test expects a native implementation where upstream expects Lua.

VERIFIED at lane I base `ea6f72add3`: 18 `generated.apiNamespaces.*.impltype` leaves per profile match this fault. The selected `Blizzard_Deprecated` files assign 15 housing wrappers. `Blizzard_SharedTalentUI` assigns `C_Traits.GetConditionInfo`, `GetEntryInfo`, and `GetTreeInfo`. This finding does not classify the other implementation-type failures.

Keep the fixture unchanged during a base/head comparison. A separate importer revision should test mapping-key presence, preserve the Lua wrappers, and capture a new baseline.

## Sources

- Wowless `74352f0cca5771652346baf862081ec87ebbe129`: `data/products/{wow,wowf}/config.yaml`, `wowapi/cyaml.c:170–214`, `tools/gentest.lua`, and `addon/Wowless/generated.lua`.
- Local handoff `wowless-pass-v2/make_fixture.py` and lane `wowless-generated-i` report, `logs/wrapper-metadata-proof.json`, and `logs/wowless-wrong-fixture-paths.json`: fixture and pinned UI evidence for each leaf.

## See Also

- [[consumer-selection-and-red-proof]] — verify that the profile selects the wrapper source before classifying a failure.
