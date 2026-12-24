# Key binding bodies of Mists, Era and Anniversary

A key runs the body that the client's own binding file in `Blizzard_FrameXML` declares for its action.

## What it must do

- [ ] Mists loads `Bindings_Mists.xml`; Era and Anniversary load `Bindings_Vanilla.xml`. INFERRED: the file is chosen by the expansion name; no TOC lists it. The Anniversary profile is 1.15.9 (interface 11509, game type `vanilla`), so it selects `Blizzard_FrameXML_Vanilla.toc`; `Blizzard_FrameXML_TBC.toc` allows only `tbc`.
- [ ] S, N and O open and close `SpellBookFrame`, `PlayerTalentFrame` and `FriendsFrame` through `ToggleSpellBook`, `ToggleTalentFrame` and `ToggleFriendsFrame`. These clients have no `PlayerSpellsUtil`.
- [ ] TARGETNEARESTENEMY starts the priority highlight on key-down and ends it on key-up. VERIFIED callers: the TARGETNEARESTENEMY body of the three files; the functions are in each client's `TargetScriptDocumentation.lua`.

## Known gaps

- Other actions of these files that have no default key here still call functions that the simulator does not have on Mists, for example `ToggleSheath`, `ToggleAutoRun` and `NextView` (VERIFIED by probe on Mists).

## Tests

- `tests/test_keybindings_spellbook_talents.rs::default_keys_run_the_bodies_of_the_classic_binding_file`
- `tests/test_keybindings_spellbook_talents.rs::honor_key_action_runs_the_vanilla_body`
