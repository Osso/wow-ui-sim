# Retail Who search

Retail `FriendListDocumentation.lua:320–330,400–408` declares `C_FriendList.SendWho` and `SortWho`. Original `Blizzard_FriendsFrame/Mainline/FriendsFrame.lua:1611–1614,2724–2728` submits the current search and sorts the results; `WHO_LIST_UPDATE` drives `WhoList_Update`.

## What it must do

- [x] INFERRED: The Social-origin search submits the entered filter, updates the local Who-list projection, dispatches `WHO_LIST_UPDATE`, and clears the original search box focus. Distinct names or zones produce distinct results.
- [x] INFERRED: `c-`, `r-`, and standalone numeric level ranges select the local class, race, and inclusive level fields. Retail global strings `WHO_TAG_CLASS` and `WHO_TAG_RACE` declare the first two tags (VERIFIED); the selected original `WhoFrameEditBox` submits them without conversion. The remote server grammar remains UNKNOWN.
- [x] INFERRED: Clicking a column header sorts the current results; consecutive clicks reverse the same key's ordering.

## How it works

- [Shared Who routing](forever-lfg-vanilla-style-inputs.md)

## Implementation inventory

- `src/c_api/who_routing.rs`: query routing, local roster matching, and sort state.
- `src/lua_api/globals/missing_surface/friend_list.rs`: Who row projection.

## Tests asserting this spec

- `tests/retail_visible_ui_13.rs`: original Refresh and column buttons.

## Known gaps (current cycle)

- VERIFIED (R88h160): both methods return no documented values, require a friend manager, and accept the optional documented parameters. `WHO_LIST_UPDATE` is synchronous when dispatched, not proof of arrival timing. INFERRED: a later local timer boundary refreshes the rows. Native throttling, matching grammar, restriction predicate, response counts and timing remain UNKNOWN.

## Out of scope

- Live service queries.
