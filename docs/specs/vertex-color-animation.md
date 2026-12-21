# VertexColor animation

Patch 10.2.5 introduces texture vertex-color interpolation. [Literal source](../../data/patch-api/sources/10.2.5-api-changes.txt), lines 15–47, specifies individual RGBA interpolation and equivalent two-second red/blue BOUNCE Lua/XML examples. The active retail cache's `Blizzard_APIDocumentationGenerated/SimpleAnimVertexColorAPIDocumentation.lua` specifies four endpoints: setters take one non-nil ColorMixin `colorRGBA`; getters return one non-nil ColorMixin `colorRGBA`. [Publication audit](patch-10-2-5-publication-sweep.md) remains separate from behavioral proof.

## What it must do

- [x] Receiver-scope repair, current bounded 7/7 runtime proof: the four endpoint methods are available only on actual `VertexColor` animation tables, not ordinary widgets, animation groups or other animation types. Applicable Retail method-diff baseline and discovery captures remain unchanged.
- [x] `SetStartColor`/`SetEndColor` accept complete RGBA color objects; `GetStartColor`/`GetEndColor` return color objects exposing `GetRGBA`, not four numbers. Endpoint state is independent of texture state.
- [x] Animate each RGBA component from start to end without color-space conversion; apply to texture owner or resolved animation child target, leaving other textures unchanged.
- [x] Run the literal two-second BOUNCE example through both directions and repeat; reverse playback starts at the end of the existing group timeline.
- [x] XML `StartColor`/`EndColor` configure the same endpoints and produce the same output as Lua; omitted XML alpha is one, matching `CreateColor(r,g,b)`.
- [x] **Modeled inference:** snapshot endpoint channels and return independent color objects. Native aliasing policy is unknown.
- [ ] **Modeled inference, untested:** endpoint defaults are opaque white; invalid ordinary arguments require a table with numeric RGBA channels. No initial-default assertion or invalid-color argument tests ran; native default/coercion/error policy is unknown.
- [x] **Modeled inference:** smoothing changes time progress, not channel color space: NONE linear, IN quadratic ease-in, OUT quadratic ease-out, IN_OUT piecewise quadratic. Start/end delays use the existing group scheduler. Native smoothing curve parity is unknown.
- [x] **VERIFIED (item 48(1)):** `Texture:SetVertexColor` packs each supplied channel: narrow to float32, clamp to `[0,1]`, multiply by `255.0f`, add `0.5f`, then truncate to a byte. `GetVertexColor` returns the decoded bytes for all four channels. Retail multiplies by the float32 with bits `0x3b808081`; Forever divides by `255.0f`. PTR, Mists, Wrath, Era and Anniversary use the Retail decoder in the simulator; their native decode behavior is **UNVERIFIED**.
- [x] **VERIFIED (item 48(a–b)):** Each vertex-color animation sample writes to the same Texture vertex-color state as `SetVertexColor`, with no overlay. Pack both endpoints before blending. The helper uses `w = trunc(progress_f32 * 255.0f)`, `imul` and `>>8`. For 255 to 0, progress 0.25 gives byte 192 and progress 0.5 gives byte 128. **INFERRED:** for `w < 255`, the operations and those two samples support `start + (((end - start) * w) >> 8)` with a signed arithmetic shift for each B, G, R and A byte. **VERIFIED (item 49(a)):** at `w = 255`, the helper copies the packed end color instead of blending.
- [x] **VERIFIED (item 48(c)):** Animated alpha replaces the shared scalar read by `GetAlpha`; it does not multiply by the former scalar. See [Texture scalar alpha](texture-scalar-alpha.md).
- [x] **VERIFIED (items 48(d), 49(d)):** Stop and Hide do not apply a final sample or restore the old RGBA. The color stays at the last written bytes.
- [x] **VERIFIED (item 49(a–b)):** On forward completion, the tick applies the packed end color before the animation and group `OnFinished` callbacks. `Finish()` during playback requests a stop at the current cycle boundary. It writes nothing immediately, playback continues, and the boundary sample is applied without restarting the loop.
- [x] **VERIFIED (item 49(c)):** `SetToFinalAlpha` does not control VertexColor. In the simulator, pause freezes progress and replay writes the new sample at its start time.

### Native addresses (item 48)

Addresses are for Retail 70688 / Forever 70707, respectively.

| Operation | Retail | Forever |
|---|---|---|
| `GetVertexColor` wrapper, getter, decoder | `0x14497f9d0 → 0x1407bcdc0`, `0x140809200` | `0x144de8dc0 → 0x140882f20`, `0x1405de080` |
| Packing parser and common setter | `0x140802320`, `0x1405525e0` | `0x1407d3440`, `0x140565c10` |
| `GetAlpha` wrapper, getter, decoder | `0x14497f990 → 0x1407bb900`, `0x140802070` | `0x144de8d80 → 0x140881b30`, `0x1408725b0` |
| Animation start and end endpoint writers | `0x14093c248`, `0x14093b878` | `0x140969159`, `0x1409687e9` |
| Per-frame apply and byte blend | `0x14055a5b0`, `0x14055a600` | `0x14056dbe0`, `0x14056dc30` |
| Animation Stop; group Stop | `0x1408c56b0`; `0x1408ddc70 → 0x14054ba20` | `0x14095df50`; `0x1408d10f0 → 0x14055f050` |
| Group Finish; Texture Hide | `0x1408cd7e0`; `0x1407ce350 → 0x1405170c0` | `0x1408c1690`; `0x140894e50 → 0x140529c40` |

