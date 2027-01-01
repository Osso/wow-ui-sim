# Start-up without patches of the stock UI

The start sends the events of the client. The stock UI makes its own frames from them.

## What it must do

- [x] No start-up step calls a stock function again or changes the fields of a stock frame: unit frames, party member frames, buff durations, alerts, cast bar and chat windows get their state from events alone.
- [x] A party member shows each aura once. (A second `Setup` of a member frame made a second button pool on Mists, Era and Anniversary.)
- [x] The fake chat of the simulator starts once, at the first world entry. It does not run on the login and character screens.

## Implementation inventory

- `src/startup.rs` — events and update ticks of the start.
- `src/lua_api/chat_init.rs` — fake chat messages.

## Tests asserting this spec

- `tests/uiparent_onupdate_worklists.rs` — `a_party_member_shows_each_aura_once`.
- `tests/chat_init.rs` — fake chat.

## Known gaps

- Headless runs close the photosensitivity warning of the glue screens for the user. This stands for his click.
