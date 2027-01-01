# Retail currency tooltips

Retail 12.1.5 currency tooltips publish R84/R84b `C_TooltipInfo` data through the original `GameTooltip` consumers. The source lives in `src/c_api/c_tooltip_info_currency.rs`; see the [tooltip-data system](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) for implementation details.

## What it must do

- [x] INFERRED (R88h253): Retail scenario `SetCurrencyAccountWide` sets or clears the declared `CurrencyAccountWide` input bit; the ordinary row hover and by-ID status agree. Transfer percentage and reputation label fields remain independent. Current native linkage of the public flag to tooltip gates is UNKNOWN.


### PTR quest-log rewards

VERIFIED: PTR 70493 `TooltipInfoDocumentation.lua:780–789` declares a string selector, currency index and nullable quest ID. `Mainline/QuestInfo.lua:1293` passes the selector and index. VERIFIED in the simulator: PTR shares the Retail selected-quest lookup and amount rules for `GetQuestLogCurrency`. Native PTR parity is INFERRED. The tooltip reads the same entry records as the reward panel (single source; see [quest-currency-323](quest-currency-323.md)). `tests/ptr_quest_currency_hover.rs` and `tests/ptr_quest_reward_currencies.rs` exercise the template and map panel. NPC currency lookup requires the active dialog to match the selected quest and pass the reward-context check. A simulator miss returns no values; native miss arity is UNKNOWN.

### Mists

`crates/sim-items/src/lua_api/globals/missing_surface/tooltip_info/mists_currency.rs`, for `SetCurrencyByID`, `SetCurrencyToken` and `SetBackpackToken`; tests in `tests/mists_currency_amounts.rs`.

- [ ] VERIFIED (clean room answer 110, Mists 5.5.4.70631): a currency with record flag 8 shows all amounts divided by 100, also the one earned this week. The lines use the divided amounts:
  - weekly maximum above 0: earned this week / weekly maximum;
  - maximum above 0 on total earned: quantity, then total earned / maximum, and no season line;
  - other maximum above 0: quantity / maximum;
  - season amount above 0: season line;
  - no weekly maximum and no maximum: one total line, unless a currency that uses total earned has a season amount.
- [ ] VERIFIED: no amount line without a player entry (`discovered`) or with flag bit 22. The caller's amount does not change the lines.
- [ ] VERIFIED (answers 177 and 178): the weekly and total cap amounts are `HIGHLIGHT_FONT_COLOR` below the maximum and `ERROR_COLOR` at or above it; the line is `NORMAL_FONT_COLOR`. INFERRED from Retail: the other amounts are white. UNKNOWN: a spacer line, digit grouping and the lines of `SetBackpackToken`.

### Forever compatibility

- [x] **VERIFIED R88h222:** By-ID hover uses the pinned Forever CurrencyTypes catalog rather than the displayed list. Positive results have type 5 and the selected ID; absent catalog IDs do not resolve. The optional amount has a separate presence flag. **INFERRED:** preserve absence for the Forever by-ID display; do not synthesize a zero amount-dependent line. The shared currency builder uses separate name and description fields, retaining an empty description. The native rendered lines and top-level quantity field are UNKNOWN.

- [x] **INFERRED from Retail:** Forever `GetQuestLogCurrency` accepts the documented `(type, currencyIndex [, questID])` arguments and publishes currency lines through the `GameTooltip:SetQuestLogCurrency` consumer.
- [x] **INFERRED for Forever 70707 (VERIFIED gates, Retail 70688 R84):** the tooltip builder publishes the `ACCOUNT_LEVEL_CURRENCY` label when the Forever CurrencyTypes row sets Flags_0 bit 24 or Flags_1 bit 3. In the Forever CSV (tail `MCRCurrencyID, Flags_0, Flags_1`), 3485 Renown - Legacy Rank is the only bit-24 row (`Flags_0=85721088`, bits 18/19/20/24/26); 3402 Merchant's Favor (`Flags_0=33562624` bits 13+25, `Flags_1=4` bit 2) and 1792 Honor Points (`Flags_0=2097152` bit 21) set neither account bit. 3485 is absent from the shipped scenario token list (CSV sha256 `7ab6a296…832199` matches the committed `currency-catalog-provenance.json`; its category 142 is Hidden), so it stays explicitly supplied, not live/default: its label is verified only through a supplied visible row driven by a direct `SetCurrencyToken` call at filter 2, not through the selected shipped pane; 3402/1792 negatives run through the selected Camelot pane hover. English tags are verified by R88h222-currency-labels, not display; result booleans stay separate from storage per currency-base-rows-and-result-fields-70688-70707. Modeled transfer percentages publish nil for these Forever rows (a CSV zero alone does not prove a Lua numeric zero), so no positive transfer percentage fires and the transfer/reputation labels stay off; no Forever transfer label is modeled.

