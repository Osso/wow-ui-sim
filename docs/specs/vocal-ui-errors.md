# Vocal UI errors

Retail's original `UIErrorsFrame` selects a vocal error or ordinary sound kit from the message metadata. The vocal request resolves against the published 70783 base catalog, not the index of the incoming game error.

## What it must do

- [ ] Publish `GetGameMessageInfo` on Mists, Era and Anniversary too (`Classic/UIErrorsFrame.lua:142`), without seeded rows.
- [ ] `A_Admin.SetGameMessageInfo(index, errorName[, soundKitID[, voiceID]])` supplies one row. Nil `errorName` removes it. `GetGameMessageInfo` returns three values for a supplied row or zero for a missing row. No native message-to-voice associations are assumed.
- [x] Resolve the vocal selector with player race and class. INFERRED ordering: exact class before the class-zero row; the first and second columns are used for male and female. Do not substitute another race or request kit zero.
- [x] When error speech is disabled, still display the original message without requesting a vocal kit.
- [ ] All-sound and dialog gates also disable vocal requests. These simulator gates are INFERRED from Retail's audio controls, not verified native gates.

## How it works

- [Original error event and evidence limits](../wiki/investigations/consumer-selection-and-red-proof.md#retail-visibility-color-and-error-audio)

## Implementation inventory

- `src/c_api/c_sound/vocal_errors.rs` resolves the vocal catalog and sends eligible requests through the existing sound-kit model.
- `src/lua_api/globals/real/game_message_info.rs` owns the host-supplied metadata query.
- `data/blizzard/db2/retail-12.1.5.70783/VocalUISounds.provenance.json` records the exact source and CSV digest.

## Tests asserting this spec

- `tests/blizzard_frame_xml_loads.rs`: an original `UI_ERROR_MESSAGE` for a supplied voice selector requests distinct catalog kits for Human and Dwarf, then for Night Elf Warrior and Demon Hunter. With error speech disabled, the original message still displays without a new request.

## Out of scope

Native message-to-vocal mapping, sound hotfixes, exact sound eligibility and mixer routing, and subtype handling beyond the existing playback sink are UNKNOWN. Selection and headless request observation are not proof of audible playback. Other profiles keep their previous behavior.

## Forever vocal error sounds

- [ ] **VERIFIED R88h221/R88h225 (Forever 70707):** The default message inputs are `3` (`ERR_INV_FULL`, vocal selector `0`), `178` (`ERR_LOOT_LOCKED`, selector `33`) and `213` (`ERR_MUST_EQUIP_ITEM`, selector `49`). The sound-kit field is absent on all three. Selector `0` is present; the native absence marker is `68`. These rows are metadata evidence, not native playback traces.

- **VERIFIED:** Forever `Blizzard_UIErrorsFrame/Blizzard_UIErrorsFrame.toc:2–5` selects `Mainline/UIErrorsFrame.lua:146–156`, which uses `GetGameMessageInfo` and `C_Sound.PlayVocalErrorSound`; declarations are `GameErrorDocumentation.lua:10` and `SoundDocumentation.lua:91`.
- **VERIFIED R88h221:** stock Lua gives a present voice ID precedence over a sound kit. The retained `VocalUISounds.tsv` contains 631 rows; all class IDs are zero. **INFERRED:** select by vocal enum, player race and sex column, without borrowing another race or submitting zero. Explicit host observations may override the catalog. The existing all-sound, dialogue and error-speech gates are INFERRED; native playback gates are UNKNOWN.
