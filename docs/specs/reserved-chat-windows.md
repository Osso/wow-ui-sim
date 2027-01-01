# Reserved chat windows

VERIFIED declaration: `C_ChatInfo.GetNumReservedChatWindows` in `ChatInfoDocumentation.lua` (Mists, Era and Anniversary 175; Retail 224; Forever 275). Wrath has no declaration.

## What it must do

- [x] INFERRED: the count reserves the first windows, from index 1. `FCF_IsChatWindowIndexReserved` and `FCF_GetNextOpenChatWindowIndex` read it.
- [x] The default is 0: a player without reserved windows can open a new window from the tab menu of the default chat window.
- [x] When no window is free, the New Window row is disabled.

## Implementation inventory

- `crates/sim-social/src/c_api/reserved_chat_windows.rs`: the query. State: `SimState::chat_reserved_windows`.

## Tests asserting this spec

- `tests/classic_chat_mail_pvp.rs`: the two tab menu tests (Mists, Era, Anniversary).
- `tests/chat_frame.rs`: `original_chat_consumer_reads_reservation_count_and_colors` (Retail, Forever).

## Out of scope

- UNKNOWN: which conditions make the client reserve windows.
