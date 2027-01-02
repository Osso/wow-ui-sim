# Spell tooltip composition

The shared spell tooltip producer uses R81 Retail 12.1.5.70688 evidence for its outer composition. Its source is `src/lua_api/globals/missing_surface/tooltip_info/spell.rs`. [Tooltip data](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) describes the host-input boundary. This is not a claim of native parity for other builds.

## What it must do

- [x] INFERRED (R88h253 and matching retained 70448/70961 selected rows): the Retail Spellbook renders the first effect's area radius and amount magnitude for Devotion Aura and Crusader Aura, not simulated damage. The active Arcane Intellect and Power Word: Fortitude buff icons select their separate aura description templates and base effect values. The Fortitude second-effect positive condition is evaluated; no timer row is inferred. Exact 70783 effect links, live modifiers and rendered native body remain UNKNOWN.


- [x] Retail and Forever original stance-bar hover resolves the supplied slot's spell. **VERIFIED (R88h194):** in both native builds, `UberTooltips` selects content mode. The name row (SpellName) can have subtext on the right in both modes; enhanced mode appends the ordinary wrapped SpellDescription, compact mode omits it. Other eligible rows can intervene. Keep the current modeled title, ID, and existing spell tooltip content; do not invent a description for an unresolved catalog entry. `TooltipInfoDocumentation.lua:960` declares `GetShapeshift` in both profiles; selected `Blizzard_ActionBar/Shared/StanceBar.lua:131–136` (Retail), `:132–137` (Forever) call `SetShapeshift`.
- **VERIFIED (Forever 70707 DB2):** Paladin aura ranks use the exact SpellName, Spell, SpellMisc and first SpellEffect rows from the same-build exports authenticated by `data/blizzard/db2/wowforever-1.60.1.70707/camelot-traits-provenance.json`. Devotion 643 has Rank 3 and stored base 275; Retribution 7294 has Rank 1 and stored base 5. Other modeled Paladin aura rank rows use that same source. **UNKNOWN:** exact radius row 10, final modified numbers, Retail 70688 spell-effect records. The shared simulator description resolver uses the available records without inventing the radius; do not claim native numeric text parity.
- `tests/auction_chat_consumer_regressions.rs`: two original aura hover inputs on each profile with enhanced then compact CVar modes; exact title, identity, available description, and Forever rank text. `tests/tooltip_basic.rs` covers the direct method/data equivalence.

- [x] Retail Mastery row hover resolves Fire Mage (12846, Mastery: Ignite) and Marksmanship Hunter (193468, Mastery: Sniper Training) through the shared spell tooltip producer. VERIFIED identities, icon, school and Attributes_9: `data/blizzard/db2/retail-12.1.5.70783/{ChrSpecialization,SpellName,SpellMisc-class-spellbook-subset}.csv`. The original Mainline paper doll appends these spell records before the rating line (`PaperDollFrame.lua:1186–1213`). Native description and targeting remain UNKNOWN; missing fields use the existing catalog conventions.

- [x] Resolve the Retail action-button descriptions for Disintegrate, Fiery Brand, Echo and Frost Strike using the 70783 effect, duration and variable rows listed in R88h154. Disintegrate uses periodic total; Echo evaluates `$ceil`; Fiery Brand reads its two separate effect slots; Frost Strike selects one weapon branch and expands the variables from `SpellDescriptionVariables` row 609. The off-hand predicate, preview formulas and rounding are INFERRED; these are not measured native per-character amounts. The original action-button test covers both weapon states.

