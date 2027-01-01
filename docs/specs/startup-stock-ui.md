# Start-up without patches of the stock UI

The start sends the events of the client. The stock UI makes its own frames from them.

## What it must do

- [x] No start-up step calls a stock function again or changes the fields of a stock frame: unit frames, party member frames, buff durations, alerts, cast bar and chat windows get their state from events alone.
- [x] A direct start at the character selection gets its list from the retrieval events of the client. No step calls a function or sets a global of the stock character screens. `CHARACTER_LIST_UPDATE` carries the number of characters that `GetNumCharacters` gives.
- [x] A party member shows each aura once. (A second `Setup` of a member frame made a second button pool on Mists, Era and Anniversary.)
- [x] A stock frame without an anchor (`QuestInfoRequiredMoneyFrame`) keeps its shown state and is not drawn, because it has no valid rect. No step hides it.
- [x] An addon that replaces `seterrorhandler` keeps its function after the load.
- [x] The start closes no window. A window that an addon opens at login stays open, as in the client; a first-run window stays closed when the saved variables hold its choice.
- [x] Saved variables from a real WTF folder are used as they are. No step changes the window width of Details.
- [x] Before the stock files load, no function or table of the stock UI exists for fading frames, cooldown frames, callback containers, `UI_LOCALE`, `setprinthandler`, `AUTOCOMPLETE_LIST` or `PVEFrame_ToggleFrame`. Era, Anniversary and Forever have no `PVEFrame_ToggleFrame`: their Group Finder files do not define it.
- [x] The fake chat of the simulator starts once, at the first world entry. It does not run on the login and character screens.

## Implementation inventory

- `src/startup.rs` — events and update ticks of the start.
- `src/lua_api/chat_init.rs` — fake chat messages.
- `src/lua_api/workarounds/temporary/glue_chat_edit_box.rs` — the hidden chat edit box of the glue screens (see Known gaps).

## Tests asserting this spec

- `tests/uiparent_onupdate_worklists.rs` — `a_party_member_shows_each_aura_once`.
- `tests/glue_character_select.rs` — `mainline_direct_start_retrieves_the_character_list` (also: no chat edit box).
- `crates/sim-gui/src/iced_app/strata_emit.rs` — `render_list_skips_unanchored_child_frames`.
- `src/lua_api/env_lifecycle_tests.rs` — `the_end_of_the_load_keeps_a_replaced_seterrorhandler`.
- `tests/startup_special_frames.rs` — `a_welcome_window_opens_until_its_saved_choice_exists`.
- `tests/chat_init.rs` — fake chat.
- `tests/editmode_glue_owners.rs` — owners of the Group Finder toggle and of the print handler.

## Known gaps

- Headless runs close the photosensitivity warning of the glue screens for the user. This stands for his click.
- Mists: the micro button of the guild has no picture. The stock file builds six texture names `UI-MicroButton-GuildCommunities…`; none is in the root catalog of build 5.5.4.71089 or in a listfile (answer 665 b).
- Retail, PTR, Forever: the stock chat files show `ChatFrame1EditBox` on the login and character screens, because `chatStyle` is `im`, and no stock file hides it. INFERRED: the client shows no chat bar there; the cause is UNKNOWN (answer 669). The temporary workaround `glue_chat_edit_box.rs` hides only this box.
