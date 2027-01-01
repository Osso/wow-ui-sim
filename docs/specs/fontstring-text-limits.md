# Text limits of a FontString

Source: clean-room answer 341 (Mists 5.5.4, Retail 12.1.5, WoW Forever 1.60.1).

## What it must do

### XML `text`

- [ ] XML `text="KEY"` shows the Lua global `KEY` on all clients, then the client string of that name, then `KEY` itself. Stock `ActionButton.lua` sets `RANGE_INDICATOR`, which the bullets of the `BulletTextList` widget show; an addon can set its own strings the same way. INFERRED: the Lua value comes before the client string.

### `GetFieldSize()`

- [ ] It returns 8191 for each FontString. Text, `SetText`, `SetFormattedText`, a template and XML `bytes` do not change it. **VERIFIED** on Mists, Retail and WoW Forever. **INFERRED** on PTR, Era, Anniversary and Wrath; the stock guild event log of Era, Anniversary and Wrath calls it.
- [ ] Only a FontString has the method.
- [ ] The stock guild event log (`GuildEventLog_Update`; Mists, Era, Anniversary, Wrath) shows the newest events first and stops before 8191 bytes.

### `SetText` and `SetFormattedText`

These rules are **VERIFIED** on Mists, Retail and WoW Forever and **INFERRED** on PTR, Era and Anniversary. On Wrath they are **UNKNOWN**: the text is not cut there. No cut raises an error.

- [ ] `SetText` keeps a text of 30000 bytes or less. Of a longer text it keeps the first 29997 bytes.
- [ ] `SetFormattedText` keeps the first 4095 bytes of the formatted text.
- [ ] After these cuts the [plural words](plural-words.md) are chosen, and then the limit of XML `bytes` applies. The place of the choice is **INFERRED**.
- [ ] Known difference: the client counts bytes and can cut a character in two. The simulator stores UTF-8 text, so it drops that whole character.

### XML `bytes`

The same clients and proof levels as above, unless a rule names its own.

- [ ] `<FontString bytes="N">` keeps the first N - 1 bytes of each later text. `bytes="0"` is no limit.
- [ ] A FontString takes the limit of its virtual template, in XML and with `CreateFontString`. Its own `bytes` replaces it. **INFERRED**.
- [ ] The element sets `text` first and `bytes` after it. A new limit that is not 0 and is not the present one empties the text; with the same N in the template the text stays, cut to N - 1 bytes. **INFERRED**. No stock file has both attributes on one FontString.
- [ ] `bytes` of an EditBox is another limit: see `docs/specs/editbox-text-position-selection.md`.

## How it works

- `crates/sim-base/src/widget/text_limits.rs` — the limits and the cut.
- `src/lua_api/frame/methods/text_attribute_event/text.rs` — `get_field_size`, `set_text_byte_limit`.
- `src/loader/xml_fontstring.rs`, `src/lua_api/frame/methods/button_anchor_hierarchy/font_strings.rs` — XML `bytes` of the element and of its template.

## Tests asserting this spec

- `tests/fontstring_text_limits.rs`
- `src/loader/tests/xml_font_string_bytes.rs`
- `tests/classic_guild_event_log.rs` (Mists, Era, Anniversary, Wrath)

## Out of scope

- A limit of the renderer for very long text: **UNKNOWN**.
