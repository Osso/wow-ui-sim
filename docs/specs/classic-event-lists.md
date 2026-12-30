# Event lists of Mists, Era and Anniversary

The event names that these three clients know. Wrath has no list: no capture of the 3.3.5a client exists, so it accepts every name.

Data: the wowless captures `wow_classic` (build 71317) and `wow_classic_era` (1.15.9, build 71313), plus `STOCK_REGISTRATIONS` in `tools/gen_event_profiles.py`. Lookup: `src/event/valid_events.rs`. Anniversary reads the Era list, because its profile is the 1.15.9 client; the capture `wow_anniversary` is version 2.5.6.

## What it must do

- [ ] `RegisterEvent` and `RegisterUnitEvent` with a name outside the list raise `Attempt to register unknown event`. VERIFIED on Mists (clean-room 406); INFERRED on Era and Anniversary.
- [ ] Names that only the callback functions know (`MINIMAP_PING`, `COMBAT_LOG_APPLY_FILTER_SETTINGS`, `COMBAT_LOG_REFILTER_ENTRIES`, `TOOLTIP_SHOW_ITEM_COMPARISON`) raise the same error. Same labels.
- [ ] No event is restricted: `RegisterEvent("COMBAT_LOG_EVENT")` returns true for a new listener. The captures mark no event as restricted.
- [ ] The simulator does not send a queued event that the client does not know.
- [ ] Names that the stock UI registers without a guard and that no capture tests are in the list: 42 of the login and character screens (43 on Era and Anniversary, with `QUEUE_IS_FULL`) and four of the kiosk add-on. INFERRED: the captures were made in the world, and the stock code fails if the client refuses such a name.

## Stock names that stay outside the list

| Name | Why |
| --- | --- |
| `REVEAL_CAPTURE_TOGGLED` | Registered only after `C_EventUtils.IsEventValid` |
| `DEBUG_MAP_OBJECTS_UPDATED`, `DEBUG_PORT_LOCS_UPDATED` | The file returns at once when `IsGMClient()` is false |
| `QUESTLINE_UPDATE`, `VIGNETTES_UPDATED` | The world map has the two data providers in a comment |
| `SUPER_TRACKING_CHANGED` | The registration is in a comment |
| `ACCOUNT_MONEY` | Money type `ACCOUNT` has no user in the stock files of these clients |
| `WORLD_LOOT_OBJECT_INFO_UPDATED`, `PLAYER_EQUIPED_SPELLS_CHANGED` | Only for a unit that is a world loot object |

The captures know all of these names except `REVEAL_CAPTURE_TOGGLED`, the two `DEBUG_` names and `PLAYER_EQUIPED_SPELLS_CHANGED` from other clients, and do not list them here.

## Tests

`tests/classic_event_lists.rs`; `tests/autoroll_compat.rs` (unknown name, caught error, `C_EventUtils`).
