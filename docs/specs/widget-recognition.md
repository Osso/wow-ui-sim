# Widget recognition

## Scope

On all clients but Wrath, `C_Widget.IsWidget(value)` returns one boolean. The shared
recognizer reads the slot-zero identity of Region-backed frames, textures and
font strings. Primitives, unrelated tables, font objects, animation groups,
animations, control points and `ModelScene` actors return false. A plain table with
a copied slot-zero handle has the class of the copied object. Shown state, size,
alpha, parent and content do not matter, and no argument gives an error. Extra
arguments do not affect the result.

`C_Widget.IsRenderableWidget(value)` has the same rules but is true only for the
drawn regions: textures, mask textures, lines and font strings.

Retail 70688 evidence distinguishes Regions from animations. Forever's
70532 capture establishes the input and return shape, and the 70707 table
inspector uses the query on arbitrary keys and values. Forever's class
recognition follows the Retail implementation as an inferred policy.

Mists, Era and Anniversary have the same signature (wowless `wow_classic`,
`wow_classic_era`, `wow_anniversary`) and the same stock table inspector
(`Blizzard_TableInspectorAttributeDataProvider.lua:47`).
The query was absent there and `/tinspect` failed.

Clean-room answer 345 part 2: the class table is VERIFIED on Mists 5.5.4.70631,
Forever 1.60.1.70707 and Retail 12.1.5.70688, INFERRED on PTR, Era and Anniversary.
Retail and Forever give false to tainted code for a table that does not permit
tainted access; the simulator does not model this.

## Known gaps

Tainted-table access and secret-value behavior are not modeled.

## Verification

The focused regressions distinguish Regions from lookalikes and check slot-zero
identity and cleanup. Set `MOVEANY_UI_PATH` to the installed MoveAny addon
directory to exercise the selected consumer.
[Forever cases](../../tests/forever_widget_recognition.rs),
[Retail case](../../tests/patch_7_3_0_cached_behavior.rs),
[class table on all clients](../../tests/widget_class_queries.rs),
[Mists, Era and Anniversary cases](../../tests/classic_widget_recognition.rs)

## Sources

- [Shared recognizer](../../crates/sim-system/src/c_api/c_widget.rs) — profile publication and slot-zero Region classification.
- [Captured Forever API surface](https://github.com/wowless/wowless/blob/69a3654e08305de6fd5ce3533faf7e5597135109/data/products/wow_classic_beta/apis.yaml#L34382-L34388) and [snapshot build](https://github.com/wowless/wowless/blob/69a3654e08305de6fd5ce3533faf7e5597135109/data/products/wow_classic_beta/build.yaml) — input/output shape and older Forever build identity.
- [Pinned Forever table inspector](https://github.com/Gethe/wow-ui-source/blob/aff0d8cd53bf4d9ef1c1dd2786b94461a276fb16/Interface/AddOns/Blizzard_DebugTools/Blizzard_TableInspectorAttributeDataProvider.lua#L46-L57) — broad-value use of the native query on UI build 70707.