### NPC quest dialog

- [x] **INFERRED from Retail for PTR and Forever:** `GetQuestCurrency(type, currencyIndex)` reads the supplied source row for the active NPC quest dialog and publishes currency data through the original QuestInfo reward button consumer.
- [x] **INFERRED (R88h182 pending):** when the active progress dialog supplies required currencies, `GetQuestCurrency("required", index)` selects that one-based progress row, reads its currency ID and uses its displayed required amount (not a raw hundredths value). An out-of-range index returns no values. Reward/choice NPC selectors read the active dialog quest's entry records (quest-currency-323). Native required-currency amount and body composition remain UNKNOWN.
- **VERIFIED source:** Retail and Forever `TooltipInfoDocumentation.lua:745` declare `GetQuestCurrency`; their selected `Mainline/QuestFrameTemplates.xml:61` calls `SetQuestCurrency(self.type, self:GetID())`, mapped by `TooltipDataHandler.lua:558`.

### Inputs and routing

- [x] `GetCurrencyByID` passes the signed amount unchanged and uses zero when the amount is absent.
- [x] `GetLootCurrency` and `GetQuestLogCurrency` divide signed quantities by 100 only when CurrencyTypes Flags_0 bit 3 is set; division truncates toward zero.
- [x] A `currency:` hyperlink passes its optional quantity to the shared producer without that division; absent quantity is zero.
- [x] `GetQuestLogCurrency` accepts the full `reward`, `required` and `choice` strings with ASCII case folding, converts the public index from one-based to zero-based by subtracting before truncation, and uses the selected quest only when questID is absent.
- [x] Quest currency tooltips read the selected quest's entry records: `currency_rewards` by reward ordinal, `currency_reward_choices` (quest-log: by currency-only ordinal in combined order; NPC dialog: by combined ordinal), and `required_currencies` by required ordinal. Currency text rows, local values and preformatted display strings remain explicit inputs.
- [x] **VERIFIED consumer IDs** (`Mainline/QuestInfo.lua:766–806,968–978,1293`, Retail/Forever/PTR caches): reward currency buttons keep the reward-list index; choice currency buttons get a currency-only counter, overriding the combined index used for display. Only the quest-log branch reassigns IDs; the NPC branch keeps the combined index from `QuestInfo_SetUpRewardCurrency`.

### Payload and rows

- [x] Populated payloads use type 5 and a data-instance ID, include the currency ID only when it is nonzero, and omit top-level quantity.
- [x] The first supplied CurrencyContainer text row matching currency ID and signed quantity wins; bounds are inclusive and maximum zero is unbounded. No match uses ordinary currency text.
- [x] Currency title, account labels and description use type 0; numeric rows use type 14 and the spacer uses type 1. Rows are left-only. The account label is exclusive (VERIFIED Retail 70688): the two account bits win, otherwise a positive transfer percentage wins, otherwise a qualifying Faction field 6 bit wins, otherwise no label. The description is the only wrapped row.
- [x] The XP row uses the getter's amount and ends the producer before spacer or cap rows.
- [x] A supplied local currency record with Flags_0 bit 22 clear permits the spacer and cap section; bit 22 suppresses both.
- [x] Weekly and total/season rows follow their verified maximum-source, scaling, flag and seasonal-exclusivity rules.
- [ ] VERIFIED (answers 177 and 178, Retail 70688): the weekly and total cap rows prefix the amount with `HIGHLIGHT_FONT_COLOR` below the maximum (signed less-than) and `ERROR_COLOR` at or above it; the row is `NORMAL_FONT_COLOR`. INFERRED: the total cap test reads the shown balance. UNKNOWN: where the coloured span ends in a localized format. The other total rows take the host-supplied prefix.
- INFERRED: Forever uses the same builder for these rows. Era and Anniversary have no modeled amount rows.

## How it works

- [Tooltip-data system](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation).
- [Hyperlink requests](tooltip-hyperlink.md) — R82 marker grammar and request routing.
- R84/R84b native evidence: `pr46-49-decomp-answers.md` (untracked decomp handoff) — Retail 12.1.5.70688.

## Implementation inventory

