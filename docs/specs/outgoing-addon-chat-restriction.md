# Outgoing addon-chat restriction

Retail and Forever expose the realm's outgoing addon-chat restriction to the original startup handler. `Blizzard_APIDocumentationGenerated/ChatInfoDocumentation.lua:11–18` declares one non-nil Boolean. VERIFIED (R88h199): the query and `InChatMessagingLockdown` read separate native state.

## What it must do

- [x] Read `SimState.outgoing_addon_chat_restricted` and return one Boolean. The simulator's unsupplied default is false, not an assertion about the native default on any realm.
- [x] On Retail and Forever, load only the broadcaster's bootstrap before `VARIABLES_LOADED`. The `Blizzard_Game` handler must load the relay body for the unrestricted input and leave it unloaded for the restricted input.
- [ ] The source and refresh policy of the realm setting are UNKNOWN.

## How it works

- [Selected Blizzard startup handler](../wiki/investigations/consumer-selection-and-red-proof.md#broadcaster-world-map-emote-and-character-name-feedback)
- [Addon loading pipeline](../addon-loading-pipeline.md)

## Implementation inventory

- `src/c_api/c_chat_info.rs` publishes the query; `crates/sim-base/src/lua_api/state/sim_state.rs` contains the host input.
- `src/loader/startup_addons.rs` keeps the broadcaster's bootstrap prior to the selected startup handler without making its body eager.

## Tests asserting this spec

- `tests/player_requests.rs`: `original_variables_loaded_gates_the_cooldown_broadcaster`.

## Known gaps (current cycle)

- UNKNOWN: How the realm policy is acquired, rechecked, or changed in a running session.

## Out of scope

- Incoming addon comms, normal chat lockdown, changes to `SendAddonMessage`, and non-Retail/Forever behavior.
