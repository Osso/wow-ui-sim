# Interactive session finalization

`WowLuaEnv::finalize_session` finishes Lua shutdown callbacks and saves registered
SavedVariables through the existing persistence manager and serializer. The
result of a completed session is retained. An attempt that did not complete can be
retried while the current environment remains usable.

## Completion boundary

Title-bar close, Ctrl-Q and Lua `Quit`/`QuitGame`/`ForceQuit` enter one GUI finish
path after the active Lua call returns. They run applicable synchronous shutdown
callbacks, then save by the [save rule](#save-rule). Disabled persistence stays
disabled. A completed finalization runs once; later requests return the same
outcome without rerunning callbacks or saving again.

## Save rule

Quit, logout and ReloadUI use one rule (simulator policy):

- Each healthy owner and each readable scope is saved.
- An owner whose initialization or shutdown callback failed is not saved.
- A declared scope whose file could not be read is not written. The other scope of
  that addon is saved. The file stays as it is, also when the user repaired it in the
  meantime. The closing environment does not read it again; the next start or the
  environment after ReloadUI reads it from its recorded source.
- An unowned failure, or a close before essential startup, skips all addon writes.
- A failed write does not stop the other files and addons. The error names each addon
  with a failed write.

The log names the saved addons, and the unsaved addons and files with the reason.
When an enabled registered owner or its declared scope was not saved, a completed
finalization returns an error that names it, and the process exits with a nonzero
status. ReloadUI continues with the new environment.

Historical diagnostics do not permanently invalidate the process. Optional
EditMode/ServerSnapshot imports, undeclared input scopes, nil probes and missing
API observations exclude no addon.

Essential startup callback completion is tracked separately from GUI timer and
OnUpdate settling. Quit from PLAYER_LOGIN or an initial timer can finalize
without waiting for that settling budget. Closing before essential initialization
skips registered output and reports an initialization error; a process with no
registered output can close normally. Actual unowned/shared initialization
failures still protect the incomplete environment.

`WOW_SIM_SAVE_FAILED_ADDONS=1` opts out of owner protection for client parity: the
client saves an addon whose files raised Lua errors or were missing from its folder.
Owner failures then stay diagnostics, and finalization and reload save those owners.
It never permits a write to a failed declared input. Shutdown-callback owner
exclusions and unowned failures are unchanged.

Startup event callback errors retain the frame owner's addon attribution, including
when another addon is loading. Delivery restores the preceding executing owner
after each callback. These failures remain diagnostic without persistence and
count once per affected addon in the load summary.

Ordinary event delivery finishes other listeners after a callback error. An unowned
callback failure, a serialization error or an output write error returns an error
before completion and leaves an intact environment retryable after repair.

The GUI records `[wow-sim] Session finalization succeeded` or
`[wow-sim] Session finalization failed: ...` and returns its result through
`run_iced_ui`. The executable returns a nonzero status on failure. An unexpected
runtime exit without finalization also returns an error. No destructor writes or
retries persistence. The existing Lua IPC can request `Quit()`; its command reply
acknowledges execution, while final completion is established by the process result.
Both IPC queues stop when Quit is requested, including between inspector and Lua
commands. The active Lua call finishes; later independent update stages do not
run. Composite mouse clicks skip remaining stages after an exit request and
still return their command response. App update guards and the runner share
one completion result.

## Profile events and reload

All clients except Wrath send argless `PLAYER_LEAVING_WORLD` when the player is in
the world, `ADDONS_UNLOADING(closingClient)`, then argless `PLAYER_LOGOUT`. The
boolean is true for finalization and false for ReloadUI and logout. The save comes after them,
so an addon can remove its default values at `PLAYER_LOGOUT`. The order is VERIFIED
for ReloadUI and for logout to character selection on Retail, Mists and Forever, and
INFERRED on PTR, Era and Anniversary. Finalization uses the logout order, INFERRED: the
order at process exit is UNKNOWN. Its true argument is INFERRED from the name
`closingClient`; a logout to character selection sends false. Wrath retains its existing authenticated shutdown sequence and
protected-action window. See
[native evidence](saved-variables-native-evidence.md). ReloadUI in the world first
sends `LOADING_SCREEN_ENABLED` ([loading screen events](loading-screen-events.md)).

ReloadUI still saves before retiring the VM, reconstructs through the original
launch loader and reads simulator-owned saves instead of stale imported WTF.
Player name and class use the existing preservation and startup paths. Reload
is not session completion. Each explicit request is consumed
once, so a failed attempt does not retry on every GUI tick.

ReloadUI applies the [save rule](#save-rule), then the new VM loads through the
existing startup path. A failed declared input is read there from its recorded
source with the existing size and source rules. When it is still damaged or absent,
that scope stays failed; no stale fallback is loaded. Lua and finalized
runtime-loader diagnostic collections survive reconstruction; host errors are
returned to callers and kept in the GUI log. Current owner failures clear only on
successful initialization or replacement of the environment.

A structural rebuild failure leaves an incomplete VM that cannot save or run
ordinary GUI callbacks. Another explicit ReloadUI discards that VM without saving
it and reconstructs from valid inputs and prior storage. Exact failed-input source
information survives this recovery. The GUI keeps recovery controls available
and reports the failure in its log rather than closing automatically. These
recovery safeguards are simulator policy; native shutdown event order is unchanged.

Wrath recovery restores a previous placed-frame layout when one exists. If that
recovery skipped geometry saving and no prior layout exists, restoration is a
no-op. Normal reload still requires the layout it just wrote, and existing invalid
or unreadable layout files retain their errors.

## Storage and process results

Saving uses the existing `save_all`/`save_addon` operations and the `SavedVariables`
directory beneath an explicit writable `--session-wtf-path DIR` root.
Without that option, a non-empty `WOW_SIM_STORAGE_DIR` selects the SavedVariables
directory directly; otherwise it is `SavedVariables` beneath the platform
local-data directory's `wow-sim` root. Other stores continue to use the session
root. See [persistence destinations](../runtime-inputs.md#persistence-destinations).
ReloadUI saves to and reloads from the same storage. Real WoW WTF imports remain
read-only, and disabled SavedVariables persistence produces no addon saves.
Ordinary launches load configured WTF imports before simulator storage. An
explicit `--session-wtf-path` restores saved session scopes first and imports
only missing scopes; invalid selected input remains an error.

A normal interactive exit with status 0 follows successful finalization. A
finalization error returns a nonzero status. Abrupt termination does not establish
a completed save. Diagnostic command exit statuses describe those commands and
do not establish interactive finalization.

Writes are per file rather than atomic across all addons. A failed save may leave
partial files or files written by an earlier reload; finalization does not roll
back storage. Temporary world-departure/protected-action state is restored when
an attempt fails before reconstruction, without undoing addon callback mutations.
Regression fixtures cover serializer byte preservation and fresh-VM read-back.

## Sources

- [Lifecycle](../../src/lua_api/env_lifecycle.rs) — callback/save boundary and retained outcome.
- [GUI owner](../../src/iced_app/app.rs) — shared completion result.
- [GUI runner](../../src/iced_app/mod.rs) — result propagation to the executable.
- [Persistence](saved-variables.md) and [ReloadUI](reload-ui.md) — reused storage and reconstruction.