- `src/c_api/c_tooltip_info_currency.rs` — host inputs, Retail currency payloads and cap rows.
- `src/c_api/c_tooltip_info_loot.rs` — Retail `GetLootCurrency` dispatch.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs` — `GetCurrencyByID`, `GetQuestCurrency`, `GetQuestLogCurrency` and `GetHyperlink` dispatch.
- `src/lua_api/globals/missing_surface/tooltip_info/builders.rs` — shared line and identity construction.
- `src/lua_api/globals/missing_surface/tooltip_info/sources.rs` — Forever currency title payload plus the account-label row from Forever flag inputs.
- `src/lua_api/globals/currency_data.rs` — `forever_currency_flags` reads Flags_0/Flags_1 from the pinned Forever CurrencyTypes.csv.
- `src/lua_api/state.rs` and `crates/sim-base/src/lua_api/state/sim_state.rs` — initialize and store explicit currency and quest selector inputs.

## Tests asserting this spec

- `tests/tooltip_currency_r84.rs` — original by-ID, hyperlink, NPC quest reward and quest-log consumers, range-text, account-label, weekly and total/season consumers.
- `tests/tooltip_loot_currency.rs` — original loot hover, amount normalization and currency identity.
- `tests/tooltip_currency.rs` — currency name and top-level quantity assertions.
- `tests/keep_models_81.rs` — selected Camelot TokenFrame hover: flagged (3402) and unflagged (1792) Forever currencies with their catalog transfer percentage asserted.
- `tests/keep_models_82_currency.rs` — VERIFIED (R88h285): Forever 70707 `C_CurrencyInfo.IsAccountWideCurrency` tests word 0 bit 24 or word 1 bit 3. The CSV column mapping and native by-ID field linkage are INFERRED. Only 3485 matches in the pinned catalog, via word 0; 3402 and 1792 do not. The simulator keeps 3485 undiscovered. With a supplied list entry, the account queries, Camelot list icon and detail row follow the seed and explicit overrides. The separate tooltip label reads catalog data. Tests check absent transfer percentages for 3485 and 3402, not native transfer eligibility.
- `tests/visible_ui_defects.rs::original_quest_required_currency_first_hover` and `original_quest_required_currency_second_hover` drive the original quest progress buttons for distinct supplied catalog currencies and check visible identity; Retail also checks the merchant and quest reward-item controls.

## Known gaps (current cycle)

- [x] Quest source lists are the entry records (quest-currency-323); the former separate host result map is deleted. Resolver-miss Lua results remain UNKNOWN natively; the simulator returns no values.
  Classification: (c) miss publication is UNKNOWN in R84. INFERRED (simulator code, `npc_quest_currency` in `src/c_api/c_tooltip_info_currency.rs`): the NPC `required` selector first reads the active progress dialog's currency rows when present; when no progress list exists it falls through to `required_currencies` on the dialog quest's entry records. Other selectors read the entry records.
- [ ] The balance-helper formula, runtime number-format mode, locale grouping and total-row prefix selection are not modeled; tests supply explicit values or formatted text.
  Classification: (c) native-only inputs or formulas. R84 does not establish the balance formula or locale selection; no values may be invented.
- [x] CurrencyContainer row content and amount-dependent description formatting are host-supplied. No 70688 text catalog is claimed.
  Behavioral proof: `tests/tooltip_currency_r84.rs::set_hyperlink_resolves_currency_links` drives the original `SetHyperlink` consumer with a supplied matching range and with no amount; it checks distinct selected title, description and amount output. No 70688 text catalog is claimed.
- [ ] The recharge calculation remains unmodeled. R84 verifies the standalone clock/offset, cycle, wrapping and cap formula, but the effective-quantity caller discards its result. Current `CurrencyInfo` and `CurrencyTooltipInputs` have no recharge start, end, duration, amount, cap or time-offset fields, so there is no tooltip effect to assert.
  Classification: (c) missing backing fields and no established tooltip result. Do not invent recharge state or a row.
- [ ] The conditional error row remains unmodeled. R84 verifies a type-41 row after color remapping, but its predicate requires successful results from two unresolved helpers.
  Classification: (c) native-only predicate and text inputs.
- [ ] Locale-table aliases remain unmodeled.
  Classification: (c) R84 does not establish the locale table or aliases.

## Out of scope

- Other non-Retail currency producer and getter changes outside the Forever account queries and projections above.
- Guessed quest-list sources, missing-result behavior, error-row predicates, recharge state, balance formulas or formatter modes.

**VERIFIED base data (Retail 70688 and 70783):** Honor 1792 has Flags_0=2, Flags_1=0; Valorstones 3008 has Flags_0=3154402, Flags_1=32. Both have transfer percentage 80; neither has the account mask bits. **INFERRED:** the simulator uses these retained base values for token tooltip presentation unless host observations replace them. Native 70783 live tooltip labels and result Boolean linkage are UNKNOWN; Forever base rows are UNKNOWN.
