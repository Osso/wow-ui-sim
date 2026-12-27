# Event System & Script Dispatch

## Overview

The event system connects WoW-style game events (PLAYER_LOGIN, ADDON_LOADED, etc.) and UI interactions (mouse clicks, key presses, visibility changes) to Lua script handlers running inside addon code. Events flow from Rust to Lua through two mechanisms:

1. **Game events** -- Named string events (e.g., "PLAYER_LOGIN") dispatched to all frames that called `RegisterEvent()`. Routed through the frame's `OnEvent` handler.
2. **Script handlers** -- Direct per-frame callbacks (OnClick, OnShow, OnUpdate, etc.) fired by specific Rust-side triggers like mouse input or visibility changes.

Script handlers are stored by binding in the Lua registry: `__scripts_pre`, `__scripts`, and `__scripts_post`. Named-event frame delivery runs precall, normal, then postcall bindings through a shared unit-filtered dispatcher. Synchronous `FireEvent` and `A_Admin.FireEvent` preserve global callbacks first, then each frame's independently filtered callbacks, then that frame's script bindings. `A_Admin.AddBuff`/`RemoveBuff` use the named-event dispatcher directly. A frame-script unit mismatch must not suppress its separately registered callback. See the [synchronous dispatch contract](specs/synchronous-event-dispatch.md).

The simulator drains pending EditBox text notifications at visible host boundaries without requiring a render tick. R88h233 verifies only the native scheduled route and leaves the other routes UNKNOWN. This text-only host-boundary drain does not force layout. Wrath host-event dispatch separately flushes deferred EditBox presentation after each completed frame listener, after releasing the Lua borrow and before the next listener; this delivers cursor geometry for changed hidden DebugTools text before a later listener's error reporter synchronously scrolls the selected message. Regression: `tests/wrath_event_cursor_flush.rs` loads the original DebugTools consumer with two deliberate listener errors and no update tick.

