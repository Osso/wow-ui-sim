# GetWebTicket

Status: implemented simulator model over supplied ticket-request state.
Authority: secure-publication CSV (`_G.GetWebTicket`, Game context,
VERIFIED registration, Retail 12.1.5.70688) plus the runtime-selected
`Blizzard_HelpFrame` poll consumer. No pinned generated declaration and
no decomp answer covers return values.

## What it must do

- [x] `GetWebTicket()` publishes exactly one nil when no ticket is
      supplied (base contract:
      `tests/admin_pvp_guild_api.rs::test_get_web_ticket_returns_nil`).
- [x] `A_Admin.SetWebTicketState(hasTicket, numTickets, ticketStatus,
      caseIndex, waitTime, waitMsg, title, description)` supplies the
      ticket; the getter then publishes those eight values in that
      order and nothing else. `hasTicket=false` restores the nil publish.
- [x] Publication is every profile: the Rust getter registers from
      `src/lua_api/globals/real/web_ticket.rs` in
      `register_runtime_game_services`. It replaces the temporary Lua
      default in `client_info_defaults.rs`, which is deleted.

## Consumer evidence

- VERIFIED (runtime-selected, Retail+Forever): `Blizzard_HelpFrame.toc`
  `## AllowLoad: Game` selects `HelpFrame.lua`; its
  `HelpOpenWebTicketButton_OnUpdate` (HelpFrame.lua:177-186) polls
  `GetWebTicket()` and discards every return value;
  `HelpOpenWebTicketButton_OnEvent` consumes the `UPDATE_WEB_TICKET`
  payload `(hasTicket, numTickets, ticketStatus, caseIndex, waitTime,
  waitMsg, title, description)`. The supplied fields mirror those names
  INFERRED source identity.

## Evidence labels

- Retail registration: VERIFIED (secure-publication CSV).
- Forever registration: INFERRED (same HelpFrame consumer selected;
  secure-publication CSV is Retail-only).
- Return shape with a ticket: UNKNOWN natively (consumer discards);
  the eight-field publish is the INFERRED model above.
- Server-query side effect: UNKNOWN; the model performs no query.

## Implementation inventory

- `src/lua_api/globals/real/web_ticket.rs` — `WebTicketState`,
  `get_web_ticket`, `set_web_ticket_state`.
- `src/lua_api/state/sim_state.rs` — `web_ticket` field.
- `src/lua_api/workarounds/temporary/client_info_defaults.rs` — Lua
  default deleted.

## Tests asserting this spec

`tests/keep_models_87.rs`: `get_web_ticket_defaults_to_single_nil`,
`get_web_ticket_publishes_supplied_ticket_fields`.
