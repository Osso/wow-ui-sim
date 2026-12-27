# Text limits of a FontString

Source: clean-room answer 341 (Mists 5.5.4, Retail 12.1.5, WoW Forever 1.60.1).

## What it must do

### `GetFieldSize()`

- [ ] It returns 8191 for each FontString. Text, `SetText`, `SetFormattedText`, a template and XML `bytes` do not change it. **VERIFIED** on Mists, Retail and WoW Forever. **INFERRED** on PTR, Era, Anniversary and Wrath; the stock guild event log of Era, Anniversary and Wrath calls it.
- [ ] Only a FontString has the method.
- [ ] The stock guild event log (`GuildEventLog_Update`; Mists, Era, Anniversary, Wrath) shows the newest events first and stops before 8191 bytes.

## How it works

- `src/lua_api/frame/methods/text_attribute_event/text.rs` — `get_field_size`.

## Tests asserting this spec

- `tests/fontstring_text_limits.rs`
- `tests/classic_guild_event_log.rs` (Mists, Era, Anniversary, Wrath)

## Out of scope

- A limit of the renderer for very long text: **UNKNOWN**.
