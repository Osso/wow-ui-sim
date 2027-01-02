Retail talent rank previews, Dungeon Finder proposal encounters, Guild Benefits descriptions, and Calendar invite sorting must remain driven by simulator state rather than changes to Blizzard UI Lua or XML. Native evidence: R88h254, Retail 12.1.5.70688 enUS.

## What it must do

- [ ] INFERRED: a purchased rank is not an increased rank; a partially purchased single-entry talent publishes distinct current and next rank selectors, and a fully purchased talent has no next rank. Supplied `(entry ID, rank)` descriptions reach the original hover. Native exact rank snapshots and tooltip text are UNKNOWN.
- [ ] VERIFIED native contract: normal dungeon IDs 2604 (Ara-Kara) and 2693 (Stonevault); 1201 and 1204 are other dungeon identities. An observed proposal's count and completed count agree with its ordered eligible encounter rows; a selected row returns `(name, nil, killed, false)`. An exhausted row returns four nils. Absent/unresolved proposal query returns no values.
- [ ] INFERRED: the default local proposal uses the stored DungeonEncounter order and no completed bosses for these two specific dungeons. Supplied eligible rows and completion override those local observations. Real live selection and completion are UNKNOWN.
- [ ] INFERRED: the host may supply final spell descriptions independent of spell names/icons. `C_Spell.GetSpellDescription` and hyperlink tooltips read the same supplied description. Exact base texts for guild perks 83944 and 83958 are UNKNOWN; their catalog membership is VERIFIED.
- [ ] VERIFIED: calendar `EventSortInvites(criterion, true)` toggles that criterion's direction bit; false preserves it. A change of criterion clears the other bits. INFERRED local ordering retains the selected invite ID.

## How it works

- [Calendar invite actions](calendar-invite-actions.md)

## Implementation inventory

- `src/lua_api/globals/missing_surface/traits.rs`: rank and entry projection.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs`, `trait_entry.rs`: rank-specific trait tooltip projection.
- `src/spell_description_resolver.rs`: supplied text for spell queries and hyperlink consumers.
- `data/blizzard/db2/retail-12.1.5.70688/LfgProposalEncounter-subset.json`: R88h254 verified normal LFG identities and stored DungeonEncounter order; no live proposal flags. PTR (12.1.7.70493) reads the same rows; they are equal there.
- `crates/sim-base/src/c_api/lfg_proposal_catalog.rs` and `crates/sim-social/src/lua_api/globals/battlefield_lfg_probes/queue.rs`: distinct catalog/active proposal records and tuple projections.
- `src/c_api/c_calendar/invite_actions.rs`: invitation direction and sorting.

## Tests asserting this spec

- `tests/ui_fix_73.rs`, `tests/fixtures/ui_fix_73/`: each of two distinct selected original consumers per defect.

## Sources

VERIFIED pinned runtime files: `Blizzard_PlayerSpells/Blizzard_PlayerSpells.toc:2–3,13`, `Blizzard_SharedTalentUI/Blizzard_SharedTalentUI.toc:12–13,20–21`, `Blizzard_TalentDisplay.lua:318–371`, `Blizzard_ClassTalentButtonTemplates.lua:222–225`; declarations `SharedTraitsDocumentation.lua:323,1008–1029` and `TooltipInfoDocumentation.lua:1164`. `Blizzard_GroupFinder/Blizzard_GroupFinder_Mainline.toc:6–7,12–13`, `Mainline/LFGFrame.xml:595–618`, `Shared/LFGFrame.lua:969–1001` (legacy proposal getters absent by name in generated documentation). `Blizzard_Communities/Blizzard_Communities_Mainline.toc:5,27,34`, `GuildPerks.xml:3–4,108–110`, `GuildPerks.lua:4–9,41–46,60–66`; declarations `SpellDocumentation.lua:408`, `TooltipInfoDocumentation.lua:337`. `Blizzard_Calendar/Blizzard_Calendar.toc:2,6–9`, `Mainline/Blizzard_CalendarTemplates.xml:250,271–280,299`, `Mainline/Blizzard_Calendar.lua:2684–2686`; `CalendarDocumentation.lua:511–519`.

## Known gaps (current cycle)

- [ ] Exact tooltip text for both guild perks and both talent ranks; no historical or guessed text is presented as native.
- [ ] Native proposal eligibility masks and special count branches, zero-selector encounter tuple and live server observation.
- [ ] Native calendar tie/order semantics and item-supplied increased talent ranks.

## Out of scope

Generic spell numeric token repair; background queue-list refresh; live guild entitlement; other profile-specific catalog changes.
