# Hyperlink tooltip requests

The hyperlink dispatcher follows R82/R82b, Retail 12.1.5.70688. Source lives in `src/c_api/c_tooltip_info_hyperlink.rs`; see the [tooltip investigation](../wiki/investigations/att-unit-hyperlink-tooltip.md). PTR/Forever reuse is INFERRED, not separate native proof. **VERIFIED (PTR pin, lane `ptr-actionbar-321`):** PTR `TooltipInfoDocumentation.lua` declares `GetHyperlink` (`:337`), `GetAchievementByID` (`:11`) and `GetCurrencyByID` (`:221`) identically to Retail, and PTR `TooltipDataHandler.lua:573` consumes `GetAchievementByID`; PTR therefore follows the modeled achievement-link and modeled-currency routing (no top-level `quantity`). The manual tooltip fixture must load `Blizzard_SpellTypeIconOverlay` on PTR before `Blizzard_ActionBar` (PTR `Blizzard_ActionBar.toc` `## Dep:` edge; manual `load_addon` does not auto-load dependencies), matching `tests/action_bar.rs`.

## What it must do

- [x] **VERIFIED (Retail 70688, R88h270 §2), INFERRED for PTR:** When the initial item lookup fails, `C_TooltipInfo.GetHyperlink` for a parsed `item:` link returns zero values. [GetItemByID](tooltip-item-context.md) instead returns one table with `dataInstanceID` and empty `lines`. This is not the later missing-description case. See `tests/keep_models_80.rs`.

- [x] Search the NUL-terminated input for all 22 R82 markers in native priority order, independent of text position. Accept raw tags and colored links; parse decimal and `0x`/`0X` numbers. VERIFIED — `tooltip_hyperlink_r82_marker_priority_precedes_text_position`, `tooltip_hyperlink_r82_raw_and_coloured_currency_omit_top_level_quantity`, and `tooltip_hyperlink_r82_rank_inputs_and_marker_inventory`.
- [x] Preserve parsed item descriptor, enchant, three gems, fourth-gem scalar, link level, contexts, upgrade mask, ordered bonus lists/modifiers, socket-bonus groups, crafter GUID and final scalar. Discard suffix/unique ID; never derive an owned GUID from them. Reject bonus count 16 or higher. VERIFIED — `tooltip_item_descriptor_original_hyperlink_preserves_bonus_lists` and `tooltip_hyperlink_r82_parses_item_request_fields_without_owned_identity`.
- [x] Keep the two wrapper integers separate. Preserve the item's existing second field when its wrapper value is absent. The native downstream meanings are UNKNOWN. VERIFIED — `tooltip_hyperlink_r82_parses_item_request_fields_without_owned_identity` and `tooltip_hyperlink_r82_spell_wrapper_values_do_not_replace_spell_identity`.
- [x] Spell links use mode 0, link semantics, disabled ordinary override resolution, and difficulty `-1` when absent, not a rank field. Wrapper integers do not replace the spell ID. VERIFIED — `tooltip_hyperlink_r82_spell_difficulty_is_not_rank`, `r81_spell_override_and_hyperlink_keep_distinct_identity_and_cost_range`, and `test_set_hyperlink_spell_link_populates_spell_tooltip`.
- [x] Currency links pass quantity unchanged, default zero, to the existing producer. The title is type 0, without divide-by-100 scaling. VERIFIED — `set_hyperlink_resolves_currency_links` and `tooltip_hyperlink_r82_raw_and_coloured_currency_omit_top_level_quantity`.
- [x] R84 adds the populated currency payload contract: the amount affects text/conditional rows but is not a top-level `quantity`; see the [currency contract](tooltip-currency.md). VERIFIED — `set_hyperlink_resolves_currency_links`.
- [x] `urlIndex`, `storecategory`, `perksactivity`, and `initiativetask` call no producer. Trade returns false; server response state stays unmodelled. Neither battle-pet spelling is a branch. VERIFIED — `tooltip_hyperlink_r82_no_producer_markers_do_not_fall_through`, `tooltip_hyperlink_r82_trade_returns_false`, and `tooltip_hyperlink_r82_rank_inputs_and_marker_inventory`.
- [x] R82b artifact rank text uses total after the flag check, including total zero despite lookup rank one. The second operand uses explicit normal-maximum/rank-limit/player-setting inputs. Adjusted maximum uses wrapping addition of `total-base` followed by a signed cap comparison. Flag 16 decrements the bonus only when signed-positive; nonzero adjusted bonus uses increase color, zero uses highlight. VERIFIED — `tooltip_hyperlink_r82_apower_rank_colour_uses_adjusted_bonus` and `tooltip_hyperlink_r82b_artifact_display_math_uses_explicit_context`.
- [x] Essence mode 2 uses explicit rank/main/passive selection and supplied localized headings, emits identity type 8, and orders main before passive without next-rank/source/requirement annotations. VERIFIED — `tooltip_hyperlink_r82_essence_uses_supplied_rank_spell_selection`.
- [x] Conduit mode 1 clamps signed rank below one, emits descriptor rows before description, preserves item-level metadata and suppresses soulbound. VERIFIED — `tooltip_hyperlink_r82_conduit_clamps_rank_and_suppresses_soulbound`.
- [x] Quest uses a supplied quest-log record or known Retail/Forever quest catalog record as its record-provider seam and emits identity type 23 plus one type-0 title. INFERRED R88h226: catalog titles remain available after abandon; native retention is UNKNOWN. Retail PvP talent uses primary SpellID and suppresses annotations. VERIFIED — `tooltip_hyperlink_r82_quest_shows_its_title_its_state_and_its_text` and `tooltip_hyperlink_r82_pvptal_uses_primary_spell_without_annotation`.
- [ ] Retail, PTR and Forever: behind the title, a quest in the log has the row `QUEST_TOOLTIP_ACTIVE` in `FRIENDLY_STATUS_COLOR`; then a quest with a text has a row with one space and the text, wrapped, in `HIGHLIGHT_FONT_COLOR`. All rows of a quest link have type 0, the rows with one space too (VERIFIED, clean room answer 681-8). The text is the short one of the objectives (VERIFIED, answer 699). An optional objective has the text `OPTIONAL_QUEST_OBJECTIVE_DESCRIPTION` ([supply](quest-objective-progress.md)).
- [x] VERIFIED (Retail R88h226, Forever answer 681-8): A positive requirements count produces a spacer, the localized Requirements heading and ordinary (type 0) left-text rows prefixed by ` - `. INFERRED: use the supplied quest objective count and text. This does not change quest link return arity, active-label eligibility or record retention.
- [x] VERIFIED (Retail R88h234): A keystone link contains item ID, challenge map ID, level, four ordered affix IDs, and explicit resilient level. The link uses the existing item route with mode 0 and clear preview (R88aw); it does not read the selected receptacle's instance state.
- [x] VERIFIED (Retail R88h234): A resolved map yields a localized dungeon title; otherwise use the generic keystone title. Emit the level, an explicit nonzero resilient level, and one heading followed by each resolvable affix in slot order. Skip zero IDs without skipping later slots; preserve duplicates. INFERRED: Use the simulator map and affix names to set the item header, and retain other common item rows. Exact live row indices and full rendered row set are UNKNOWN.
- [x] **INFERRED simulator policy (Retail, R88h272 Q4):** For a known achievement with an unresolved character GUID, keep the title and description but omit the status row instead of showing a permanent `Retrieving data` line. Resolved-character status and the separate `SetAchievementByID` route are unchanged. **VERIFIED (Retail Lua):** the achievement routes delegate to native producers; Lua adds no achievement loading or status line. Native status, cache behavior, and by-ID rows are **UNVERIFIED**.
- [ ] **INFERRED (Forever 70707, R88h212):** The achievement link ID selects a catalog title for the ordinary General chat click. The selected UI calls `GetHyperlink` (`Mainline/ItemRef.lua:390–413`, `TooltipInfoDocumentation.lua:337`). Use the declared `TooltipDataType.Achievement` (`TooltipInfoSharedDocumentation.lua:108`). Native criteria, completion, dates and their source are UNKNOWN; do not derive them from the simulator's generated link.

