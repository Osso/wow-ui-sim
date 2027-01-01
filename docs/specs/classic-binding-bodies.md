# Key binding bodies of the client binding file

A key runs the body that the client's own binding file declares for its action.

## What it must do

- [ ] Each client loads its file of `Blizzard_FrameXML`: Retail and PTR `Bindings_Standard.xml`, Forever `Bindings_Camelot.xml`, Mists `Bindings_Mists.xml`, Era and Anniversary `Bindings_Vanilla.xml`. Wrath loads `FrameXML/Bindings.xml`. INFERRED: the file is chosen by the client or expansion name; no TOC lists it. The Anniversary profile is 1.15.9 (interface 11509, game type `vanilla`), so it selects `Blizzard_FrameXML_Vanilla.toc`; `Blizzard_FrameXML_TBC.toc` allows only `tbc`.
- [ ] PTR runs its own bodies where they differ from Retail: TOGGLEGROUPFINDER and TOGGLEDUNGEONSANDRAIDS call `ToggleGroupFinderFrame`.
- [ ] On Mists, Era and Anniversary, S, N and O open and close `SpellBookFrame`, `PlayerTalentFrame` and `FriendsFrame` through `ToggleSpellBook`, `ToggleTalentFrame` and `ToggleFriendsFrame`. These clients have no `PlayerSpellsUtil`.
- [ ] TARGETNEARESTENEMY starts the priority highlight on key-down and ends it on key-up. VERIFIED callers: the TARGETNEARESTENEMY body of the files; the functions are in each client's `TargetScriptDocumentation.lua`.
- [ ] The `Bindings.xml` in an addon directory loads with the addon, on every client and also for third-party addons. No TOC lists it and no flavor subfolder has a copy (VERIFIED in the client file manifests). A load-on-demand addon declares its actions when it loads. It loads after the files of the TOC and before `ADDON_LOADED`. `Keybindings.xml` of the Settings addons is not a binding file.
- [ ] When two loaded files declare one action, the first declaration wins: the later body is not compiled and one `LUA_WARNING` with one string, `Binding %s was attempted to be loaded more than once. Source: %s`, is queued. It is not delivered at the check. The client can put a location before the text; the sim does not. ReloadUI and world entry discard all declarations.
- [ ] `GetNumBindings`, `GetBinding` and `C_KeyBindings.GetBindingIndex` list the visible declared entries in XML order, with their `category`, then the simulator actions TOGGLESIMCOMMANDS and QUIT. An addon that is not loaded and a key of an undeclared action add no row.
- [ ] `bindingContext`, `searchTags` and `customBindingID` of a `<Binding>` supply `C_KeyBindings.GetBindingContextForAction(action)` (0 without a known context), `GetSearchTagsForAction(action)` (a table of strings, or nil without tags) and `GetCustomBindingType(bindingIndex)` (0 for `VoicePushToTalk`, else nil). Clean room answer 656, Q5. INFERRED: a tag that names a global string gives its text. Tests: `tests/keybindings.rs`.
- [ ] For a default key of an undeclared action, `GetBindingKey(action)` returns the key and `GetBindingAction(key)` returns `""`. The key runs nothing and raises no error. SPELL, ITEM, MACRO and CLICK commands need no declaration.
- [ ] `SetBinding(key, command)` with another undeclared command returns `true` and stores it on a key without a record, on a key that has that command, and on a key whose default flag is set. On another key it returns `false` and changes nothing (answers 182 and 185). After a stored one, `GetBindingAction(key)` and `(key, true)` return `""` and `GetBindingKey(command)` includes the key.
- [ ] A binding mode 1 to 9 with an undeclared command returns `false` (answer 182).
- [ ] Each key has one default flag (VERIFIED, answer 185). The default table and `LoadBindings(0)` set it. A write through the one setter sets it if the new value is the default command of the key, and else clears it, also for `NONE` and for a key without a default. A `SetBinding` of the command that the key has clears it. Saved sets keep it. A refused mode 1 to 9 call does not change it, and a key that loses its command to the two-key limit has no record (both INFERRED).
- [ ] An unbound key holds `NONE`, so it takes no undeclared command until `LoadBindings(0)` (answer 185).
- [ ] `UPDATE_BINDINGS` follows each `true` result, also when the key had the command, and no `false` result (answer 182).
- [ ] `SetBinding(key)`, `SetBinding(key, "")` and `SetBinding(key, "NONE")` (any case) unbind each key: they remove the normal command, store `NONE` as the value of the key, return `true` and fire `UPDATE_BINDINGS`. `GetBindingKey("NONE")` gives nothing and `GetBindingAction(key)` gives `""`. Overrides stay (VERIFIED on Retail and Mists, answer 185; INFERRED on PTR, Forever, Era and Anniversary; Wrath is UNKNOWN and follows the same rule by choice).
- [ ] `<Binding default="KEY">` puts the key in the default table only if the table does not have it. Then, only if the action has no active key, the normal setter assigns the key, which can replace a customized binding; the saved record of that key is applied after that (answer 185). Loading a binding file fires no `UPDATE_BINDINGS` (INFERRED).
- [ ] The saved binding sets load after the UI files: the GUI takes the lines of `bindings-cache.wtf` after the startup addons, and world entry and `ReloadUI()` load the sets again after the loader. Until then the tables hold no saved set.
- [ ] Each saved set is a copy of the default table with its lines applied. The current set is then copied into the active table, without a second copy of the default table; a set without lines is not copied. A key that the set omits keeps its default, so a saved second key keeps the default key of the action; `bind KEY NONE` unbinds it.
- [ ] `GetBindingKey` follows the record order of a copied set: the default keys in their order, then the other keys in line order.
- [ ] L on Forever runs the body of `Blizzard_GroupFinder_VanillaStyle`, which loads at `PLAYER_ENTERING_WORLD`.
- [ ] Exception until the owner decides: Forever keeps a simulator body for TOGGLEACHIEVEMENT. Bindings_Camelot.xml does not declare it, but the client loads `Blizzard_AchievementUI`.
- [ ] L opens the group finder. On Wrath its action is TOGGLELFGPARENT, which opens `LFDParentFrame`.
- [ ] The default keys, S and A among them, are defaults of the simulator, not of a client.

