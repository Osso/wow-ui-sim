# Key binding bodies of the client binding file

A key runs the body that the client's own binding file declares for its action.

## What it must do

- [ ] Each client loads its file of `Blizzard_FrameXML`: Retail and PTR `Bindings_Standard.xml`, Forever `Bindings_Camelot.xml`, Mists `Bindings_Mists.xml`, Era and Anniversary `Bindings_Vanilla.xml`. Wrath loads `FrameXML/Bindings.xml`. INFERRED: the file is chosen by the client or expansion name; no TOC lists it. The Anniversary profile is 1.15.9 (interface 11509, game type `vanilla`), so it selects `Blizzard_FrameXML_Vanilla.toc`; `Blizzard_FrameXML_TBC.toc` allows only `tbc`.
- [ ] PTR runs its own bodies where they differ from Retail: TOGGLEGROUPFINDER and TOGGLEDUNGEONSANDRAIDS call `ToggleGroupFinderFrame`.
- [ ] On Mists, Era and Anniversary, S, N and O open and close `SpellBookFrame`, `PlayerTalentFrame` and `FriendsFrame` through `ToggleSpellBook`, `ToggleTalentFrame` and `ToggleFriendsFrame`. These clients have no `PlayerSpellsUtil`.
- [ ] TARGETNEARESTENEMY starts the priority highlight on key-down and ends it on key-up. VERIFIED callers: the TARGETNEARESTENEMY body of the files; the functions are in each client's `TargetScriptDocumentation.lua`.
- [ ] The simulator has a body of its own only for an action that a client's file does not declare: TOGGLEACHIEVEMENT, TOGGLEGROUPFINDER, TOGGLECOLLECTIONS, TOGGLEENCOUNTERJOURNAL, and the simulator actions TOGGLESIMCOMMANDS and QUIT. A declared body runs instead of it. Before the Blizzard UI loads, no other action runs.

## Known gaps

- The simulator's default keys are one table for all clients. S opens the spellbook and A the achievements; no movement key is bound by default, so movement bodies run only for a key that the user binds.
- A on Forever, Era and Anniversary is bound to TOGGLEACHIEVEMENT, which their files do not declare.
- Other actions of these files that have no default key here still call functions that the simulator does not have on Mists, for example `ToggleSheath`, `ToggleAutoRun` and `NextView` (VERIFIED by probe on Mists).

## Tests

- `tests/ptr_world_bindings.rs`
- `tests/chat_enter_binding.rs`
- `tests/test_keybindings_spellbook_talents.rs::default_keys_run_the_bodies_of_the_classic_binding_file`
- `tests/test_keybindings_spellbook_talents.rs::honor_key_action_runs_the_vanilla_body`
