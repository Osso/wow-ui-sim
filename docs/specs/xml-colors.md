# XML `<Color>` elements

A `<Color>` element gives a colour to a font, font string, texture, shadow, gradient, backdrop or colour animation. `<BarColor>` and `<HighlightColor>` are colour elements too, and use the same rules.

## Named colours (`color="NAME"`)

Clean-room answer 173. **VERIFIED** on Retail 12.1.5.70688 and Mists 5.5.4.70631; **INFERRED** on PTR, Forever, Era and Anniversary.

- [ ] The XML loader reads `NAME` from the client's GlobalColor rows while it loads the XML. It does not read the Lua environment, so `Color.lua` is not necessary and a changed Lua global has no effect.
- [ ] The channels are copied. A later change does not reach the font or region.
- [ ] A name without a row is opaque black (0, 0, 0, 1), without an error or warning.
- [ ] `a` replaces the alpha. **VERIFIED** for an unknown name; **INFERRED** for a known name.
- [ ] With `color`, the numeric `r`, `g` and `b` are ignored. Without `color`, the numeric channels apply.
- **INFERRED:** for a duplicate tag, the first row applies.
- [ ] On a `<BarTexture>` or `<ThumbTexture>` with a file or atlas, the colour is the vertex colour and the file or atlas stays. Without them, it is the solid colour. **INFERRED:** the same rule as `<Texture>`.

### Wrath 3.3.5a

Wrath has no GlobalColor table in our data. A name stays a Lua global, which text, shadow and texture colours read at load. No XML file of the Wrath UI cache uses the `color` attribute.

## Status bars, shadows, font families, edit boxes

**INFERRED:** the native loader applies each element as below. No clean-room answer covers these elements.

- [ ] `<BarColor>` of a StatusBar sets the status bar colour before OnLoad. The element of the frame wins over the template. A later `SetStatusBarColor` wins.
- [ ] `<Shadow>` of a FontString, a ButtonText or a FontString template sets the shadow colour and offset. They replace the shadow of the font object ([rules](#shadows)). An absent channel is 0; absent alpha is 1.
- [ ] `<Color>` of the roman member of a FontFamily is the text colour of the family. A font that inherits the family copies it.
- [ ] `<HighlightColor>` of an EditBox sets the value of `GetHighlightColor`.

### Shadows

Clean-room answer 290. **VERIFIED** on Retail 12.1.5.70688 and Mists 5.5.4.70631; **INFERRED** on the other clients. The Wrath UI cache has only the `<AbsDimension>` form. Fonts and font strings use the same rules.

| XML | Stored offset |
|---|---|
| `<Shadow x="1" y="-1">` | 1, -1 |
| `<Shadow><Offset><AbsDimension x="1" y="-1"/></Offset>`, also `<RelDimension>` | 1, -1 |
| `<Shadow><Offset x="1" y="-1"/>` | F, -F, with F = 0.00078125 |

- [ ] `<Offset>` wins over `x` and `y` of `<Shadow>`, also an empty one. The first dimension in `<Offset>` wins over its own `x` and `y`.
- [ ] A missing number is 0. No offset is (0, 0). No `<Color>` is opaque black. Each replaces the inherited value.
- [ ] `GetShadowOffset` returns the stored numbers. The shadow of the last form is thus drawn 0 pixels right and 1 down ([drawing](fontstring-smooth-scaling.md)).
- F is `1 / (768 * sqrt(1 + aspect^2))`. The simulator uses the start value of the client, for 4:3. **UNKNOWN:** whether the client uses the real screen before the stock fonts load. The drawn pixels are the same.
- **UNKNOWN (gap):** the visible result of an XML shadow at (0, 0). The XML leaves the native shadow on, but `SetShadowOffset(0, 0)` turns it off. The simulator draws none in both cases.

No file that a client loads uses `<NormalColor>` or `<DisabledColor>`, so the loader does not apply them. The check covers the TOC and `<Include>` closure of the seven Blizzard UI caches.

## Native colour globals

The simulator publishes no colour globals where the client has GlobalColor rows: `Color.lua` creates them ([contract](c-ui-color-get-colors.md)). XML and native text read the rows, so they do not need the globals.

**UNKNOWN:** whether the native client has a separate publisher that makes Lua colour globals before the first addon.

## Implementation

- `src/loader/xml_color.rs` — the one resolver.
- `src/c_api/c_ui_color.rs::native_color` — the rows.

## Tests

- `tests/xml_native_colors.rs`
- `tests/xml_color_elements.rs`
- `src/loader/tests/xml_shadow.rs`
- `tests/font_object_color.rs`

## Gaps

- Permanent: `<FogColor>` has no effect. It colours the fog of a 3D model, and the simulator does not render 3D models.
- [ ] The renderer does not draw the selection highlight of an EditBox.