## Evidence

The first-declaration, row, default-key and `default` rules and the `SetBinding` rules of answer 182 have evidence for Retail and Mists. They are INFERRED for PTR, Forever, Era and Anniversary. Wrath 3.3.5a is UNKNOWN: it keeps the later body without a warning, binds a default key only for a declared action, reports each bound command, refuses no command and ignores `default`.

The load order of the saved sets (default table, each nonempty set as a copy of it, then the current set, at world entry and after `ReloadUI()`) is VERIFIED for Retail and Mists (answer 189). The keys that result, `ALT-F9` then `F10` for a set with `F10` only, are INFERRED. All of it is INFERRED for the other clients. The time of the load relative to the world entry events is UNKNOWN; the simulator loads right after the loader.

## Known gaps

- The simulator's default keys are one table for all clients. S opens the spellbook and A the achievements where the client declares these actions; no movement key is bound by default, so movement bodies run only for a key that the user binds.
- The binding list has no `PREFACE_` row for the `preface` attribute.
- An addon directory loads `Bindings.xml` only, not a variant `Bindings_<name>.xml`. No supported client or known addon has one outside `Blizzard_FrameXML`.
- The client also applies `WTF\DefaultBindings.wtf` to the default table, after the XML declarations. The simulator does not read it and has none of its keys; their content is UNKNOWN.
- `SaveBindings` keeps the set in memory. The simulator writes no `bindings-cache.wtf`, and a later start reads the file again.
- Other actions of these files that have no default key here still call functions that the simulator does not have on Mists, for example `ToggleSheath`, `ToggleAutoRun` and `NextView` (VERIFIED by probe on Mists).

## Tests

- `tests/addon_bindings.rs`
- `tests/keybindings.rs`
- `src/lua_api/env_world_entry_tests.rs`
- `tests/ptr_world_bindings.rs`
- `tests/chat_enter_binding.rs`
- `tests/test_keybindings_spellbook_talents.rs::default_keys_run_the_bodies_of_the_classic_binding_file`
- `tests/test_keybindings_spellbook_talents.rs::honor_key_action_runs_the_vanilla_body`
