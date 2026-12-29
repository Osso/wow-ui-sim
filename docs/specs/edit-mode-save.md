# Edit Mode changes between sessions

The simulator keeps Edit Mode changes in its own files. The WTF directory stays a read-only import
source. User decision (2026-12-22): the simulator copy wins over the WTF files.

## What it must do

### Files

- [ ] `<storage>/EditMode/<profile>/<account>/account.json` holds the account layouts and the Edit
  Mode account settings.
- [ ] `<storage>/EditMode/<profile>/<account>/<realm>/<character>.json` holds the raw layout slots
  (`-1` is unset, on every client), the second slot bank for the gamepad interface, which PTR
  and Forever use, and the Character layouts.
- [ ] `<storage>` is the SavedVariables directory of the session: `<session path>/SavedVariables`,
  or `WOW_SIM_STORAGE_DIR`. The names are those of the selected WTF character; without WTF data they
  are `SimAccount`, `SimRealm` and `SimPlayer`.
- [ ] The format is JSON on every client. The WTF file formats differ per client and are not written.

### Load

- [ ] The WTF files or the defaults load first. Each existing copy then replaces its part. A setting
  that the account copy does not name keeps its imported value.
- [ ] An unreadable copy is reported and never overwritten. Its part starts from the import, and
  changes to it are not saved until the user moves or deletes the file. Each report of a part that
  is not saved for this reason names the unreadable file. An unreadable account copy
  also stops the save of the character part, because the layout slots are indexes into the account list.
- [ ] A WTF file that was skipped or read in part (read error, unsupported format version, missing or
  damaged values) gives one warning with the reason. Without a readable copy of that part, the
  session writes none: such a copy would hide the WTF data at every later start. A change to that part,
  also a changed setting, works in the session but is not saved. The warning says so, and each save
  point that has such a change says it again. A problem in the character file does not stop the save of
  the account part. A problem in the account file stops both: the layout slots are indexes into a list
  that is not complete.
- [ ] The log line for an imported WTF file is written only when each existing file was fully read.

### Save

- [ ] `C_EditMode.OnEditModeExit` and the session end save (VERIFIED native save points, items 56e
  and 65). A window close, Ctrl-Q and an in-game exit all end the session. `SetActiveLayout` does
  not save (VERIFIED item 65). INFERRED: `/reload` does not save; it keeps the state in memory.
- [ ] A session end after a failed `/reload`, or before the startup is complete, saves too, although
  the exit reports the failure.
- [ ] A new world entry in the same process saves before it loads again. A session that starts at
  character select saves like any other. Its files keep the name of the configured WTF character,
  also when the user enters with another one, as SavedVariables do.
- [ ] A part is written only when its value differs from the value after loading. A session without
  changes creates no file.
- [ ] Every client with Edit Mode takes that value again after the first `EDIT_MODE_LAYOUTS_UPDATED`, because
  Blizzard's reconcile step can save imported layouts there. This is a deliberate difference: the
  native client saves the reconciled layouts at logout.
- [ ] Character layouts and the slots that select them stay after a change of an account layout and after
  the reconcile step, because `GetLayouts` returns them and the manager sends them back.
- [ ] With game rule 14 (`CharacterlessLogin`) active no part is saved (VERIFIED item 70b).
- [ ] A write uses a temporary file and a rename. A part that cannot be saved is reported with its
  path at the save point, and the exit continues. When a changed account part cannot be saved, a
  changed character part is not saved either: its layout slots are indexes into the account list.

### Start

- [ ] The place and size of `ChatFrame1`, `MainActionBar` and `CompactPartyFrame` come from the saved
  layout and Blizzard's layout code. Startup code of the simulator writes neither after Edit Mode.
  Native (Retail, request 85): no client code that moves these frames after Edit Mode was found, but
  UNKNOWN whether vendor Lua is the only writer. On `/reload` a client callback for stored account data
  runs before the Edit Mode publish (VERIFIED); INFERRED that this data is `layout-local.txt`, and what
  the callback applies is UNKNOWN. 123 real `layout-local.txt` files have no record for these frames
  (VERIFIED).
- [ ] With a saved layout, a system in its default position keeps the place that Blizzard's
  `EditModeManagerFrame:GetDefaultAnchor` reads from the default preset of the client.

### Which sessions

- [ ] Only the GUI session (no subcommand) with SavedVariables enabled writes.
- [ ] Subcommands with SavedVariables enabled read the copies and write nothing.
- [ ] `--no-saved-vars` and `WOW_SIM_NO_SAVED_VARS=1` neither read nor write the copies; the WTF
  import works as before.
- [ ] Library callers are off unless they call `SavedVariablesManager::set_edit_mode_storage`.

### Reset

- [ ] Close the simulator and delete the two files, or the `EditMode` directory. The next start
  imports the WTF files again.

## Known limits

- An unreadable account copy, or an account file with a problem and without a readable copy, stops every
  Edit Mode save, also of a new selection, until the file is repaired or removed.
- INFERRED native limit too: deleting an account layout shifts the slots of the current character
  only. The file of another character can then select a different layout.
- Two GUI sessions with the same character do not see each other: the last save of a part replaces it.
- Changes after the last save point are lost when the process is killed.

## Implementation inventory

- `src/edit_mode_store.rs` — files, change detection and reports
- `crates/sim-edit-mode/src/state/copies.rs` — the two parts of the state
- `src/saved_variables.rs` — import, paths and storage mode

## Tests asserting this spec

- `tests/edit_mode_save.rs`
- `tests/edit_mode_restart.rs`
- `crates/sim-edit-mode/src/state/tests.rs` — `copies_*`, `an_account_copy_*`
- `crates/sim-gui/src/bin/wow_sim/startup_identity_tests.rs::character_select_button_reuses_production_game_bootstrap`
- `crates/sim-gui/src/iced_app/app_session_tests.rs::window_close_saves_edit_mode_changes`
- `crates/sim-gui/src/bin/wow_sim/main.rs::tests::only_the_gui_session_saves_edit_mode_changes`
