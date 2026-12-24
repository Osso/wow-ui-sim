# XML `<Color>` elements

A `<Color>` element gives a colour to a font, font string, texture, shadow, gradient, backdrop or colour animation.

## Named colours (`color="NAME"`)

Clean-room answer 173. **VERIFIED** on Retail 12.1.5.70688 and Mists 5.5.4.70631; **INFERRED** on PTR, Forever, Era and Anniversary.

- [ ] The XML loader reads `NAME` from the client's GlobalColor rows while it loads the XML. It does not read the Lua environment, so `Color.lua` is not necessary and a changed Lua global has no effect.
- [ ] The channels are copied. A later change does not reach the font or region.
- [ ] A name without a row is opaque black (0, 0, 0, 1), without an error or warning.
- [ ] `a` replaces the alpha. **VERIFIED** for an unknown name; **INFERRED** for a known name.
- [ ] With `color`, the numeric `r`, `g` and `b` are ignored. Without `color`, the numeric channels apply.
- **INFERRED:** for a duplicate tag, the first row applies. On Forever the duplicate winner is **UNKNOWN**.
- [ ] On a `<BarTexture>` or `<ThumbTexture>` with a file or atlas, the colour is the vertex colour and the file or atlas stays. Without them, it is the solid colour. **INFERRED:** the same rule as `<Texture>`.

### Wrath 3.3.5a

Wrath has no GlobalColor table in our data. A name stays a Lua global, which text, shadow and texture colours read at load. No XML file of the Wrath UI cache uses the `color` attribute.

## Native colour globals

**UNKNOWN:** whether the native client has a separate publisher that makes Lua colour globals before the first addon.

## Implementation

- `src/loader/xml_color.rs` — the one resolver.
- `src/c_api/c_ui_color.rs::native_color` — the rows.

## Tests

- `tests/xml_native_colors.rs`
- `tests/font_object_color.rs`

## Gaps

- [ ] The loader does not apply the `<Shadow>` element of a `<FontString>`, or the `<Color>` element of a font family member.
