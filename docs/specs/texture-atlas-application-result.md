# Texture atlas application result

`Texture:SetAtlas` returns `true` or no value. VERIFIED for Retail, PTR, Forever and Mists (clean-room answer 453, part B); Era, Anniversary and Wrath: ASSUMPTION. Source: [atlas methods](../../crates/sim-frames/src/lua_api/frame/methods/widgets/texture/atlas.rs); [rendering architecture](../texture-atlas-system.md).

## What it must do

- [ ] After `SetAtlas`, `GetTexture` and `GetTextureFileID` read the file ID of the atlas file (Wowless suite), or its path when the bundled list does not have the file. Wrath reads the path.
- [x] A successfully resolved and applied atlas returns exactly one boolean `true`.
- [x] Like SetTexture, SetAtlas authenticates genuine secret-wrapper inputs before type validation, permits an untainted caller to decode them, and preserves secret-origin read restrictions until a public replacement. Retail 70448 original UnitFrameUtil arena-spec display exercises this path.
- [x] An omitted argument raises a usage error. An accepted input that does not apply an atlas returns no value. Numeric misses preserve the previous atlas. An unknown nonblank name changes nothing (VERIFIED Mists and Retail, INFERRED other clients): atlas name, texture and UV data stay. A blank string clears the atlas.
- [x] **VERIFIED (clean-room 2026-12-20 item 22, Retail 70688 and Wowforever 70707):** An explicit `nil` on a valid texture with a permitted call clears the atlas and returns zero Lua values. This is separate from the argument error for invalid non-nil input.
- [ ] `resetTexCoords` is a Lua truth value: each value but nil and false resets (clean-room answer 450, part 4: VERIFIED for Retail, PTR, Forever and Mists). `useAtlasSize` follows the same rule (INFERRED).
- [x] Real cached CaptureBar TextureKit consumers keep available neutral glow/spark textures visible, then consume updates, hidden/restored records, removal and unregister without vendor changes.
- [ ] Like `SetTexture`, `SetAtlas` marks a redraw only when a stored value changes: atlas, texture, texture coordinates, tiling, wrap modes, slices, size with `useAtlasSize`, secret state, or the parent button's slot. The same atlas with `useAtlasSize` after `SetSize`, or with `resetTexCoords` after `SetTexCoord`, resets them and redraws; a rotating status bar keeps its rotation (**INFERRED** simulator policy; native redraw behaviour is not observable).

## How it works

- [Texture atlas system](../texture-atlas-system.md).
- [UI widget supplied-state contract](ui-widget-manager-state.md).

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/widgets/texture/atlas.rs`: atlas argument validation, lookup and application.

## Tests asserting this spec

- `src/loader/tests/same_value_render_dirty.rs`: repeated, changed, reset and button-slot atlas calls.
- `tests/game_time_frame_perf.rs`: the same-day `GameTimeFrame_SetDate`.
- `tests/set_atlas_arguments.rs`: exact return count, known/missing/inactive/restored application and existing argument-validation regression.
- `tests/keep_models_82_currency.rs`: original Camelot account icon clears after an explicit false override through the same nil-atlas path.
- `tests/ui_widget_manager_bars_consumer.rs`: actual cached Lua/XML initial geometry/visibility, updates, zero neutral zone, hidden/restore, removal and unregister.
- `tests/texture_atlas_regressions.rs`: ten mutation/button-slot controls; additional known/unknown/numeric atlas controls preserve their original scopes.

At `5bd208dba`, seventeen scoped cases pass (argument2, bar1, atlas-regression10, HUD2, lifecycle2); three separate known/unknown/numeric controls also pass. Fresh normal startup is clean across all219 stderr lines; default offline/locked check exits0 with six inherited manifest deprecations and no source warnings. [Retained evidence](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/ui-widget-manager-state-2026-10-13/README.md#atlas-application-result-red-and-retail-green) owns exact receipts and historical failures. Native and parent acceptance remain OPEN.

## Known gaps (current cycle)

Historical genuine RED at `21aabeaf1`: existing argument validation PASS, application-result assertion FAIL with `actual=0`; cached bar assertion59 observes NeutralBar=true, Glow3=false and SparkNeutral=false despite expected atlases. Later phases were unreached in that attempt. Initial delimiter compilation failure at `d1c5b4cb8` executed zero cases and is not behavioral RED. Later Retail GREEN does not rewrite either failure.

- [x] Bounded PTR argument2/atlas-regression10 and actual cached bar1/HUD2 pass in separate executed scopes; [checkpoint](../wiki/investigations/integrated-source-and-factory-proof-2026-10-09.md#separate-ptr-and-owning-checkpoints--2026-10-13) owns receipts and reuse boundaries.
- [ ] Other-profile, native return parity and broader parent gates remain pending.

## Out of scope

- Non-nil native return parity: cached generated `SimpleTextureBaseAPIDocumentation.lua` has no Returns for SetAtlas; current Wowless `TextureBase.SetAtlas` schema has empty outputs. Cached `TextureUtil.lua::SetupTextureKitOnFrame` nevertheless assigns SetAtlas's result to `success` and uses it for `SetShown`. This conflict is retained, not resolved by invented native evidence.
- Vendor edits, atlas-catalog fabrication or unrelated texture behavior. Secret-wrapper authentication precedes the existing underlying atlas argument validation.
