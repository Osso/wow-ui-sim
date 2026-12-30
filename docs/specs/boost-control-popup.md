# Boost control popup

`C_CharacterServicesPublic.ShouldSeeControlPopup()` gives one boolean. VERIFIED on Mists, Retail and Forever (clean room answer 345, part 7a) unless a point says INFERRED. On Retail and Forever `BoostTutorial:Init()` (`Blizzard_BoostTutorial.lua:210–229`) shows the keyboard/mouse tutorial frame only when it is true.

## What it must do

- [ ] Mists: always false. INFERRED: the same on Era and Anniversary.
- [ ] Retail and Forever, and PTR (INFERRED): the character list of the account decides. A character above the limit gives false. Otherwise the result is true if fewer than two characters are exactly at the limit; an empty list gives true. The limit is 80 on Retail and PTR and 60 on Forever. INFERRED: the compared value is the character level.
- [ ] Before the first character list: false (INFERRED).

The client stores the result when a list arrives. The simulator calculates it at the call, because its list does not change without a new list.

## Implementation inventory

- `src/c_api/c_login/character_roster.rs`: `needs_control_popup`
- `src/c_api/c_character_services.rs`: the function and the limits

## Tests asserting this spec

- `tests/retail_namespace_consumers.rs`: `original_boost_tutorial_shows_its_popup_without_two_characters_at_the_limit`
- `tests/glue_login_classic_characters.rs`: `classic_clients_never_ask_for_the_boost_control_popup`
