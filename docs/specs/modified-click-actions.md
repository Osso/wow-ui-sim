# Modified-click actions

Modified-click action bindings select the action used by Blizzard item-click handling.

## What it must do

- [ ] With BUTTON1 down, Shift selects CHATLINK and Control selects DRESSUP in the Retail `HandleModifiedItemClick` consumer.
- [ ] Action bindings can be read and changed through `GetModifiedClick` and `SetModifiedClick`.
- [ ] `EXPANDTOOLTIP` has the default SHIFT on PTR and Forever. Retail does not have it.
- [ ] Defaults come from the selected profile's Blizzard `ModifiedClick` definitions, not invented values. Before the file loads, the state has the rows of that file. Wrath takes them from `FrameXML/Bindings.xml`.
- [ ] An unknown action gives nil on Retail and PTR (VERIFIED) and "NONE" on the other clients (INFERRED). `SetModifiedClick` raises for it (VERIFIED on Retail, INFERRED on the other clients).

**VERIFIED:** the loader selects `Blizzard_FrameXML/Bindings_Standard.xml` for Retail and PTR; PTR declares SELFCAST=ALT, FOCUSCAST=NONE, and AUTOLOOTTOGGLE=SHIFT at lines 1776–1781. Retail's standard definitions at lines 1776–1797 include CHATLINK=`SHIFT-BUTTON1` and DRESSUP=`CTRL-BUTTON1` at lines 1782–1783. The selected `Blizzard_ItemButton_Mainline.toc:5-9` loads `Mainline/ItemButtonTemplate.xml:3`, which loads the consumer at `Mainline/ItemButtonTemplate.lua:367-400`. That consumer checks CHATLINK before DRESSUP.

## How it works

- See [Lua API](../wiki/systems/lua-api.md).

## Implementation inventory

- `src/lua_api/globals/real/modifier_keys.rs` — modifier queries.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — the modified-click state of all clients, initialized from pinned profile definitions in bare environments and refreshed from selected XML by `src/loader/addon.rs`.

## Tests asserting this spec

- `tests/modifier_keys.rs::{an_action_has_a_binding_only_on_the_clients_that_define_it,modified_click_setter_validates_catalog_and_returns_no_values}` — the rows and the setter on every client.
- `tests/blizzard_item_button_loads.rs` — selected Retail consumer routing.
- `tests/keybindings.rs::modified_clicks_round_trip_through_runtime_surface` — selected Retail/PTR defaults after `Blizzard_FrameXML` loads.
- `tests/startup_api_stubs.rs::startup_client_time_camera_and_channel_globals_are_callable` — Retail/PTR SELFCAST default after `Blizzard_FrameXML` loads.

**VERIFIED:** Retail `Bindings_Standard.xml:1779` and Forever `Bindings_Camelot.xml:1537` define `AUTOLOOTTOGGLE=SHIFT`. Both selected `Blizzard_SettingsDefinitions_Frame.toc` files have `AllowLoad: Game` and load `Controls.xml`, which selects `Controls.lua:65`; `Blizzard_Settings_Shared/Blizzard_Setting.lua:366–375` reads and writes the binding through the setting. The typed string setting behavior is inferred from the shared consumer; native edge-case behavior remains unknown.

## Known gaps (current cycle)

- [ ] VERIFIED Retail R88h14: `SetModifiedClick` accepts a string or number action argument, raises on an unknown action, and returns zero values on success. Forever parity is INFERRED from the shared binding consumer.
- [ ] Native semantics for extra held modifiers, NONE, nil action, button matching outside a click, binding grammar, and persistence are UNKNOWN.

## Out of scope

- Full input binding persistence and unrelated input behavior.
