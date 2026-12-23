# Chat windows

`A_Admin.SetChatWindowState(index, name, shown, dockIndex)` supplies one chat-window record for Retail and WoW Forever. Use `nil` for an undocked window; the dock index is a number. It writes simulator state; it does not emulate account SavedVariables.

The default record has no name. Windows 1 (General) and 2 (Combat Log) start shown and docked at indices 1 and 2; later windows start hidden and undocked. This default is **INFERRED R88g4 (native evidence pending)** from `FCF_ResetChatWindows`, which resets ChatFrame1 and ChatFrame2 and docks both frames.

`GetChatWindowInfo` returns the numeric dock index. This is **INFERRED R88g4 (native evidence pending)** from `FloatingChatFrame_Update`, which passes that result to `FCF_DockFrame` as its index argument.

The chat-window APIs store names, visibility, docking, and saved dimensions and position in the same Rust state used by the other `SetChatWindow*` verbs. The simulator does not import a chat-cache SavedVariables record.

**INFERRED (native evidence pending):** `C_ChatInfo.GetNumReservedChatWindows()` reads a supplied count of consecutive reserved window indices, initially zero (preserving the prior simulator default). `C_ChatInfo.GetColorForChatType(name)` returns the `ChangeChatColor` value, else the [client color](../specs/chat-type-colors.md), as a `ColorMixin`; nil for an unknown type. The original `Blizzard_ChatFrameBase/Shared/FloatingChatFrame.lua:1-3` and `Shared/ChatFrameUtil.lua:1117-1124` consume these values in both Forever and Retail. Their generated `ChatInfoDocumentation.lua:224-236,275-281` declares the respective return shapes.

```lua
A_Admin.SetChatWindowState(1, "General", true, 1)
A_Admin.SetChatWindowState(2, "Combat Log", true, 2)
```

## Display-channel observations (Retail and Forever)

The header inputs describe the separate display-index projection; they do not join channels. R88h137 §3 verifies the distinction and the local push contracts. Native population and final arity remain UNKNOWN.

- `A_Admin.SetChatChannelGroup(name, kind)` sets the joined channel's group section (nil clears it), not its slash-channel index.
- `A_Admin.SetChatDisplayHeaders(json)` replaces the supplied header array. Each row has `name`, `category` (original key), `group`, `collapsed`, optional `count`, `active`, and `channelType`.
- `A_Admin.SetChatChannelDisplayState(name, state, count)` supplies the joined state (1 disables the flat triple) and display count (nil or numeric zero are distinct).
- `A_Admin.SetChatChannelRosterCount(name, decimalString)` supplies an exact unsigned full-width count; nil restores the membership-derived count.
- `A_Admin.SetChatChannelAliases(name, json)` supplies a JSON array of name aliases for lookup; results still publish the channel's displayed name.
