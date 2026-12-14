# ContentTrackingUtil pre-load defaults

## Contract

- `ContentTrackingUtil` is a plain Lua table owned by Blizzard code (`Blizzard_ContentTracking/ContentTrackingManager.lua`, `## AllowLoad: Game`, runtime-selected on Retail, PTR and Forever; absent from the Mists/Wrath/Era/Anniversary caches). The manager replaces the whole table when it loads, so simulator defaults only serve callers that run before that load.
- The manager's helpers are Blizzard Lua, not native `C_` functions: `IsTrackingModifierDown = IsShiftKeyDown`, `IsContentTrackingEnabled()` reads the manager flag seeded from `C_ContentTracking.GetCollectableSourceTrackingEnabled()` and updated by `CONTENT_TRACKING_IS_ENABLED_UPDATE`, `ProcessChatLink` reports whether a `CHATLINK` modified click hit an active chat window, and `MakeCombinedID`/`SplitCombinedID` pack/unpack with offset 1000. VERIFIED (clean-room census): `MakeCombinedID`/`SplitCombinedID` are not native in either build, so they are not modeled in Rust.
- Pre-load defaults therefore stay Lua (`src/lua_api/workarounds/temporary/content_tracking_defaults.rs`) and keep the base answers on every profile. The native `C_ContentTracking` surface (tracked IDs, collectable-source flag, catalog, tracking actions) is the Rust-owned model in `src/c_api/c_content_tracking.rs` and is unchanged.

## Publication

- Unchanged from base on all profiles: temporary Lua defaults pre-load, Blizzard Lua replaces the table on Retail/PTR/Forever full loads.

## Tests asserting this spec

- `tests/keep_models_89.rs` deliberately has no selector for this surface (preservation, not a contract change).
- `tests/blizzard_content_tracking_loads.rs` — manager load replaces the defaults on full loads.

## Open questions

- Whether any consumer reaches the defaults before the manager loads in a stock full load (UNKNOWN; the defaults exist for partial loads).