- [ ] **VERIFIED (Forever R88h218):** an ordinary spell link clears both rank-subtext controls. It displays neither a right-hand rank nor a separate rank row. The 70707 records for 1459 and 10157 have rank metadata, base points 2 and 31, and `SpellDuration` row 42 (3,600,000 ms). **INFERRED:** render those amounts and one hour through the existing description resolver. Full native line list and final localized wording remain UNKNOWN.
- [ ] **VERIFIED (Forever R88h218):** the `quest:` link supplies the parsed ID to the quest builder; a resolved record emits its title before the active-state check. **INFERRED:** the simulator uses the same known-title catalog as `GetQuestLink`, including after abandonment. Native retention/cache lifetime and server request behavior are UNKNOWN; unknown IDs do not fabricate records.

## How it works

- [Tooltip investigation and removal boundary](../wiki/investigations/att-unit-hyperlink-tooltip.md)
- [Tooltip system](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation)

## Implementation inventory

- `src/c_api/c_tooltip_info_hyperlink.rs`: dispatch and existing-producer composition.
- `crates/sim-items/src/c_api/c_tooltip_info_hyperlink/parse.rs`: typed requests and R82b rank arithmetic.
- `src/c_api/c_tooltip_info_hyperlink/inputs.rs`: explicit native-UNKNOWN state/record inputs with consumer citations.
- `src/c_api/c_tooltip_info_hyperlink/catalog.rs`: isolated INFERRED 70391 artifact/conduit bindings and R82 prefix composition.
- `src/c_api/item_descriptor/link.rs`: parsed item descriptor fields.
- `src/lua_api/globals/missing_surface/tooltip_info/`: bounded item/spell/currency adapters; no new producer formulas.
- `src/lua_api/frame/methods/widgets/tooltip/content.rs`: frame-method request forwarding without item-ID bypass.