Frame callback budget-error metadata and its proof boundary are documented in the [owner-budget SSOT](wiki/investigations/integrated-source-and-factory-proof-2026-10-09.md#owner-budget-error-metadata--source-audit-only-goal-open). Top-level Lua file errors are a separate [loader diagnostic path](addon-loading-pipeline.md#top-level-file-error-diagnostics), not event-dispatch evidence.

## Event Types and the Event Queue

**File:** `src/event/mod.rs:1-71`

### Event Struct

```rust
pub struct Event {
    pub name: String,           // e.g., "PLAYER_LOGIN"
    pub args: Vec<EventArg>,    // Optional payload
}

pub enum EventArg {
    String(String),
    Number(f64),
    Boolean(bool),
    Nil,
}
```

### EventQueue

A `Vec<Event>` in `SimState::events` for events that a listener must not receive during the call that caused them.

```rust
pub struct EventQueue {
    pending: Vec<Event>,
}
```

Methods: `push()`, `push_simple()`, `push_unique()` (no second copy of a waiting argument-less event), `drain()`, `pending()`, `is_empty()`.

### Sending an event

**File:** `src/lua_api/client_events.rs`

A producer has two choices. It never uses both for one event.

| Case | Producer | Delivery |
|------|----------|----------|
| Local change that the client reports during the call (close a window, start movement, change a setting) | `signal` / `signal_rooted` | Before the call returns |
| Stands for a later server reply, or the producer holds only `SimState` | push into `SimState::events` | `deliver_queued`, at the start of the next timer pass, oldest first |

- A timer pass is `process_timers`, and `A_Admin.AdvanceTime` with a manual clock. Queued events arrive before the due timers of that pass.
- Delivery takes the events that were queued before it began. An event that a listener queues waits for the next pass, so one pass always ends.
- A client receives only events that it knows: unknown names are dropped, and `MAINLINE_ONLY` names are not sent on Classic clients.
- On Wrath, `PARTY_MEMBERS_CHANGED` and `RAID_ROSTER_UPDATE` follow each `GROUP_ROSTER_UPDATE` (queued or direct, `wrath_globals/roster_events.rs`). Wrath gets `INSPECT_TALENT_READY` for `INSPECT_READY`, without payload.
- A UI reload empties the queue.
- Replies with a modelled latency use `timer_layout::defer_rust_event` instead.

A listener that requests the same reply again from its own handler gets one event per pass without end. Payloads that tell the listener not to do so (`GUILD_ROSTER_UPDATE` `canRequestRosterUpdate=false`) prevent this; `tests/event_delivery.rs` checks that Retail startup reaches an empty queue.

Tests observe delivery with a real listener (`tests/common/event_log.rs`). `pending()` proves only that a producer queued an event.

### Predefined Event Constants

**File:** `src/event/mod.rs:6-24`

The `events` module defines constants for common WoW events:

| Constant | Event Name |
|----------|------------|
| `PLAYER_LOGIN` | Player login complete |
| `PLAYER_LOGOUT` | Player logging out |
| `PLAYER_ENTERING_WORLD` | Zone transition or login |
| `ADDON_LOADED` | An addon finished loading (arg: addon name) |
| `VARIABLES_LOADED` | SavedVariables loaded |
| `UPDATE_BINDINGS` | Key bindings changed |
| `CVAR_UPDATE` | A CVar was successfully stored (args: CVar name, value) |
| `DISPLAY_SIZE_CHANGED` | Display/UI dimensions changed |
| `UI_SCALE_CHANGED` | Effective UI scale changed |
| `PLAYER_TARGET_CHANGED` | Target changed |
| `UNIT_HEALTH` | Unit health updated |
| `UNIT_POWER_UPDATE` | Unit power (mana/energy) updated |
| `COMBAT_LOG_EVENT` | Combat log entry |
| `CHAT_MSG_CHANNEL` | Channel chat message |
| `CHAT_MSG_SAY` | Say chat message |
| `CHAT_MSG_WHISPER` | Whisper message |
| `BAG_UPDATE` | Inventory changed |
| `UPDATE_MOUSEOVER_UNIT` | Mouseover target changed |

These are string constants only, not the registration catalog. Registration policy is profile-specific; see [event registration](#event-registration-on-frames).

## Script Handler Types

**File:** `src/event/mod.rs:73-198`

The `ScriptHandler` enum defines all recognized handler types. Each frame can have at most one active handler per type (set via `SetScript`).

### Full List

| Handler | Trigger | Arguments (after self) |
|---------|---------|----------------------|
| `OnEvent` | Game event fires for a registered event | `event, ...args` |
| `OnUpdate` | Every render tick (visible frames only) | `elapsed` (seconds) |
| `OnPostUpdate` | After all OnUpdate handlers fire | `elapsed` (seconds) |
| `OnShow` | Frame becomes visible (Show() or creation) | none |
| `OnHide` | Frame becomes hidden (Hide()) | none |
| `OnPostShow` | After OnShow completes | none |
| `OnPostHide` | After OnHide completes | none |
| `OnClick` | Mouse down + up on same frame | `button, down` |
| `OnPostClick` | After OnClick completes | none |
| `OnEnter` | Mouse cursor enters frame bounds | none |
| `OnLeave` | Mouse cursor leaves frame bounds | none |
| `OnMouseDown` | Mouse button pressed on frame | `button` |
| `OnMouseUp` | Mouse button released on frame | `button` |
| `OnMouseWheel` | Scroll wheel on frame (propagates up) | `delta` |
| `OnDragStart` | Drag begins | none |
| `OnDragStop` | Drag ends | none |
| `OnReceiveDrag` | Frame receives a dragged item | none |
| `OnSizeChanged` | Frame dimensions change | none |
| `OnLoad` | Frame creation from XML completes | none |
| `OnAttributeChanged` | SetAttribute() called | `name, value` |
| `OnKeyDown` | Key pressed (propagates via keyboard input) | `key` |
| `OnKeyUp` | Key released | `key` |
| `OnChar` | Character input | `char` |
| `OnEnterPressed` | Enter key in EditBox | none |
| `OnEscapePressed` | Escape key in EditBox | none |
| `OnTabPressed` | Tab key in EditBox | none |
| `OnSpacePressed` | Space key in EditBox | none |
| `OnEditFocusGained` | EditBox gains focus | none |
| `OnEditFocusLost` | EditBox loses focus | none |
| `OnTextChanged` | Changed EditBox text delivered after the outermost Lua call returns to host; on Wrath, in the update or key flush after `OnCursorChanged` | `userInput` |
| `OnValueChanged` | Slider value changes | `value` |
| `OnMinMaxChanged` | Slider min/max changes | `min`, `max` |
| `OnTooltipCleared` | Tooltip content cleared | none |
| `OnTooltipSetItem` | Tooltip set to item | none |
| `OnTooltipSetUnit` | Tooltip set to unit | none |
| `OnTooltipSetSpell` | Tooltip set to spell | none |

Parsing from string is done via `ScriptHandler::from_str()` (line 116-156), which returns `None` for unrecognized handler names. This is a custom implementation, not the `FromStr` trait.

## Script Handler Registration and Storage

### The `__scripts` Global Table

**File:** `src/lua_api/frame/methods/methods_script.rs:16-22`

All script handler functions are stored in a single Lua global table named `__scripts`. The table is lazily created on first use:

```rust
fn get_or_create_scripts_table(lua: &mlua::Lua) -> mlua::Table {
    lua.globals().get("__scripts").unwrap_or_else(|_| {
        let t = lua.create_table().unwrap();
        lua.globals().set("__scripts", t.clone()).unwrap();
        t
    })
}
```

Keys are formatted as `"{widget_id}_{handler_name}"` -- for example, a frame with ID 42 and an OnClick handler is stored at key `"42_OnClick"`. Values are Lua function references.

### The `__frame_{id}` References

**File:** `src/lua_api/globals/create_frame.rs:159-179`

When a frame is created (via `CreateFrame` or XML loading), a global reference `__frame_{id}` is set pointing to the `FrameHandle` userdata:

```rust
let frame_key = format!("__frame_{}", frame_id);
lua.globals().set(frame_key.as_str(), ud.clone())?;
```

This reference is used by the event dispatch code to pass `self` as the first argument to handlers. Named frames are also set as globals under their name (e.g., `lua.globals().set("UIParent", ud)`).

### SetScript

**File:** `src/lua_api/frame/methods/methods_script.rs:25-58`

`frame:SetScript("OnClick", function)` does three things:

1. Stores the function in `__scripts["{id}_OnClick"]`
2. Records the handler in the Rust-side `ScriptRegistry` (`state.scripts.set(id, handler, 1)`)
3. For OnUpdate/OnPostUpdate: adds the frame ID to `state.on_update_frames` (a `HashSet<u64>`)

Passing `nil` as the function removes the handler from both `__scripts` and `ScriptRegistry`, and removes the frame from `on_update_frames` if applicable.

### SetOnClickHandler

**File:** `src/lua_api/frame/methods/methods_script.rs:60-73`

WoW 10.0+ convenience method. Equivalent to `SetScript("OnClick", func)`.

### GetScript

**File:** `src/lua_api/frame/methods/methods_script.rs:77-89`

Returns the handler function from `__scripts["{id}_{handler}"]`, or `nil` if none is set.

### HasScript

**File:** `src/lua_api/frame/methods/methods_script.rs:182-230`

Returns `true` if the handler name is in a hardcoded list of common script types. This checks whether the frame *supports* the handler type, not whether one is currently set. The check is case-insensitive.

### HookScript

**File:** `src/lua_api/frame/methods/methods_script.rs:92-116`

`frame:HookScript("OnClick", func)` appends to a separate `__script_hooks` global table. Hooks are stored as arrays keyed by `"{id}_{handler}"`:

```
__script_hooks["42_OnClick"] = { func1, func2, ... }
```

Note: The current implementation stores hooks but does not automatically invoke them during dispatch -- hooks are appended to the table for addon compatibility, but the dispatch code only looks at `__scripts`.

### ClearScripts

**File:** `src/lua_api/frame/methods/methods_script.rs:131-179`

Removes all entries from both `__scripts` and `__script_hooks` that start with `"{id}_"`, clears the frame from `ScriptRegistry`, and removes it from `on_update_frames`.

### ScriptRegistry (Rust Side)

**File:** `src/event/mod.rs:200-235`

A parallel Rust-side registry tracking which widgets have which handlers. Structure: `HashMap<u64, HashMap<ScriptHandler, i32>>`. The `i32` value is always `1` (a placeholder -- the actual function is in the Lua `__scripts` table).

This exists so Rust code can check handler existence without touching Lua. Methods: `set()`, `get()`, `remove()`, `remove_all()`.

## Event Registration on Frames

**File:** `src/lua_api/frame/methods/methods_event.rs:1-66`

Frames must explicitly register for game events to receive them via OnEvent.

### RegisterEvent / UnregisterEvent

Registration adds registerable names; [state-based removal](specs/frame-event-removal.md#current-source-checkpoint--2026-10-13) removes existing membership without catalog validation (selected model policy; post-fix execution pending). Registration uses `frame.registered_events` (`HashSet<String>` on the Rust `Frame` struct, line 126 of `src/widget/frame.rs`). Retail/PTR validate names against generated and epoch-specific strict tables; `EXTERNAL_EVENT_LAUNCH_URL_FAILED` is registerable at retail 12.1 for current `Blizzard_GameMenu` loading. Classic profiles accept any non-empty name. Registration does not model an event producer, payload, or `C_ExternalEventURL` behavior.

### Forever finite startup additions — source checkpoint 2026-10-15

Commit `c2bf42c4f` adds exactly five names to `src/event/valid_events.rs`'s Forever-only finite catalog: `ALERT_AGE_VERIFICATION_RESTRICTED`, `GLOBAL_REGION_MOUSE_DOWN`, `PLAYER_PVP_FLAG_CHANGED`, `VOICE_CHAT_ACTIVE_VOICE_PROVIDER_CHANGED`, and `VOICE_CHAT_VOICE_PROVIDER_CHANGED`. It does not make Forever registration permissive or change other-profile policy. The [owning finite-event spec](specs/forever-finite-constants.md#70374-startup-event-catalog) records source declarations and remaining requirements.

The five authored `tests/startup_api_events.rs::forever_known_startup_*` cases (four enabled under Forever) cover registration/query/unregistration, injected region/button and active-provider payloads, other-profile policy, and strict unknown-name rejection. Saved bounded execution now covers current runtime-code `c2bf42c4f` at build source `57f8e0b10`; independent bounded reconciliation PASS. The [central receipt](baselines/README.md#current-importevents-execution--2026-10-15) owns actual counts, normal probe and failing startup. Injection is not a native event producer or native payload/parity proof.

Separate commit `012df1e45` registers Forever `import` through the existing completed-addon-module backend used by `require`, with authored loader and sandbox controls. Its current bounded compilation/execution is saved in the same central receipt and independently reconciled at bounded scope; it is not an event producer, new loader, or native import/require parity claim. The [module-import spec](specs/addon-module-imports.md) owns that contract.

### RegisterAllEvents

Sets `frame.register_all_events = true` (line 243 of `src/widget/frame.rs`), which causes `is_registered_for_event()` to return true for all event names.

### IsEventRegistered

Returns two values: registration status and the first registered unit (or nil). The optional second unit is not returned; this existing query behavior is unchanged by the unit2 repair. Native query parity remains unknown.

### UnregisterAllEvents

Clears `frame.registered_events` (does not reset `register_all_events`).

### RegisterUnitEvent

`Frame:RegisterUnitEvent(event, unit1[, unit2])` stores each filter in `Frame.registered_unit_events` as `(String, Option<String>)`: first string plus optional second string. `src/lua_api/frame/methods/text_attribute_event/events.rs` reads the second unit from registration stack slot 4. `src/lua_api/script_helpers/event_dispatch.rs` matches the first event payload against either stored literal token (OR), preserving the original payload. Single-unit replacement and unregister operations remove the former second-unit filter.

See the [frame unit-event filter contract](specs/frame-unit-event-filter.md) and [accepted bounded matrix](wiki/investigations/patch-5-0-4-api-audit.md#current-visibility-follow-up--partial-historical-artifact-proof): authentic RED 1 FAIL/1 PASS becomes independent GREEN 119/119 across seven profiles/49 commands. Both unit2 cases and direct boolean control pass in every profile; seven compile exits, fmt and default/PTR `check --tests` exit 0. Separate Retail CLI proof verifies exactly two query values across five current-model states. Artifact revisions differ only by docs; all 3846 proof-scope inputs match. Three distinct CASC-disabled stock CLI captures return `[]`, exit 0. Dependency/test-helper warnings and expected injected visibility errors remain; no warning-free or all-error-free claim. Native query parity, aliases, catalog identity, Mists startup and full handoff remain OPEN.

## Event Dispatch

### Finding Listeners

**File:** `src/widget/registry.rs:63-70`

When an event fires, listeners are found by scanning all widgets:

```rust
pub fn get_event_listeners(&self, event: &str) -> Vec<u64> {
    self.widgets
        .values()
        .filter(|w| w.is_registered_for_event(event))
        .map(|w| w.id)
        .collect()
}
```

This is a linear scan of all registered widgets. No index exists for event-to-frame mapping.

### fire_event / fire_event_with_args

**File:** `src/lua_api/env.rs:112-152`

The primary dispatch path from Rust to Lua:

1. Borrow `SimState`, call `get_event_listeners(event)` to get a `Vec<u64>` of widget IDs
2. Release the state borrow
3. For each widget ID:
   a. Look up `__scripts["{id}_OnEvent"]` in Lua globals
   b. Look up `__frame_{id}` to get the frame userdata
   c. Call the handler with arguments `(self, event_name, ...args)`
   d. On error: log to stderr with frame name and event name, continue to next frame

The call signature matches WoW's convention: `handler(self, event, arg1, arg2, ...)`.

### fire_event_collecting_errors

**File:** `src/lua_api/env.rs:155-192`

Same dispatch logic as `fire_event_with_args`, but collects error strings into a `Vec<String>` instead of printing to stderr. Used during startup to aggregate errors for test assertions.

### fire_script_handler

**File:** `src/lua_api/env.rs:197-223`

Fires a specific handler type (not OnEvent) on a specific widget:

1. Look up `__scripts["{id}_{handler_name}"]`
2. Look up `__frame_{id}`
3. Call with `(self, ...extra_args)`

Used for OnClick, OnEnter, OnLeave, OnMouseDown, OnMouseUp, OnMouseWheel, OnKeyDown, etc.

### A_Admin.FireEvent

**File:** `src/lua_api/globals/system_api.rs:156-195`

A simulator function exposed to Lua as `A_Admin.FireEvent(event, ...)`. Retail, PTR and Forever have no global `FireEvent`; Classic clients also keep that name. Performs the same dispatch as `fire_event_with_args` but from within Lua code. Useful for testing.

### has_script_handler

**File:** `src/lua_api/env.rs:226-237`

Checks if `__scripts["{id}_{handler_name}"]` contains a function. Used for OnMouseWheel propagation to determine whether to stop walking up the parent chain.

## Error Handling During Script Dispatch

### OnEvent Errors

Errors in OnEvent handlers are caught per-frame and logged. The frame name (or "(anonymous)") and event name are included in the error message. Dispatch continues to subsequent frames -- one frame's error does not prevent other frames from receiving the event.

### OnUpdate Error Suppression

**File:** `src/lua_api/env.rs:26-27, 533-551`

`WowLuaEnv` maintains an `on_update_errors: RefCell<HashSet<u64>>` set. When an OnUpdate handler errors, its frame ID is added to this set. On subsequent ticks, frames in this set are skipped entirely. This prevents a single broken OnUpdate handler from flooding stderr with repeated stack traces every frame.

OnPostUpdate handlers do NOT have this suppression -- they log errors but continue firing on subsequent ticks (line 557-579).

### Lifecycle Script Errors (OnLoad, OnShow)

**File:** `src/loader/xml_frame.rs:582-631`

OnLoad and OnShow handlers fired during XML frame creation are wrapped in `pcall()`. Errors are caught and printed via `print()` (which goes to `console_output`), matching WoW's C++ engine behavior where script errors during frame creation are displayed but not propagated.

### fire_handler_returns_truthy

**File:** `src/lua_api/key_dispatch.rs:104-118`

Used for EditBox special key handlers (OnEscapePressed, OnEnterPressed, etc.). Fires the handler and checks if the return value is truthy (not nil and not false). If truthy, the key event is consumed and not propagated further.

## Input Event Flow (Rust to Lua)

### Mouse Events

**File:** `src/iced_app/update.rs:55-158`

The iced app translates canvas messages into script handler calls:

**MouseMove** (line 65-87):
1. Hit-test to find the frame under the cursor
2. If hovered frame changed: fire `OnLeave` on old frame, `OnEnter` on new frame
3. Update `self.hovered_frame`

**MouseDown** (line 90-113):
1. Hit-test to find frame under cursor
2. Check if frame is enabled (via `__enabled` attribute)
3. Fire `OnMouseDown` with `"LeftButton"` argument
4. Record `mouse_down_frame` and `pressed_frame`

**MouseUp** (line 115-149):
1. Hit-test to find frame under cursor
2. If released on same frame as mouse-down:
   - Toggle CheckButton state if applicable
   - Fire `OnClick` with `("LeftButton", false)` arguments
3. Fire `OnMouseUp` with `"LeftButton"` argument
4. Clear `mouse_down_frame` and `pressed_frame`

**MouseWheel** (line 160-205):
1. Hit-test to find frame under cursor
2. Walk up the parent chain looking for a frame with an OnMouseWheel handler
3. Fire the handler on the first frame that has one (with delta value)
4. If no handler found, fall back to scroll offset adjustment

### Key Events

**File:** `src/lua_api/key_dispatch.rs:1-174`

Key dispatch follows WoW's priority chain:

**Escape** (line 24-34):
1. If an EditBox is focused and has OnEscapePressed that returns truthy: consumed
2. `CloseSpecialWindows()`: iterate `UISpecialFrames` table, hide visible ones
3. Toggle `GameMenuFrame` visibility (show fires `fire_on_show_recursive`)

**Other Keys** (line 37-52):
1. If an EditBox is focused: check for special key handlers (ENTER -> OnEnterPressed, TAB -> OnTabPressed, SPACE -> OnSpacePressed). If handler returns truthy: consumed
2. Fire `OnKeyDown` on focused or keyboard-enabled frame

**OnKeyDown Propagation** (line 55-101):
1. Find the starting frame: focused frame, or first frame with `keyboard_enabled && visible`
2. Fire OnKeyDown with the key name
3. If `frame.propagate_keyboard_input` is true, walk up to parent and repeat

## Lifecycle Script Dispatch

### OnLoad

**File:** `src/loader/xml_frame.rs:585-608` and `src/lua_api/globals/template/mod.rs:306-330`

Fired at the end of frame creation from XML or template application. The handler lookup checks two sources:

1. `frame:GetScript("OnLoad")` -- handler set via `SetScript` (from XML `<Scripts><OnLoad>`)
2. `frame.OnLoad` -- function property set by a Mixin (e.g., `ButtonStateBehaviorMixin.OnLoad`)

Both are wrapped in `pcall()` to match WoW behavior.

### OnShow / OnHide

**File:** `src/lua_api/frame/methods/core_state/visibility.rs`

Visibility dispatch is reentrant and child-first for currently visible children. `Show()` or `Hide()` changes the frame state immediately, so a handler observes its own mutation. A `Hide()` called from `OnShow` defers `OnHide` until `OnShow` returns, then dispatches `OnHide` and leaves the frame hidden; cleanup only resets dispatch-depth bookkeeping and does not restore the outer request.

Mutual `OnShow`/`OnHide` changes are drained iteratively for at most 12 handler invocations. Nested cross-frame dispatch is capped at depth 40. These limits prevent recursion overflow while preserving the final state selected by the handlers.

## EditBox dirty-flush boundary

Logical text edits remain immediate; changed `SetText`, `SetNumber`, and `SetFormattedText` run `OnTextSet` synchronously and queue at most one pending `OnTextChanged` per EditBox. The simulator can drain that notification after the outermost Lua call returns to the host; a reentrant handler can queue a later notification. R88h233 does not establish that native delivery boundary. Wrath skips this drain: build 12340 delivers the notification only in the dirty pass, after `OnCursorChanged`. This does not force layout or cursor presentation. The next update or key flush still refreshes caret geometry before `OnCursorChanged`; keyboard/nonempty Lua insertion still runs synchronous `OnChar`. The [owning contract](specs/editbox-text-position-selection.md#cursor-geometry-follow-up) defines origin semantics and retains historical RED/native limits. Changed presentation inputs emit cursor notification; idle inputs/ticks are suppressed. Geometry-tuple-only suppression was not an explicit user requirement, and no native callback-count policy is claimed. Saved `3a530` bounded runtime validation is independently COMPLETE; [saved EditBox receipt](specs/editbox-text-position-selection.md#saved-retail-execution--2026-10-15) owns counts, stderr caveats and historical compile/oracle failures. Genuine cached consumer acceptance remains open; Wrath guard intact. No GPU/native or clean-startup acceptance.

## OnUpdate Tick Mechanism

**File:** `src/lua_api/env.rs:517-585`

### Per-Frame OnUpdate

OnUpdate fires every render tick for frames that:
1. Have an OnUpdate or OnPostUpdate handler registered (tracked in `state.on_update_frames: HashSet<u64>`)
2. Are currently visible (`frame.visible == true`)

The tick sequence:

1. Collect frame IDs from `on_update_frames`, filtering to visible-only
2. For each frame, look up `__scripts["{id}_OnUpdate"]` and call with `(self, elapsed)`
3. After ALL OnUpdate handlers: fire OnPostUpdate handlers for the same frames
4. Tick animation groups via `tick_animation_groups()`

### Tick Timing

**File:** `src/iced_app/update.rs:297-311, 332-340`

The iced app drives the tick via `handle_process_timers()`:

1. Update FPS counter
2. Run any pending `--exec-lua` code
3. Clear the render dirty flag
4. Deliver queued events, then process C_Timer callbacks (`process_timers()`)
5. Fire OnUpdate with elapsed time since last tick
6. Check if widgets changed and invalidate the render cache

The elapsed time is computed from `Instant::now() - last_on_update_time` and passed as seconds (f64).

### on_update_frames Set

**File:** `src/lua_api/state.rs:74`

A `HashSet<u64>` in `SimState` tracking which frames have active OnUpdate/OnPostUpdate handlers. Modified by:

- `SetScript("OnUpdate", func)` -- inserts ID (line 39 of methods_script.rs)
- `SetScript("OnUpdate", nil)` -- removes ID (line 53 of methods_script.rs)
- `ClearScripts()` -- removes ID (line 175 of methods_script.rs)

This avoids scanning all widgets every tick to find OnUpdate handlers.

## Startup Event Sequence

GUI draw records the first real canvas bounds without executing startup or resize Lua.
`App::update` services queued IPC before a timer message advances startup. Each
startup turn processes at most one timer generation and one settling OnUpdate;
callback-created zero-delay timers wait for another turn. The existing initial
ten-pass timer budget and sixteen OnUpdates (each with up to ten timer passes)
are carried between turns, stopping each timer group on an empty pass. Startup
keeps a frame-rate tick subscription until complete, even when no timers remain.

Startup events still run once against the first canvas size. After settling,
window cleanup, hidden-frame policy, anchor/render initialization and initial
texture warmup finish before UI quads are drawn. Until then draw returns empty
batches. Subsequent resize events run on timer updates, not draw. Headless
settling and ordinary timer callback/identity semantics are unchanged. A single
synchronous Lua callback can still block its turn; this is not preemption.

**Contract:** [GUI startup yielding](specs/gui-startup-yield.md).

**Source:** `src/iced_app/app.rs` (`GuiStartupProgress`, `advance_gui_startup`), `src/iced_app/update_runtime.rs` (`handle_process_timers`) and `src/startup.rs` (shared event sequence and headless settling).

After all addons are loaded, non-Wrath game-screen startup currently uses this simulator-policy order (native Retail chronology remains UNKNOWN):

1. `ADDON_LOADED` with arg `"WoWUISim"` -- signals all addons are loaded
2. `VARIABLES_LOADED` -- SavedVariables are available
3. `DISPLAY_SIZE_CHANGED`, then `UI_SCALE_CHANGED` -- before login; GUI size-setting can emit an earlier pair
4. `PLAYER_LOGIN` -- player data available
5. `TIME_PLAYED_MSG` -- via `RequestTimePlayed()` global
6. `PLAYER_ENTERING_WORLD` with args `(true, false)` for initial login
7. `UPDATE_BINDINGS` -- key bindings ready

On Retail and Forever, `fire_login_sequence` publishes `EDIT_MODE_LAYOUTS_UPDATED(layoutInfo, reconcileLayouts)` between steps 3 and 4: `true` on the first load, `false` on a UI reload. VERIFIED (item 62): before `PLAYER_ENTERING_WORLD` on the first load, and before `PLAYER_LOGIN` on a reload. INFERRED: before `PLAYER_LOGIN` also on the first load, because Retail uses the same native code path for both. `in_world` (`IsPlayerInWorld`) becomes true just before this event (INFERRED). Other profiles skip it.

Glue screens use `src/startup.rs::fire_glue_startup_events`, not this game-login sequence.

Display/scale recalculation emits `DISPLAY_SIZE_CHANGED` then `UI_SCALE_CHANGED`; at those handlers, modeled `uiScale`/`useUiScale` changes expose the new effective scale while `GetCVar()` still returns the old value. The successful CVar write and `CVAR_UPDATE` follow afterward. Startup emits the display/scale pair before `PLAYER_LOGIN` as described in the scale-event investigation.

Wrath omits the synthetic WoWUISim notification. Its two account CVar chunks drive an inline VARIABLES_LOADED callback when ready, or defer it until completion, possibly after LOGIN and argless PEW. This explicit readiness seam does not implement account networking. See the [profile contract](specs/reload-ui.md#wrath-12340-requirements).

Individual addons receive per-addon `ADDON_LOADED` from `src/bin/wow_sim/addon_loading.rs` during startup and `src/c_api/c_addons_runtime.rs` for runtime loads. Wrath passes only the addon name; Retail additionally passes a binding-data-derived boolean whose value semantics remain INFERRED.

## XML Script Handler Setup

**File:** `src/loader/helpers.rs:384-451`

When XML frames define script handlers via `<Scripts>`, the loader generates Lua code that calls `SetScript()`:

```xml
<Scripts>
    <OnLoad method="OnLoad"/>
    <OnEvent function="MyAddon_OnEvent"/>
    <OnClick>self:DoSomething()</OnClick>
</Scripts>
```

Three forms are supported:

1. **`method="X"`** -- generates `function(self, ...) self:X(...) end`
2. **`function="X"`** -- uses `X` directly as the handler function reference
3. **Inline body** -- generates `function(self, ...) <body> end`

### Script Inheritance (prepend/append)

**File:** `src/loader/helpers.rs:393-437`

Templates can specify `inherit="prepend"` or `inherit="append"` on script handlers:

- **prepend**: New handler runs first, then existing handler
- **append**: Existing handler runs first, then new handler

Both are wrapped in `pcall()` so errors in one don't prevent the other from running. The chained handler replaces the old one via `SetScript()`.

## Architecture Diagram

```
                    ┌─────────────────┐
                    │  iced App       │
                    │  (update.rs)    │
                    └───────┬─────────┘
                            │ mouse/key events
                            ▼
                    ┌─────────────────┐
                    │  WowLuaEnv      │
                    │  (env.rs)       │
                    ├─────────────────┤
                    │ fire_event()    │──── game events ────┐
                    │ fire_script_    │                     │
                    │   handler()     │── direct handlers ──┤
                    │ fire_on_update()│── per-tick ─────────┤
                    └───────┬─────────┘                     │
                            │                               │
                    ┌───────▼─────────┐             ┌──────▼──────────┐
                    │ SimState        │             │ Lua globals     │
                    │ (state.rs)      │             │                 │
                    ├─────────────────┤             │ __scripts = {   │
                    │ widgets:        │             │   "42_OnEvent"  │
                    │   WidgetRegistry│             │     = function  │
                    │ on_update_frames│             │   "42_OnClick"  │
                    │   : HashSet<u64>│             │     = function  │
                    │ scripts:        │             │ }               │
                    │   ScriptRegistry│             │                 │
                    │ events:         │             │ __frame_42 =    │
                    │   EventQueue    │             │   FrameHandle   │
                    └─────────────────┘             └─────────────────┘
```

### Key Data Flow

1. **Event fires** (Rust side): `fire_event("PLAYER_LOGIN")`
2. **Find listeners**: `widgets.get_event_listeners("PLAYER_LOGIN")` scans all frames for matching `registered_events`
3. **Look up handler**: `__scripts["42_OnEvent"]` in Lua
4. **Look up frame**: `__frame_42` in Lua globals
5. **Call handler**: `handler(frame, "PLAYER_LOGIN", ...args)`
6. **Error handling**: catch error, log with frame name, continue to next listener
