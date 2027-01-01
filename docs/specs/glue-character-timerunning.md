# Glue character timerunning membership

VERIFIED: Retail `Blizzard_GlueXML_Mainline.toc:32` includes `Mainline/CharacterSelect/CharacterSelectUI.xml:13`, with `CharacterSelectHeaderMixin.Initialize` at `CharacterSelectUI.lua:675–710`. The original header queries `IsCharacterTimerunning(guid)` for the icon. No declaration for this exact API was found in either pinned generated documentation directory.

INFERRED: The requested GUID resolves to the existing host roster record. A nonzero supplied season denotes timerunning membership. Missing, unresolved and zero season records are false. UNKNOWN: native argument validation, season conversion states, and screen-specific registration.

## What it must do

- [x] INFERRED: The header icon is shown only for a resolved character with a nonzero supplied season.

## Implementation inventory

- `crates/sim-social/src/lua_api/globals/real/glue_character_season.rs` — shared roster lookup.

## Tests asserting this spec

- tests/glue_character_select.rs — `original_character_header_shows_requested_timerunning_season`.

## Known gaps

- [ ] UNKNOWN: Native membership calculation and argument validation.
