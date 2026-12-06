# Spell tooltip composition

The shared spell tooltip producer uses R81 Retail 12.1.5.70688 evidence for its outer composition. Its source is `src/lua_api/globals/missing_surface/tooltip_info/spell.rs`. [Tooltip data](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation) describes the host-input boundary. This is not a claim of native parity for other builds.

## What it must do

- [x] Retail Mastery row hover resolves Fire Mage (12846, Mastery: Ignite) and Marksmanship Hunter (193468, Mastery: Sniper Training) through the shared spell tooltip producer. VERIFIED identities, icon, school and Attributes_9: `data/db2/retail-12.1.5.70783/{ChrSpecialization,SpellName,SpellMisc-class-spellbook-subset}.csv`. The original Mainline paper doll appends these spell records before the rating line (`PaperDollFrame.lua:1186–1213`). Native description and targeting remain UNKNOWN; missing fields use the existing catalog conventions.

- [x] Resolve the Retail action-button descriptions for Disintegrate, Fiery Brand, Echo and Frost Strike using the 70783 effect, duration and variable rows listed in R88h154. Disintegrate uses periodic total; Echo evaluates `$ceil`; Fiery Brand reads its two separate effect slots; Frost Strike selects one weapon branch and expands the variables from `SpellDescriptionVariables` row 609. The off-hand predicate, preview formulas and rounding are INFERRED; these are not measured native per-character amounts. The original action-button test covers both weapon states.

- [x] INFERRED (simulator catalog): `C_Spell.GetSpellLink` and the shared spell tooltip source recognize the same supplemental spell records as the guild perk identity getter. Retail GuildPerks.lua:41–46 uses the link on hover; the supplied Hasty Hearth and Mount Up rows must display their own tooltip titles. Native perk descriptions and exact effect amounts remain UNKNOWN. VERIFIED declarations: pinned Retail `Blizzard_APIDocumentationGenerated/SpellDocumentation.lua:408`, Forever `SpellDocumentation.lua:449`, and both `TooltipInfoDocumentation.lua:1045`.
- [x] VERIFIED R81 Q1: GetSpellByID resolves an effective spell with override resolution enabled. A spell hyperlink keeps the parsed ID and passes a link context without suppressing cost or range.
- [x] VERIFIED R81 Q1: ordinary detail rows follow replacement, Azerite annotation, cost/range, cast/recast order. Replacement requires a nonzero override, a resolved name and no suppression; it is left-only, type 0, normal color, without wrapText.
- [x] VERIFIED R81 Q1/Q2: cost/range rows are highlighted type 0; first range may share cost's right side, remaining ranges go left. Empty buffers add nothing.
- [x] VERIFIED R81 Q3: apply the supplied mode, native SpellMisc attribute-group masks, alternate-header and first-effect skip conditions. Existing attributes_9 catalog provenance remains separate from R81's verified native mask.
- [x] VERIFIED R81 Q2: positive final cast milliseconds select SPELL_CAST_TIME_SEC below 60000 and SPELL_CAST_TIME_MIN otherwise, formatted through the Blizzard global. Nonpositive or absent results do not imply Instant.
- [x] UNKNOWN helpers use neutral host inputs: final cost, range, alternate/recast/cooldown text and final cast milliseconds. An absent input omits its row. Aura remaining text is also already formatted and host-supplied by aura instance ID.
- [x] The unsupported fixed slot-to-key binding line is absent.

- [ ] INFERRED: `GetTraitEntry(entryID, rank)` resolves the supplied entry to its trait definition spell instead of a fixed spell, and the original talent hover displays the resolved description (`TooltipInfoDocumentation.lua:1164` in Retail and Forever). Native rank-specific line formatting is UNKNOWN.

## How it works

- [Tooltip data](../wiki/systems/lua-api.md#tooltip-data-and-merchant-cursor-presentation)

## Implementation inventory

- `src/c_api/spell_tooltip.rs`: explicit host helper results and verified native masks.
- `src/c_api/spell_tooltip_cost.rs`: resource display eligibility and host text.
- `src/lua_api/globals/missing_surface/tooltip_info/spell.rs`: shared rows and aura presentation.
- `src/c_api/c_tooltip_info_spell_mount.rs`: direct spell options and unchanged secret-input policy.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs`: generic option routing and action lookup.

## Tests asserting this spec

- `tests/tooltip_spell_r81.rs`: original Blizzard setters and direct data consumers.
- `tests/tooltip_item_spell.rs`: host-supplied presentation, colors and omission.
- `src/c_api/spell_tooltip_cost_tests.rs`: cost eligibility.

## Known gaps (current cycle)

None. VERIFIED simulator proof: five original-consumer tests reject the base; Retail passes 2263 library and 641 tooltip integration cases, PTR passes 81 touched integration and 10 library cases, and Forever passes 23 available touched integration and 10 library cases. Final builds have zero compiler warnings. Native evidence limits remain below. Full logs and the exact-name profile manifest are in `/home/osso/.local/state/wow-ui-sim/handoff/tooltip-spell-r81/REPORT.md`.

## Out of scope

UNKNOWN resource formulas, cast/live modifiers, aura remaining-time calculation, charge/cooldown predicates, requirements, reward-path gates, exact later-row order and evaluated description templates. No 70448 DB2 mappings are introduced. Existing description behavior is unchanged by instruction. Full Azerite helper gates remain host-supplied.

Evidence: `/home/osso/.local/state/wow-ui-sim/handoff/pr46-49-decomp-answers.md`, section R81, Q1–Q4. The selected Retail runtime cache stays at 70575; evidence for 70688 does not certify its serialized output.
