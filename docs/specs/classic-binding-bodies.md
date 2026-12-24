# Key binding bodies of the client binding file

A key runs the body that the client's own binding file declares for its action.

## What it must do

- [ ] Each client loads its file of `Blizzard_FrameXML`: Retail and PTR `Bindings_Standard.xml`, Forever `Bindings_Camelot.xml`, Mists `Bindings_Mists.xml`, Era and Anniversary `Bindings_Vanilla.xml`. Wrath loads `FrameXML/Bindings.xml`. INFERRED: the file is chosen by the client or expansion name; no TOC lists it. The Anniversary profile is 1.15.9 (interface 11509, game type `vanilla`), so it selects `Blizzard_FrameXML_Vanilla.toc`; `Blizzard_FrameXML_TBC.toc` allows only `tbc`.
- [ ] PTR runs its own bodies where they differ from Retail: TOGGLEGROUPFINDER and TOGGLEDUNGEONSANDRAIDS call `ToggleGroupFinderFrame`.
- [ ] On Mists, Era and Anniversary, S, N and O open and close `SpellBookFrame`, `PlayerTalentFrame` and `FriendsFrame` through `ToggleSpellBook`, `ToggleTalentFrame` and `ToggleFriendsFrame`. These clients have no `PlayerSpellsUtil`.
- [ ] TARGETNEARESTENEMY starts the priority highlight on key-down and ends it on key-up. VERIFIED callers: the TARGETNEARESTENEMY body of the files; the functions are in each client's `TargetScriptDocumentation.lua`.
- [ ] The `Bindings.xml` in an addon directory loads with the addon, on every client and also for third-party addons. No TOC lists it and no flavor subfolder has a copy (VERIFIED in the client file manifests). A load-on-demand addon declares its actions when it loads. When two loaded files declare one action, the later body replaces the earlier one (INFERRED). `Keybindings.xml` of the Settings addons is not a binding file.
- [ ] An action exists only if a loaded binding file declares it, or it is one of the simulator actions TOGGLESIMCOMMANDS and QUIT. A default key whose action is not declared is not bound: it has no action, no row in the binding list and raises no error. A on Era and Anniversary does nothing. L does nothing on Wrath, and on Era and Anniversary until `Blizzard_GroupFinder_VanillaStyle` loads.
- [ ] L on Forever runs the body of `Blizzard_GroupFinder_VanillaStyle`, which loads at `PLAYER_ENTERING_WORLD`.
- [ ] Exception until the owner decides: Forever keeps a simulator body for TOGGLEACHIEVEMENT. Bindings_Camelot.xml does not declare it, but the client loads `Blizzard_AchievementUI`.
- [ ] The default keys, S and A among them, are defaults of the simulator, not of a client.

## Known gaps

- The simulator's default keys are one table for all clients. S opens the spellbook and A the achievements where the client declares these actions; no movement key is bound by default, so movement bodies run only for a key that the user binds.
- The binding list has rows only for the simulator's own action list (Wrath: for the rows of its file). A declared action outside this list, for example COMMENTATORRESET, gets a row only when a key is bound to it.
- The `default` attribute of a binding (`Blizzard_PTRFeedback`) is ignored.
- Other actions of these files that have no default key here still call functions that the simulator does not have on Mists, for example `ToggleSheath`, `ToggleAutoRun` and `NextView` (VERIFIED by probe on Mists).

## Tests

- `tests/addon_bindings.rs`
- `tests/ptr_world_bindings.rs`
- `tests/chat_enter_binding.rs`
- `tests/test_keybindings_spellbook_talents.rs::default_keys_run_the_bodies_of_the_classic_binding_file`
- `tests/test_keybindings_spellbook_talents.rs::honor_key_action_runs_the_vanilla_body`
