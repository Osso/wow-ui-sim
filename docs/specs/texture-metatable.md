# Texture metatable access

## Contract

- Retail 12.1.5+ and Forever expose `GetTextureMetatable()` before addon loading.
- It returns the actual per-type metatable, not a fabricated method table. **INFERRED (Retail):** the no-argument query resolves the widget metatable cache without creating a live Texture or Frame. PTR and Forever use the same query (before, a Lua helper created a Frame and a Texture on each call).
- Like the existing FontString helper, an optional Texture argument selects that object's metatable.
- Repeated calls and calls with different ordinary textures return the same per-type metatable. Its `__index` methods operate on real Texture objects.
- Earlier Retail epochs and other profiles retain their prior global surface.

## Consumer and proof

Forever 1.60.1.69913 `Blizzard_UnitFrame/Mainline/UnitFrameUtil.lua:67` copies `GetTextureMetatable().__index` and uses its `IsObjectType` method. `tests/wowforever_texture_metatable.rs` loads that unmodified source and exercises metatable identity, type queries, and texture mutation through the real methods.

Retail 12.1.5.70448 moves this consumer to `Blizzard_UnitFrame/Shared/UnitFrameUtil.lua:119`. Its missing producer aborts the original file before role/PvP helpers are defined. `tests/retail_70448_startup_roots.rs` loads that complete original file and checks copied real-method dispatch; the initial test fails at line 119.

This preserves simulator metatable-helper behavior; optional-argument validation and native metatable mutation/security semantics are not established by this test.

**VERIFIED (publication):** `data/secure-publication/retail-12-1-5-70688.csv:5798` gives flag 3 in both contexts. `tests/workaround_consumer_models.rs` exercises the selected role icon utility with heights 17 and 29 and checks that loading it does not add an unused texture. Native allocation and argument semantics remain UNKNOWN.

## Related widget queries

- **INFERRED:** Retail and Forever `GetFontStringMetatable()` and Retail 12.1.5 / Forever `GetFrameMetatable()` select the actual widget-type method cache without creating a live region or frame. Explicit object arguments keep the existing `getmetatable` behavior except for Forever `GetFontStringMetatable()`, which ignores them. [Other clients](widget-metatable-queries.md) use the same queries.
- **VERIFIED (publication):** Retail `data/secure-publication/retail-12-1-5-70688.csv:5298` identifies FontString flag 3/both. The existing Retail Frame pair-list registration is preserved (R88i.1). Neither name has a pinned generated documentation declaration; the selected SharedXML `SecureUtil.lua:54–62` and RestrictedAddOnEnvironment `RestrictedFrames.lua:56` / `RestrictedExecution.lua:387` / `SecureHoverDriver.lua:28` use their no-argument method indices. Native allocation and optional argument rules are UNKNOWN.
- `tests/workaround_consumer_models.rs` exercises the original text scaling mixin with two strings and counts extra FontStrings; it also counts anonymous unparented Frame allocations during the actual selected restricted addon load with two different prior widgets.

**VERIFIED (Forever 70707, R88h219):** `GetFontStringMetatable()` reads its saved registry key, returns one value, ignores all arguments and creates no object. `Blizzard_SharedXML.toc:2,25` selects `SecureUtil.lua:54–62`; the original text scaling mixin renders two distinct strings without additional regions. Per-instance identity and restriction policy remain UNKNOWN.