The packing conversions to byte are at `0x140802480` / `0x1407d35a0` (`SetAlpha` parser calls `0x1407be366` / `0x140884406`). The common setter writes `Texture+0x174` at `0x140552674` / `0x140565ca4` and `Texture+0x148` at `0x14055267e` / `0x140565cae`. The Retail decoder multiplies at `0x140809217` and `0x14080922d`; Forever divides at `0x1405de086` and `0x1405de0a2`. `GetAlpha` uses separate reciprocal decoders on both builds (multiply at `0x1408020b7` / `0x1408725f7`).

### Native completion addresses (item 49)

| Operation | Retail 70688 | Forever 70707 |
|---|---|---|
| Final progress; VertexColor apply | `0x1405574a0`; `0x14055a5b0` | `0x14056aad0`; `0x14056dbe0` |
| Common end-color write | `0x1405525e0` | `0x140565c10` |
| Animation then group `OnFinished` | `0x14054cbac`; `0x14054bb60` | `0x1405601dc`; `0x14055f190` |
| Set pending finish; suppress loop restart | `0x1408cd8ad`; `0x14054d308` | `0x1408c175d`; `0x140560938` |
| `SetToFinalAlpha` flag consumer | `0x14052dcf0` | `0x140540a30` |

## How it works

- [Animation factory contract](animation-factory.md).
- [Lua API architecture](../lua-api.md).
- [Widget state and rendering](../widget-system.md).

## Implementation inventory

- `src/lua_api/animation.rs`: animation endpoint state.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/vertex_color.rs`: RGBA endpoint snapshots, independent color objects, byte interpolation, smoothing and texture target application.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/`: playback lifecycle and direction-aware boundary reflection; `animations.rs` connects stop/restart.
- `src/lua_api/frame/methods/button_anchor_hierarchy/mod.rs`: retains the four-method static Rust-function registration helper, no longer called on the shared animation method table.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/creation.rs`: attaches those methods directly to the rooted, cached `VertexColor` Lua frame table during `CreateAnimation`, before template application. XML creation uses the same factory. Ordinary-widget metatable enumeration remains unchanged; animation/group frames still use `WidgetType::Frame` plus `object_type_name`.
- `src/xml/types_animation.rs`: parsed endpoint elements.
- `src/loader/helpers_anim.rs`: shared XML endpoint application.

## Tests asserting this spec

- Items 48–49: `tests/vertex_color_animation.rs` checks exact byte interpolation, scalar replacement, completion before callbacks, pending Finish at the loop boundary, and retention on Stop and Hide. `tests/methods_texture.rs` and `tests/texture_alpha.rs` check exact color and alpha readback.

- `tests/vertex_color_animation.rs`: **6/6 GREEN**, exit0, at source `080833f1d182caaa762c734a988847edd20f633b`; endpoint objects, channel interpolation, bounce/reverse, smoothing/delays, target isolation, pause/resume/restoration/replay and actual addon XML loading. GREEN3176 runtime `runtime-scoped-20261013T013111696766Z`, artifact epoch `admitted-native-20261013T011400020026Z`; recorded compile/runtime source maps equal and saved seals unchanged by stat receipt. Public packet not yet retained; no public evidence link claimed.

- `vertex_color_animation_endpoints_are_scoped_to_vertex_color_receivers`: new focused actual-lookup test checks four usable VertexColor endpoints, RGBA snapshots and absent methods on Frame, Texture, AnimationGroup and every other modeled animation type. Current bounded run passes this receiver test and six existing controls, 7/7, exit0. Prior 6/6 GREEN remains historical.
- Retained receiver-leak RED at `080833f1d`: `method_diff_coverage` missing snapshot PASS, extra snapshot FAIL with 64 extras (four endpoints × 16 ordinary widget types), exit 101. Receipt retained privately; no public packet claimed. Current focused lookup plus six controls pass 7/7; both applicable method comparisons pass 2/2. Graph consistency is not native parity; public packet retention awaits main publication.

## Known gaps (current cycle)

- [ ] Item 48 covers ordinary uniform Texture targets. Native behavior for gradient targets, Lua callback side effects and GPU consumption remains unknown.

- Historical RED at `6c4f39abc3b8a3987e7d45baca80271fa233091d`: six selected tests failed at missing `SetStartColor`; no downstream assertions reached. Production now committed and bounded GREEN above reaches those assertions; historical receipt remains unchanged.
- [ ] Explicit XML alpha, ordered-group composition and large-delta crossing proof require bounded tests before claiming those boundaries.

## Out of scope

Other native or historical parity, security parity, invalid-argument compatibility, multi-group conflict resolution, nontexture color animation, other animation features, vendor changes and animation-system redesign. Publication fixtures and frozen historical evidence are parent-owned reconciliation, not behavioral proof.
