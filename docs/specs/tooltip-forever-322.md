# Tooltip lane 322 — Forever 1.60.1.70707

Base `origin/master` `1e8e4b6383`. The spellbook pet-bank defect is
fixed below. The quest-currency defect has no acceptable fix in this
lane and remains an open gap. No getter is added or removed;
API-surface audits pass unchanged on Retail and Forever.

## Defect 1 — spellbook pet bank published the player spell (wrong lines)

- VERIFIED (Forever cache): the spellbook hover passes its bank to the
  tooltip accessor — `Blizzard_SpellBookItem.lua:489`
  `tooltip:SetSpellBookItem(self.slotIndex, self.spellBank)`, with
  `self.spellBank == Enum.SpellBookSpellBank.Pet` for pet rows
  (`Blizzard_SpellBookItem.lua:69,580-587`).
- VERIFIED (base): `C_TooltipInfo.GetSpellBookItem` read only argument 1
  and always resolved `spellbook_data::player_slot`, so a pet-bank hover
  published the player spell at the same slot index. The Forever
  documentation declares the bank argument
  (`TooltipInfoDocumentation.lua:1028-1042`, `spellBookItemSpellBank`
  non-nilable).
- Root cause at that time: the simulator modelled only the ordered player
  bank; the pet spells were an unordered set with no slot order, and sister
  getters (`resolve_player_spellbook_entry`,
  `profession_spell_selection::selected_numeric_slot`) already refuse
  to reinterpret player rows as pet rows. A pet-bank tooltip getter
  therefore has no honest player row to publish.
- Fix: `c_tooltip_get_spell_book_item` reads the optional bank
  argument as either the numeric `Enum.SpellBookSpellBank` (Player=0,
  Pet=1) or the legacy Classic string tokens (`BOOKTYPE_SPELL`/`"spell"`,
  `BOOKTYPE_PET`/`"pet"`, `Classic/SpellBookFrame.lua:6-8,223`, passed
  via `SpellBookFrame.bookType`). The player bank and the omitted-bank
  call publish the player spell exactly as base on every profile;
  the pet bank (numeric 1 or `"pet"`) publishes the spell in that row of
  the [pet spellbook](pet-spell-book.md), and the existing empty spell
  tooltip for a row that is not there.
- UNKNOWN (native): the exact pet-bank payload when a pet spellbook row
  exists. No ordered pet-bank model exists to publish from, and falling
  back to the player row is wrong lines. No pet-slot model is added in
  this lane; the gap is recorded here for a future lane.
- Consumer proof: `tooltip_forever322_consumers::forever_spellbook_pet_bank_publish_no_player_spell`
  drives `GameTooltip:SetSpellBookItem` (accessor from
  `TooltipDataHandler.lua`) with both banks at slots 1 and 2 on
  Forever/Retail.
  `tooltip_forever322_consumers::mists_classic_spellbook_string_spell_token_publishes_player_spell`
  drives the same accessor on Mists with the Classic string tokens and
  asserts the `"spell"` hover equals the numeric player hover.

## Defect 2 — quest-log currency hover (open gap, no fix in this lane)

- VERIFIED (Forever cache): the quest-info reward hover calls
  `GameTooltip:SetQuestLogCurrency(self.type, self:GetID())` with no
  quest ID (`Blizzard_UIPanels_Game/Mainline/QuestInfo.lua:1293`;
  Vanilla flavor `Vanilla/QuestInfo.lua:992`). The getter's documented
  shape is `(type, currencyIndex [, questID])`
  (`TooltipInfoDocumentation.lua:780-795`).
- VERIFIED (base): `get_quest_log_currency` resolved the selected
  quest but read only the host-supplied
  `quest_currency_tooltip_results` map. A quest whose rewards live in
  its `QuestLogEntry` (the state every other quest surface reads)
  published zero values, so the original hover hid the tooltip.
- Rejected fix (review 322b): a host-map-then-entry dual-source
  fallback in `find_quest_currency_source` was removed. It produces a
  wrong currency on Retail mixed-choice slots (item+A+B → hovering B
  returns A) because the entry's reward/choice records are a different
  source than the tooltip's selected row. The getter is byte-identical
  to base `1e8e4b6383` again.
- Open gap: a single-source projection is needed — the tooltip getter
  must read the one authoritative reward/choice row for the selected
  quest, consistent with
  [quest-reward-currency-panel.md](quest-reward-currency-panel.md)
  (shared `C_QuestLog`/`C_QuestInfoSystem` projection, no second
  store). No test in this lane claims the entry-backed hover; the
  former entry-fallback test was removed.

## Rejected candidate (no defect)

- Party aura-instance hovers (`PartyMemberFrame.lua:202`) were probed
  first: the player-only indexed-aura probe is shadowed by the newer
  aura-instance module, and party buff/debuff instance hovers already
  publish correctly on Forever. No change was made for that path.

## Verification (322b)

- Head, executed/skipped counts, stock and warning evidence are in the
  handoff summary for this lane; skipped selectors are not passes.
- Clean-room session `623b7b8c-…` was asked non-blocking and had not
  replied at lane end; native pet-bank payload remains UNKNOWN above.
