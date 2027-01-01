# Animation transforms

Status: producer `269ed6f17` replaces the passive scaffold; historical behavioral RED accepted. Bounded producer GREEN accepted from the sealed component receipts below. No native, full-profile, startup, format or type-check acceptance is implied.

Translation, Scale and Rotation preserve supplied Lua/XML configuration. Translation changes only the drawing. Items without VERIFIED or INFERRED are **simulator policy, not native parity**; historical behavioral RED and post-GREEN receipts are recorded below. Public sources establish signatures and consumption, not interpolation/restoration semantics. See [Path](path-control-point.md), [VertexColor](vertex-color-animation.md) and [query lifecycle](animation-query-lifecycle.md) for existing model boundaries.

## What it must do

- [ ] Translation `SetOffset(x,y)` / `GetOffset()` preserve signed/fractional supplied values, exactly two returns, independent per animation.
- [ ] Scale/Rotation `SetOrigin(point,x,y)` / `GetOrigin()` preserve the three supplied values independently. The `Scale` setters do not change the scalar Frame scale.
- [ ] Rotation `SetDegrees/GetDegrees` and `SetRadians/GetRadians` address one angle: degree/radian conversion, without wrapping. This mutual conversion is a simulator policy, not inferred from Wowless's independent stored fields.
- [ ] Normal addon XML loading applies `offsetX/Y`, `scaleX/Y`, `fromScaleX/Y`, `toScaleX/Y`, `degrees` and `<Origin point x y>` through the same public state. No synthetic `fromScale`/`toScale` scalar XML aliases are introduced.
- [ ] VERIFIED (clean-room 132, 136, Retail 70688 and Mists 70631): `Translation` moves only what is drawn. `GetRect`, `GetLeft`, `GetCenter`, `IsMouseOver` and the mouse hit test use the layout, also during the animation. `dump-tree` and other tools that read layout rects show the layout.
- [ ] VERIFIED (clean-room 132, 136): positive `Translation` y moves up. The offsets use the effective scale of each region that is drawn, its own scale included. A frame passes the translation to its regions and child frames, wherever they are anchored. A region anchored to a translated region does not move with it.
- [ ] The offset is applied in one drawing step for every region type, its button highlight included. Masks move with their own frames.
- [ ] UNKNOWN: whether the clip rect of a translating frame with `SetClipsChildren` moves with it. Here it does.
- [ ] A region that no animation moves costs one emptiness check of the animation table per drawn region and per clipping ancestor.
- [ ] **Stage policy:** a positive-duration Translation draws the target moved by the interpolated displacement (UI units, y up). NONE is linear; OUT uses existing VertexColor quadratic easing. Owner/default and childKey targets work; child-target motion leaves owner and siblings unmoved. Pause freezes, Stop and natural finish draw the layout again; hiding the owner does not stop the group (VERIFIED, clean-room 258). `SetToFinalAlpha(true)` remains alpha-only; it does not retain offsets.
- [ ] VERIFIED (clean-room 132): in forward play, an animation of a later order applies nothing while an earlier order plays, and finished orders keep their final values. This applies to all animation types that the simulator renders.
- [ ] INFERRED: translation offsets of successive orders and of several groups add.
- [ ] VERIFIED (clean-room 136): fresh reverse play starts at the highest order with every stored progress 1. While an order plays back, the higher orders apply at progress 0 and the lower orders apply nothing, alpha included. VERIFIED (clean-room 157): this holds for `Alpha` of two orders on one target, and a reverse delay that keeps the current order from writing does not make a lower order apply. INFERRED: an `Alpha` writes nothing while reverse play is in its end delay; it does not wait for a longer animation of its order (VERIFIED, clean-room 265).
- [ ] VERIFIED (clean-room 136): each `REPEAT` cycle sets the order, timers, progress and status of all orders back, forward to the start and reverse to the end. The elapsed time that is left goes into the new cycle. No start values are written for orders not yet reached.
- [ ] Looping groups draw, `Line` animations included. INFERRED: the backward leg of `BOUNCE` applies orders as reverse play does. UNKNOWN: the frame shown at a cycle boundary.

`Scale` and `LineScale` factors (VERIFIED, clean-room 140, Retail 70688 and Mists 70631):

- [ ] A supplied factor is at least 0.001. Plain mode: `1 + (factor - 1) * p` per axis. Endpoint mode: `from + (to - from) * p`. The result has no minimum, and `p` is not clamped.
- [ ] One storage has a mode. `SetScale` selects plain mode, sets From to (1,1) and replaces To. `SetScaleFrom` and `SetScaleTo` select endpoint mode and replace only their pair. The getters return two numbers, zeros for the inactive mode:

| Calls on a new animation | `GetScale` | `GetScaleFrom` | `GetScaleTo` |
|---|---|---|---|
| none | (1,1) | (0,0) | (0,0) |
| `SetScale(S)` | S | (0,0) | (0,0) |
| `SetScaleFrom(A)` | (0,0) | A | (1,1) |
| `SetScaleTo(B)` | (0,0) | (1,1) | B |
| From, To | (0,0) | A | B |
| `SetScale(S)`, From | (0,0) | A | S |
| `SetScale(S)`, To | (0,0) | (1,1) | B |
| From, To, `SetScale(S)` | S | (0,0) | (0,0) |

- [ ] XML: `scaleX/Y` apply first, `fromScaleX/Y` second and `toScaleX/Y` third, in any attribute order. A missing axis of a supplied pair is 0 before the minimum, so `scaleX="2"` is (2, 0.001). A missing To axis takes the plain attribute if there is one. An absent From or To pair stays (1,1).
- [ ] VERIFIED: finished orders apply at progress 1 before the current order. INFERRED: so factors multiply, within an order and over successive orders: `SetScale(1.5)` then `SetScale(0.667)` is `1.5 * (1 + (0.667 - 1) * p)` during order 2.
- [ ] VERIFIED: a `FontString` takes its text size times the current X factor and does not multiply factors. The simulator draws this as the current X factor on both axes of the glyphs.
- [ ] UNKNOWN: the point a `FontString` grows from (here the origin point of its rect), and which factor wins when its own and an ancestor's `Scale` play (here the ancestor's).

Where a `Scale` draws:

- [ ] VERIFIED (clean-room 132, 136): `Scale` changes only what is drawn. A texture and a line scale around a point of their current quad, in screen x and y. A line's quad is its stroke, thickness included, not the upright rect around it.
- [ ] VERIFIED (clean-room 136): a frame passes the origin, the origin offsets and the factors to its regions and child frames. Each recipient takes the point from its own quad.
- [ ] INFERRED: `TOPLEFT` of a line is the corner at the start on the left of the direction from start to end.
- [ ] UNKNOWN: the order of several changes; the offsets apply first, then each change about the point of the quad as changed so far, the region's own before its ancestors'.
- [ ] A mask that a `Scale` or `Translation` changes cuts where it is drawn.
- [ ] VERIFIED (clean-room 136): the origin offsets of `Scale`, `LineScale` and `Rotation` are raw internal coordinates: one unit is 1280 unscaled UI units, without an effective scale, in the axes of the quad. VERIFIED for the vendor XML and Lua of the seven profiles: no animation sets a non-zero offset (the only non-zero XML values are inside a comment in `PVPHonorSystem.xml`).
- [ ] Simulator limit: the quad of a region is its rect; vertex offsets and `SetRotation` of a texture do not move the origin point.

`Rotation`:

- [ ] VERIFIED (clean-room 136, native transform; INFERRED visible result): a texture turns its current quad about the selected point, default `CENTER`; positive degrees are counter-clockwise on screen. The degree convention is INFERRED for Mists.
- [ ] VERIFIED (clean-room 136): a `FontString` turns its glyphs and ignores the origin and the offsets. A frame passes the rotation on; each recipient turns about its own point.
- [ ] UNKNOWN: the screen position of the text-local zero. The simulator uses the centre of the string's rect.
- [ ] A line turns its stroke quad. INFERRED from the texture rule.

## How it works

- [Layout system](../layout-system.md)
- [Animation Path contract](path-control-point.md)
- [VertexColor contract](vertex-color-animation.md)
- [Animation lifecycle](animation-query-lifecycle.md)

## Implementation inventory

Producer `269ed6f17` replaces the tests-stage neutral queries with per-animation supplied configuration and shared Translation motion application/restoration, without a second attachment/publication path. Historical passive zero offset/angles, identity scale pairs and CENTER/zero origin were scaffold policy, not native defaults:

| Path | Role |
|---|---|
| `crates/sim-base/src/lua_api/animation.rs` | Supplied transform fields. |
| `crates/sim-base/src/lua_api/frame/methods/button_anchor_hierarchy/animations/transforms.rs` | Type-local configuration/query methods. |
| `animations/{creation,path_runtime,play,runtime}.rs` and `animations.rs` | Attach endpoints before template application; write what each group draws differently. |
| `crates/sim-base/src/widget/registry/region_animation.rs` | Per target and group: what is drawn differently, and what each region takes from its ancestors. |
| `crates/sim-base/src/widget/affine.rs` | The affine maps of drawn geometry. |
| `crates/sim-gui/src/iced_app/quad_builders_animation.rs` | The drawing step. |
| `animations/vertex_color.rs` | Share the already-modeled progress/easing calculation without changing color output. |
| `src/xml/types_animation.rs`, `crates/sim-loading/src/loader/helpers_anim.rs` | Existing parsed attributes and setter emission, unchanged. |

