# Wrath autocomplete fixture and legacy query boundary

F09's modern addon/mixin prerequisites prevented native autocomplete consumers from running. Load the active profile's committed FrameXML before testing the original singleton box, result buttons and editbox callbacks. [Contract](../../specs/wrath-autocomplete-results.md) owns requirements, test scope and gaps.

## Root cause and correction

Native `AutoComplete_Update` passes `(text, include, exclude, count, cursor)` and consumes separate returned strings. The existing global forwarded modern `(text, count, cursor, allowFullMatch, include, exclude)` arguments and returned a table. Source-bound fixture-only RED at `c4664700f` reached the original consumer: the ALL include mask failed signed-limit conversion at argument two. Direct string-result updating passed. An initial small-mask probe used a missing list alias and never queried; it is excluded from producer RED evidence. Its corrected template-based case has genuine original-consumer RED at `14f3c5d8b` and GREEN at `c522c9d87`, using byte-identical test source.

The C API model now has a Wrath-specific query projection over existing friend GUIDs and active party identities. A real legacy-global boundary performs Lua 5.1 scalar coercion and pushes separate strings, including zero returns on misses. The modern namespace and non-Wrath global forwarder are separate; Wrath has no alternate modern-table result path. All 33 adapted original cases and five valid added cases pass at `db793e416`; their source remains unchanged at `c522c9d87`, where the corrected extra probe passes. Retail's 67 bounded cases pass before and after; both current stock Lua-error arrays are empty, full-feature checks warn zero and formatting passes. The owning contract separates these receipts from held model/parity gaps.

## Coverage boundaries

Native fixtures retain shared query, result, selection, click, clear, template and dismissal assertions. Literal modern callback setters, popup mixins/pools, scroll widgets, tooltip/icon rows and independent popup instances remain original modern assertions, not synthesized native libraries. By user decision (EXCL-1, 2026-10-22), 26 modern-only Blizzard_AutoComplete / AutoCompletePopupList rows are excluded on Wrath as not applicable to 3.3.5, using `post_wrath_ui_fixture!`; their bodies and other-profile compilation remain unchanged. The `blizzard_auto_complete_load::blizzard_auto_complete_allowload_both_loads_in_game_and_glue_scopes` row stays compiled and failing on Wrath as an evidence gap. Native GlueXML availability remains unverified.

Build 12340 authority is the 2026-10-21 laptop relay `autocomplete-results-12340.md`, static reconstruction only. Cached Lua/XML expectations are INFERRED, not native-client execution. Guild/native-presence identity links, incomplete friend identities, whisper history, recency and UTF-8/case-helper edge parity remain outside this bounded model.

## Sources

- [Contract and test inventory](../../specs/wrath-autocomplete-results.md)
- [C API query projection](../../../crates/sim-social/src/c_api/c_auto_complete/wrath.rs)
- [Real legacy global](../../../crates/sim-social/src/lua_api/globals/real/wrath_autocomplete.rs)
- [Native fixture](../../../tests/common/wrath_autocomplete.rs)

## See Also

- [Addon loading](../../addon-loading-pipeline.md) — native core order before dependent consumers
- [Lua API](../../lua-api.md) — environment and binding boundary
