# Classic docked chat windows

## What it must do

- [ ] `GetChatWindowInfo` returns the dock position as its ninth value: 1 for General, 2 for Combat Log, else false. VERIFIED consumer: `FloatingChatFrame_Update` passes it to `FCF_DockFrame`.
- [ ] `SetChatWindowDocked(id, position)` stores the position; `nil` undocks.
- [ ] The Combat Log tab shows the combat log window, and the General tab returns.

## Implementation inventory

- `src/lua_api/workarounds/temporary/chat_window_defaults.rs`

## Tests asserting this spec

- `tests/classic_chat_dock.rs`