## Tests asserting this spec

`crates/sim-gui/src/iced_app/animation_draw_tests.rs` asserts drawn vertices. `tests/animation_transforms.rs`, discovered into `--test integration`:

| Test | Observable assertions |
|---|---|
| `a1_translation_offset_round_trips` | Signed/fractional pairs, return arity, mutation, independent instance. |
| `a1_scale_pairs_and_origin_round_trip` | Distinct from/to/legacy pairs, mutation, independent origins, owner scale unchanged. |
| `a1_rotation_units_and_origin_round_trip` | Signed/unwrapped angle conversions, origin mutation, independent instance. |
| `a1_xml_transform_values_reach_queries` | Real addon TOC/XML loader, all listed attributes and explicit Scale/Rotation origins. |
| `a1_translation_ticks_restore_and_replay` | Child drawn offset at quarter/half/three-quarter time with unchanged layout, owner/sibling isolation, pause/resume, Stop/natural finish, replay, final-alpha independence. |
| `a1_translation_xml_out_moves_only_declared_child` | Literal CatalogShop Translation tag in reduced fixture, half-time OUT drawn offset, owner isolation and natural restoration. |
| `a1_translation_goes_on_when_the_owner_is_hidden` | Default owner target moves, also after Hide. |

All cases are shared-source and ungated. Retail first; other profiles require separate execution. Reduced public-tag fixture is not whole-vendor lifecycle proof.

## Bounded RED and post-GREEN receipts — 2026-10-16

Historical tests/passive scaffold: `680a35a1e`; producer: `269ed6f17`. The independent RED report authenticates production-input hashes despite the libraries' older recorded HEAD and documents the cfg-excluded Retail helper conversion difference; do not attribute producer behavior to the RED libraries.

- Retail RED component: `/home/osso/.local/state/wow-ui-sim/verification/green-batch/label-retail-red-20261016T194438112412Z`.
- Wrath RED component: `/home/osso/.local/state/wow-ui-sim/verification/green-batch/label-wrath-red-20261016T195708968486Z`.
- Independent RED acceptance: `/home/osso/.local/state/wow-ui-sim/verification/green-batch/label-red-report.md` (saved artifact/source reconciliation, not a fresh run).

**A1 observed RED:** Retail 7 FAIL / 0 PASS; Wrath 7 FAIL / 0 PASS. Four numeric/XML cases reach wrong neutral values; three motion cases reach computed-layout x mismatches. Methods and setup succeed. Later replay/restoration assertions are not established by RED; existing setter/Path controls are separate preservation evidence.

**Accepted bounded GREEN receipt:** Retail `/home/osso/.local/state/wow-ui-sim/handoff/label-producers-green-private/components/label-prod-retail-labels-20261016T210501464288Z`; Wrath `/home/osso/.local/state/wow-ui-sim/handoff/label-producers-green-private/components/label-prod-wrath-labels-20261016T211404318442Z`; independent reports `/home/osso/.local/state/wow-ui-sim/verification/label-producers-green/retail-report.md` and `/home/osso/.local/state/wow-ui-sim/verification/label-producers-green/wrath-report.md`. Those reports own executed identities/counts, assertion reachability, source/artifact identity and preservation scope. Retail cannot earn Wrath-only C11/legacy quest credit. Preservation: Retail 181 active passes; Wrath 173 active passes. Wrath executes zero Path cases: all eight declarations in `tests/path_control_point.rs` are excluded by the pre-existing line-3 `#![cfg(feature = "retail-12-0-0")]`, absent from the emitted `client-wrath` feature set. No Wrath Path behavioral pass is claimed. Other profiles, ordinary startup, format/check and native parity remain separate gates.

## Known gaps (current cycle)

- [x] Saved passive-scaffold value/layout RED accepted; exact reached boundaries are above. Existing setter-callability tests in `animation_anim.rs` earn no new A1 credit.
- [ ] Producer and preservation acceptance is bounded by the resolved receipts above; format/check/startup and other profiles remain separate.

## Out of scope

Native defaults/coercion/errors/security/aliasing, full supported-profile certification, native coordinate conversion, multi-animation/group composition, ordered translation accumulation, zero-duration behavior, callback ordering, SetTarget-family redesign, LineTranslation/LineScale (see [line geometry](line-geometry.md)), GPU/quads, and vendor changes. Neutral new field defaults (zero offset/angle, identity scale pairs, CENTER origin) are implementation initialization, not native-contract assertions. Existing Path behavior must remain unchanged; its tests are preservation controls, not new A1 credit.