- [x] INFERRED (simulator catalog): `C_Spell.GetSpellLink` and the shared spell tooltip source recognize the same spells of the [client spell table](client-spell-table.md) as the guild perk identity getter. Retail GuildPerks.lua:41–46 uses the link on hover; the supplied Hasty Hearth and Mount Up rows must display their own tooltip titles. Native perk descriptions and exact effect amounts remain UNKNOWN. VERIFIED declarations: pinned Retail `Blizzard_APIDocumentationGenerated/SpellDocumentation.lua:408`, Forever `SpellDocumentation.lua:449`, and both `TooltipInfoDocumentation.lua:1045`.
- [x] VERIFIED R81 Q1: GetSpellByID resolves an effective spell with override resolution enabled. A spell hyperlink keeps the parsed ID and passes a link context without suppressing cost or range.
- [x] VERIFIED R81 Q1: ordinary detail rows follow replacement, Azerite annotation, cost/range, cast time and cooldown order. Replacement requires a nonzero override, a resolved name and no suppression; it is left-only, type 0, normal color, without wrapText.
- [ ] [Tools, worn item, form and reagents](tooltip-spell-requirements.md) have their own rows after the cast row and before the description.
- [x] VERIFIED R81 Q1/Q2: cost/range rows are highlighted type 0; empty buffers add no row on the screen. The data has [an entry for them](spell-tooltip-cost.md#range) on Retail, PTR and Forever. The places of the costs and the ranges are in [costs and range](spell-tooltip-cost.md).
- [ ] On Retail and PTR, a spell with a `SpellEmpower` row (`data/blizzard/spell_empower.tsv`) shows `SPELL_CAST_PRESS_HOLD_RELEASE` in place of the cast time. The number is the duration of the spell in seconds, not its stages. Spell haste divides it if `SpellMisc` Attributes_8 has `0x20000` and Attributes_5 lacks `0x2000`; the result is rounded to a whole millisecond. **VERIFIED** on Retail and Forever (clean room answer 702), **INFERRED** on PTR, which uses the Retail rows. **UNKNOWN**: the rows of Forever; its table could not be read, so no Forever spell has the row.
- [x] VERIFIED R81 Q3: apply the supplied mode, native SpellMisc attribute-group masks, alternate-header and first-effect skip conditions. Existing attributes_9 catalog provenance remains separate from R81's verified native mask.
- [x] VERIFIED R81 Q2: positive final cast milliseconds select SPELL_CAST_TIME_SEC below 60000 and SPELL_CAST_TIME_MIN otherwise, formatted through the Blizzard global.
- [x] The text without a cast time, first match: channeled `SPELL_CAST_CHANNELED`; a negative time `SPELL_CAST_TIME_INSTANT`; on the next swing `SPELL_ON_NEXT_SWING`; on the next ranged attack `SPELL_ON_NEXT_RANGED` (not Retail, PTR and Forever); with a cost above 0 `SPELL_CAST_TIME_INSTANT`; else `SPELL_CAST_TIME_INSTANT_NO_MANA`. VERIFIED on Retail and Mists (clean room answer 314, A). INFERRED: PTR and Forever do as Retail, the other clients as Mists.
- [x] `data/blizzard/spell_cast_rows/` has the rules of each client. A spell whose data does not give the text, for example one without a `SpellMisc` row, has no cast row, and never a default text.
- [ ] A passive spell can have a line in the place of the cast row, VERIFIED on Retail, PTR and Forever (answers 314, B, 401, a and 402). Mists has no such line (VERIFIED); INFERRED: Wrath, Era and Anniversary do as Mists. Only the client data (`SpellMisc`, `SpellEffect`) gives these rules.
  - `SPELL_PASSIVE`: type 33, highlighted, without a right text and without wrapping.
  - `SPELL_UPGRADE` (word 13 bit 2), else `SPELL_CURIO` (word 15 bit 7), replaces it: type 0, both sides highlighted, on the right the right text of the name line, or an empty text. INFERRED: that text is the subtext of the spell.
  - No line: word 14 bit 3; a first effect of type 47; an effect of type 53; an effect of type 24, 59, 157, 189, 222, 288, 294, 295 or 296 with an item. INFERRED: the item is `EffectItemType`. No passive spell of the three clients has one of these effects.
- [x] A passive, trade skill or attack spell has no cast row. VERIFIED (answer 314, A). Only the client data gives this rule and that of the hidden cast text; a host does not supply their attribute bits.
- [x] The cost of the rule above is the supplied cost text if there is one, else the amount from the client table that `C_Spell.GetSpellPowerCost` gives.
- [ ] Without host texts the costs and the range come from the client tables ([costs and range](spell-tooltip-cost.md)).
- [ ] `GetSpellByID` and `SetSpellByID` show the subtext of the spell, for example `Rank 2`, on the right of the name when `showSubtext` is set. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 584, also for the next point). The text has `DISABLED_FONT_COLOR`.
- [ ] An action, macro or possession button shows the subtext for both values of `UberTooltips`; a spell book slot, a trainer and a link never do. INFERRED for possession and on Wrath, Era and Anniversary. UNKNOWN: pet actions.
- [x] UNKNOWN helpers use neutral host inputs: final cost, ranges and final cast milliseconds. An absent input comes from the client tables ([cast times](spell-cast-times.md)). The time that is left of an aura comes from the clock ([aura rows](tooltip-aura-lines.md)).
- [ ] INFERRED: a spell without a description in our data has no description row, and no text in its place. VERIFIED: no stock Lua file of a client compares a text with "No description available"; the one reader of the `SpellDescription` row type (`Blizzard_TalentButtonTierTrackTemplates.lua:33`) changes the row when it is present.
- [ ] Each spell of the [client spell table](client-spell-table.md) has these rows.
- [x] The unsupported fixed slot-to-key binding line is absent.
- [x] The full cooldown is on the right side of the cast time, in the same highlighted type 0 row. VERIFIED on Retail and Mists (answer 314, B). It is never on the left side. Retail keeps it when only the cast text is hidden: the left text is then one space. A spell attribute can hide the cooldown alone.
- [x] The full cooldown has one decimal unit: `SPELL_RECAST_TIME_SEC`, `_MIN`, `_HOURS` or `_DAYS`, the largest unit that fits. VERIFIED on Retail and Mists (clean room answer 312, D). The time is the longest of the own cooldown, the category cooldown and the recovery of one charge; the global cooldown does not count. The text is `SPELL_RECAST_TIME_CHARGES_*` if the recovery is the longest and the spell has more than one charge. VERIFIED (answer 314, C).
- [ ] `GameTooltip:SetSpell` of the Wrath spell book has the rows of `SetSpellByID`, with the rank on the right of the name (INFERRED).
- [x] VERIFIED (stock `GlobalStrings.lua`): Wrath has `SPELL_RECAST_TIME` only in seconds and minutes, and no charge or recharge text. INFERRED: Wrath shows an hour or more in minutes.
- [x] Two rows show the time that is left: `SPELL_RECHARGE_TIME_*` below the maximum of charges, then `ITEM_COOLDOWN_TIME_*` while a cooldown runs. The second is absent if no charge is left and the recharge ends at the same time, and in the tooltip of a spell link. VERIFIED (answer 314, D to F). INFERRED: the global cooldown alone counts if the spell waits for it.
- [x] The time that is left is divided by the rate and rounded up to whole seconds, then to one whole unit. VERIFIED (answer 312, C): on Retail 90 sec, 90 min and 36 hours are the last values of their units; on Mists 59 sec, 59 min and 23 hours. INFERRED: PTR and Forever do as Retail; Wrath, Era and Anniversary as Mists.
- [x] `SPELL_MAX_CHARGES` shows from 2 charges: on Retail between the recharge and the remaining cooldown, on Mists after the description. VERIFIED (answer 314, E). INFERRED: PTR and Forever do as Retail, the other clients as Mists.