## Tests asserting this spec

- `tests/tooltip_hyperlink_r82.rs`: `tooltip_hyperlink_r82_raw_and_coloured_currency_omit_top_level_quantity`, `tooltip_hyperlink_r82_marker_priority_precedes_text_position`, `tooltip_hyperlink_r82_no_producer_markers_do_not_fall_through`, `tooltip_hyperlink_r82_trade_returns_false`, `tooltip_hyperlink_r82_apower_rank_colour_uses_adjusted_bonus`, `tooltip_hyperlink_r82_conduit_clamps_rank_and_suppresses_soulbound`, `tooltip_hyperlink_r82_essence_uses_supplied_rank_spell_selection`, `tooltip_hyperlink_r82_quest_shows_its_title_its_state_and_its_text`, `tooltip_hyperlink_r82_pvptal_uses_primary_spell_without_annotation`, `tooltip_hyperlink_r82_parses_item_request_fields_without_owned_identity`, `tooltip_hyperlink_r82_spell_difficulty_is_not_rank`, `tooltip_hyperlink_r82_spell_wrapper_values_do_not_replace_spell_identity`, `tooltip_hyperlink_r82_rank_inputs_and_marker_inventory`, and `tooltip_hyperlink_r82b_artifact_display_math_uses_explicit_context`.
- **VERIFIED (test source):** The marker-priority fixture resolves catalogued Hearthstone (`6948`) as an Item even though the `currency:` marker occurs earlier in the input. This fixture checks that pair, not every pair of markers.
- `tests/forever_visible_ui_16.rs`: `original_chat_ranked_spell_hyperlinks` and `original_chat_retained_quest_hyperlinks` exercise two distinct original chat links for each case.
- `tests/tooltip_hyperlink_r82.rs::tooltip_hyperlink_achievement_unknown_guid_omits_retrieving_data`: checks an unresolved incomplete link, a zero GUID, and an unresolved completed link through both `GetHyperlink` and `SetHyperlink`. **VERIFIED (merge `2af49134fc`, verify-uf82 §C):** Retail and Forever passed. Forever uses its own catalog and preserves its title-only route; this is not proof of the Retail status producer on Forever.
- `tests/tooltip_item_descriptor.rs`: `tooltip_item_descriptor_original_hyperlink_preserves_bonus_lists`.
- `tests/tooltip_currency_r84.rs`: `set_hyperlink_resolves_currency_links`.
- `tests/tooltip_residual_prefork.rs`: `tooltip_residual_keystone_links_keep_sell_price_preview_clear` drives two eight-scalar keystone-marker links through the original `SetHyperlink` consumer.
- `tests/ui_fix_66.rs`: two original chat links with one item ID and distinct map/level inputs, including ordered affixes and explicit resilience; each checks an ordinary item link as a control.

VERIFIED on code tree `195448e8b` after the m41 merge: Retail library 2264/2264 and tooltip-related integration 653/653 pass, with zero compiler warnings. VERIFIED on preceding production tree `0763fde84`: PTR and Forever each pass all 15 exact changed cases, with zero warnings. These are simulator proofs, not full native output equivalence; request-only and catalog evidence limits remain as stated above.

## Known gaps (current cycle)

- [ ] Difficulty, mode and unknown wrapper fields are retained but cannot affect the current spell producer, which has no corresponding inputs. R81 integration is separate.
  Reason: R82 verifies request fields, but does not establish the missing downstream producer effects; R81 integration remains separate.
- [ ] Artifact/conduit common spell rows remain the existing description-only composition while R81 changes the producer; no guessed cost/learn/footer rows are added.
  Reason: R82 leaves the complete serialized spell rows UNKNOWN, so adding them would invent native output.
- [ ] Catalog bindings are INFERRED 70391 values, isolated in a droppable commit. The existing standalone artifact getter's flag8/maximum policy is not reused as hyperlink evidence.
  Reason: The bindings have only 70391 inferred evidence, not direct R82 native confirmation.
- [ ] The remaining seven keystone scalar-to-request mappings are UNKNOWN and discarded.
  Reason: R82 proves eight scalars and an item request, but not the field mapping.

## Out of scope

Unit object lookup, quest objectives/state rows, native achievement rows beyond the bounded simulator policy above, instance-lock rows, exceptional malformed input and native miss arity are UNKNOWN. They must not produce guessed rows. Talent output is unmodelled because no selected Retail link producer was established; non-Retail PvP talent lacks a row source. Enchant validation, curio/mount discriminators, Maw-power record selection and the remaining seven keystone scalar mappings stay unmodelled where the backing lookup or request mapping is unknown. No unrelated producer substitutes for them.

- [x] INFERRED R88h226: Retail Mount Journal links use `mount:<spellID>` and project the corresponding mount catalog row even if the ordinary spell is absent. The native reader accepts this marker (VERIFIED); the native journal output encoding and exact mount tooltip content remain UNKNOWN.
