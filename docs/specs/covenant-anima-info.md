# Covenant anima info

`C_CovenantSanctumUI.GetAnimaInfo()` reports the anima currency ID and reservoir limit. This spec covers the Retail and Forever supplied display observation and no-currency-row defaults. See [Covenant state model](../wiki/systems/covenant-state.md) for implementation details.

## What it must do

- [x] When the local currency list has no entry for anima currency 1813, return exactly two values: `1813, 0`.
- [x] Preserve the existing Forever and classic simulator empty-state result of `0, 0`. This is not a native-parity claim.

- [x] Without a supplied scenario `C_AnimaDiversion` describes the anima conductor of the Kyrian: texture kit `Kyrian`, map 1813, no nodes. `OpenAnimaDiversionUI()` then opens the stock window with a full map canvas. INFERRED: 1813 is the only Bastion row of `UiMap` with System 2 (Adventure) and map art; the native map of the event was not observed.

- [ ] `DepositAnima()` on Retail and Forever submits action `336767` when the supplied deposit eligibility is true, and returns no values. It does not change inventory or currency or emit completion events. VERIFIED (R88h195, Retail 70688): the eligible native click requests this action. INFERRED: the supplied eligibility bit gates the local request. Both profiles declare the call at `CovenantSanctumDocumentation.lua:29`; the selected upgrades XML binds the button click at line 595.

## How it works

- [C API boundary](../wiki/index.md)
- [Covenant state model](../wiki/systems/covenant-state.md)

## Implementation inventory

- `src/lua_api/state/support_types/adventure_map.rs` — default anima conductor.
- `src/c_api/scenario_observations/anima_display.rs` — Retail and Forever display observation.
- `src/c_api/scenario_observations/content_availability.rs` — supplied eligibility and deposit request.
- `src/lua_api/workarounds/temporary/campaign_covenant_defaults.rs` — guarded legacy defaults.
- `tests/c_campaign_covenant_defaults_probes.rs` — Retail no-data result and non-Retail scenario coverage.

## Tests asserting this spec

- `tests/c_campaign_covenant_defaults_probes.rs::retail_missing_anima_record_returns_currency_id_and_zero_limit`
- `tests/c_campaign_covenant_defaults_probes.rs::non_retail_covenant_sanctum_scenario_keeps_previous_reward`

- `tests/retail_visible_ui_5.rs::anima_window_opens_on_the_map_of_a_covenant`
- `tests/covenant_deposit_consumer.rs::original_sanctum_deposit_requests_action_only_when_eligible`

## Known gaps (current cycle)

- [x] INFERRED R88h123: `A_Admin.SetAnimaInfo(currencyID, maxDisplayableValue)` supplies the two numeric values independently of currency caps. Native derivation of the display limit is UNKNOWN. The two currency IDs in the consumer fixture are existing simulator catalog rows, not asserted to be native anima currencies.
- [ ] Native reservoir limit calculation, bag anima, or contained items are not modeled.
- [x] INFERRED: on Retail and Forever, `CanDepositAnima` reads the host's `animaDepositAllowed` boolean in `A_Admin.SetWorldContentAvailability`. An absent observation is false (offline scenario, not native policy). CovenantSanctumDocumentation.lua:20 declares the boolean query; the LOD CovenantSanctum TOC:6 selects the upgrades XML, whose Lua consumer at Blizzard_CovenantSanctumUpgrades.lua:300–302 enables or disables the deposit button. The native eligibility calculation remains UNKNOWN.
- [x] VERIFIED Retail CovenantSanctumDocumentation.lua:36–45 declares the pair. The selected CovenantSanctum TOC:6 loads the Upgrades XML; the original Upgrades Lua:156–163,330–354 initializes a currency display from the reported ID. Runtime proof: `covenant_deposit_consumer::covenant_original_currency_display_reads_supplied_anima_info`.


- [x] VERIFIED Forever CovenantSanctumDocumentation.lua:20,37–46 declares the same eligibility and display inputs. Blizzard_CovenantSanctum.toc selects the original LOD upgrades XML; the Lua consumer at :300–302,335–354 projects the supplied boolean and currency. The existing Retail tests also execute on Forever.

## Out of scope

- Deposit eligibility with a populated player inventory, action submission, server response, events, and parity beyond the inspected Retail and Forever builds.