- [ ] `GetTraitEntry(entryID, rank)`, VERIFIED on Retail (answer 401), INFERRED on PTR and Forever. Mists and Wrath do not declare the getter; the simulator has it there with the same rule, without the empty entry.
  - A trait with a spell has the rows of that spell without the name row and its subtext. The stock Lua adds the title, the rank, `Next Rank:` and the costs of the talent.
  - The spell is the visible spell of the definition, else its spell (INFERRED), and not the current override of the player.
  - The first line is `REPLACES_SPELL` (type 0, normal color) if the definition replaces a spell. The bit 15 of word 10 of the attributes of that spell hides it, as for a PvP talent (VERIFIED, answer 402).
  - The text of the definition is the source of the description row. The other rows stay. If this text contains the text of another spell (`$@spelldesc`), `tools/raw_spell_texts.py` puts that spell in the generated texts.
  - The rank changes only [the amounts of the description](#amounts-of-a-talent-by-rank). A missing rank and the rank 0 are the rank 1 (VERIFIED, answer 440, b); INFERRED: so is a negative rank.
  - A trait without a spell has one line (type 0, normal color, wrapped) with the text of the definition, also if it is empty. Its tokens stay. The client sets no type and no ID (VERIFIED, answer 402); INFERRED: both are nil in Lua, which the stock `TooltipDataHandler.lua` accepts.

### Amounts of a talent by rank

Clean room answers 440 and 441. Retail, PTR and Forever; the other clients have no such data in the simulator.

- [ ] `tools/gen_item_effect_texts.py` writes `data/blizzard/item_effect_texts/<client>-talent-points.tsv`: definition and effect (from 1), operation, curve type, points `rank:value` in the order of the client.
- [ ] Operation 0 sets the amount, operation 1 multiplies it, and the others change nothing (VERIFIED). The last row of an effect counts (VERIFIED); INFERRED: the client reads the rows by ID.
- [ ] A curve of type 0 is a line between two points and keeps its first and last value outside them. A curve of type 2 with three points is a quadratic Bezier curve through the first and the last point, and its formula continues outside them (VERIFIED, answer 441). Other types and numbers of points do not occur in the data; the generator stops with an error for them.
- [ ] The amounts that a rank can change stay in the texts as `$<spell><letter><effect>`: those of the spell and the visible spell of a definition, and of the texts that they contain (VERIFIED, answer 440, c). `<client>-amounts.tsv` has their values without a rank. A text with such an amount is not written into another text, which keeps `$@spelldesc<spell>`.
- [ ] The rank changes `$s`, `$S`, `$m`, `$M`, `$o` and `$O`, also in `${...}` and in named variables. It does not change `$w` and the other tokens. `$o` is the changed amount by the number of ticks (VERIFIED, answer 440, c). INFERRED: the part of the power of the player is in the amount that operation 1 multiplies.
- [ ] In the text of a trait only a token of the spell of the text changes. A text that it contains counts as the text of the other spell, with the same definition and rank (VERIFIED, answer 440, c). Example: 268501 names its second effect and has points for the first one, so its 15% stay, but the first amount of the text of 259491 in it becomes 15 or 30.
- [ ] `C_Traits.GetTraitDescription(entryID, rank)` gives the text of the spell of the definition, not of its visible spell, with the amounts of the rank. The rank 0 is the rank 1, and a negative rank is an error (VERIFIED, answer 440, b and c). CHOSEN: a missing rank is an error too. The tokens of the own text of a definition are read (INFERRED); without a spell they stay, as in the tooltip (INFERRED).
- [ ] The tooltip of a spell has the amounts of the learned talents, also for an effect of another spell that its text names. The key is the spell of the definition, not its visible spell; no definition with points has two different ones in the data. An effect of a talent that is not learned has its usual amount. `C_Spell.GetSpellDescription` never has the amounts of a talent (VERIFIED, answer 440, c and d). INFERRED: a spell link, and the tooltip that `$@spelltooltip` adds, do as the tooltip of a spell. The texts of items, auras, recipes and trainers have the usual amounts (UNKNOWN in the client).
- [ ] The learned ranks are the committed ranks of the active class config. A staged rank does not count (INFERRED, answer 440, d). The selected entry of a node gets the rank; without one, the entries get it in their order, each up to its highest rank (INFERRED). CHOSEN: of two definitions with one spell, the one with the lowest node ID counts; in the data of Retail no such pair in the class trees has points. The client takes the first one (VERIFIED) in an unknown order.
- [x] On Retail, PTR and Forever `$d` is `(duration + milliseconds) * factors` of the learned talents and the auras of the player that change the duration, rounded to whole milliseconds. A changing effect fits by its class mask or by a label. The text of an aura of another unit has these changes only with an attribute. Haste divides the result of a spell with the attributes for it and a period, also in such a text, and the number is rounded again. `$12345d` has the changes of the other spell (VERIFIED on Retail and Forever, answer 713, B; INFERRED on PTR, and that the amount of an effect is its `$s`).
- [x] `tools/duration_changes.py` writes the changing effects into the row of the duration, and the written text keeps the token `$774d`.
- [x] On these clients the ticks of `$o` are this duration by the changed period, with their fraction, and one more with an attribute (VERIFIED on Retail and Forever, answer 718, C; INFERRED on PTR). The period has its own changes, also in the text of an aura of another unit, and then the haste of a spell with the attribute for it (VERIFIED; which attribute is INFERRED). In the text of an aura of another unit haste changes neither value of `$o` (VERIFIED for the duration, INFERRED for the period). Example: Shadow Word: Pain of Forever with 15275 has 8 ticks and not 6. The row of the effect has the period in `every=`.
- [ ] GAP: the simulator has no granted and no bonus ranks, so they are 0. The configs of professions and other systems do not count.
- [ ] GAP: the `$ec` tokens and `$s` in a comparison of `$?` are not read; the client has the changed amount there.

### UF83 and FF64 buff text

- [x] Retail target `SetUnitDebuff` and `SetUnitDebuffByAuraInstanceID` must preserve the [fixture name](aura-spell-identifier.md) and show `Physical damage taken increased by 5%.` for spell 113746. VERIFIED (R88h287): the 70391, 70448 and 70961 aura templates use `$w1` with effect 126739 (index 0, base 5). Transfer to 70783 and rendering are INFERRED. This does not change the cast description or define behavior for absent aura data.
- [x] **VERIFIED (UF83 Retail receipt):** `GameTooltip:SetUnitAura` and `SetUnitAuraByAuraInstanceID` show `Intellect increased by 3%.` for 1459, `Versatility increased by 3%.` for 1126, and `Cooldown of Hover reduced by 15%.` for 381748 in the simulator.
- **VERIFIED (R88h280 Q3 and R88h283):** Retail exports 70391, 70448, and 70961 store `Versatility increased by $w1%.` for 1126 (aura effect row 404, base 3) and `Cooldown of Hover reduced by $s1%.` for 381748 (row 1012782, base −15). Both rows have radius index 12. Transfer to 70783 and the rendered magnitudes are **INFERRED**; the exact native rendered text is **UNKNOWN**. The two Retail additions are catalog rows used by the shared resolver, not a Forever rule.
- [x] **VERIFIED (Forever test at `0c96561525`):** The Forever hover uses the 70707 `AuraDescription_lang`, not cast text. The combined `tests/ui_fix_83.rs` asserts `Increases Intellect by 2.` for 1459 and `Increases armor by 34.` for 1126 on both routes. Do not append the cast duration or use Retail percentages. No Forever assertion is made for 381748. The pre-integration UF83 Forever receipt used the older cast wording for 1459; it does not verify these combined assertions.

## How it works

- [Tooltip data](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation)

## Implementation inventory

- `src/c_api/spell_tooltip.rs`: explicit host helper results and verified native masks.
- `src/c_api/spell_tooltip_cost.rs`: cost eligibility, the host text and the costs of the client table.
- `src/lua_api/globals/missing_surface/tooltip_info/spell.rs`: shared rows and aura presentation.
- `src/lua_api/globals/missing_surface/tooltip_info/spell_cast_row.rs`: the cast row; `src/spell_cast_rows.rs` and `tools/gen_spell_cast_rows.py`: its rules by client.
- `src/c_api/spell_tooltip_cooldown.rs`: the full cooldown and the time that is left; the result of `SetAction` for a macro uses it too.
- `src/lua_api/globals/missing_surface/tooltip_info/spell_cooldown_lines.rs`: the full cooldown text and the rows below the cast row.
- `crates/sim-items/src/lua_api/globals/missing_surface/tooltip_info/cooldown_text.rs`: units and rounding.
- `src/c_api/c_tooltip_info_spell_mount.rs`: direct spell options and unchanged secret-input policy.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs`: generic option routing and action lookup.
- `crates/sim-base/src/spell_amounts/talent_points.rs`: the change of an amount by a rank. `learned_talent` in `src/lua_api/globals/missing_surface/traits.rs`: the committed ranks.
- `tools/talent_points.py` (test `tools/test_talent_points.py`): the amounts of a talent by rank.
- `src/lua_api/globals/missing_surface/tooltip_info/trait_entry.rs` and `src/c_api/talent_spell.rs`: the tooltip and the spell of a trait.

## Tests asserting this spec

- **VERIFIED (`0c96561525`):** Retail and Forever each passed both `auction_chat_consumer_regressions::original_stance_hover_*` tests, `tooltip_basic::test_set_shapeshift_populates_spell_tooltip`, and `ui_fix_83::ui_fix_83_stocked_buff_hovers_publish_catalogued_texts`. Retail also passed the 113746 target test and `blizzard_game_tooltip_loads::original_talent_hover_uses_each_trait_description` for Vision of Sanctity and Ardent Defender. The talent hover does not isolate the direct `GetTraitEntry` return or prove rank-specific native text.
- `tests/tooltip_spell_r81.rs`: original Blizzard setters and direct data consumers.
- `tests/tooltip_spell_cooldown_lines.rs`: cast, cooldown and charge rows on all clients; unit tests in `cooldown_text.rs`.
- `tests/tooltip_item_spell.rs`: host-supplied presentation, colors and omission.
- `src/c_api/spell_tooltip_cost_tests.rs`: cost eligibility.
- `crates/sim-base/src/spell_amounts/talent_points/tests.rs`, `crates/sim-combat/src/spell_description_resolver/talent_tests.rs`: the curves and the texts by rank.
- `tests/trait_entry_tooltip.rs`: the data and the description of a trait; `tests/ui_fix_73.rs`: the hover of a talent button with its next rank.

## Known gaps (current cycle)

Not modelled in the cast and cooldown rows:

- The text of an empowered spell, and of a time that changes with the level or is negative with a minimum of 0 or more. These spells have no cast row.
- UNKNOWN: the left text on Mists when only the cast text is hidden. The simulator has no row then.
- UNKNOWN: the amount that the client shows for 384376 (Retail and PTR). The base value of its first effect is 0 in the table, so the text says "by 0%". No special case.
- Spells with a weekly limit; the green colour of a changed cooldown; haste on a cooldown.
- An `enchant:` link has no recharge row on Retail; here it can have one.

R81 cycle, VERIFIED simulator proof: five original-consumer tests reject the base; Retail passes 2263 library and 641 tooltip integration cases, PTR passes 81 touched integration and 10 library cases, and Forever passes 23 available touched integration and 10 library cases. Final builds have zero compiler warnings. Native evidence limits remain below. Full logs and the exact-name profile manifest are in `/home/osso/.local/state/wow-ui-sim/handoff/tooltip-spell-r81/REPORT.md`.

## Out of scope

UNKNOWN resource formulas, cast/live modifiers, requirements, reward-path gates, exact later-row order and evaluated description templates. No 70448 DB2 mappings are introduced. Existing description behavior is unchanged by instruction. Full Azerite helper gates remain host-supplied.

Evidence: `/home/osso/.local/state/wow-ui-sim/handoff/pr46-49-decomp-answers.md`, section R81, Q1–Q4. The selected Retail runtime cache stays at 70575; evidence for 70688 does not certify its serialized output.
