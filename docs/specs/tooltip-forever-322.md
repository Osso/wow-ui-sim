# Tooltip lane 322 — Forever 1.60.1.70707

Two Forever consumer defects fixed. Base `origin/master` `1e8e4b6383`;
code head `63f51b7a2d` (this spec landed in the following commits).
No getter is added or removed; API-surface audits pass unchanged on
Retail and Forever.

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
- Root cause: the simulator models only the ordered player bank;
  `pet_spells` is an unordered set with no slot order, and sister
  getters (`resolve_player_spellbook_entry`,
  `profession_spell_selection::selected_numeric_slot`) already refuse
  to reinterpret player rows as pet rows. A pet-bank tooltip getter
  therefore has no honest player row to publish.
- Fix: `c_tooltip_get_spell_book_item` reads the optional bank
  argument; bank `1` (Pet) publishes the existing empty spell tooltip
  instead of the player spell. Player-bank and omitted-bank behavior
  is unchanged. UNKNOWN (native): the exact pet-bank payload when a
  pet spellbook row exists; no ordered pet-bank model exists to
  publish from, and falling back to the player row is wrong lines.
- Consumer proof: `tooltip_forever322_consumers::forever_spellbook_pet_bank_publish_no_player_spell`
  drives `GameTooltip:SetSpellBookItem` (accessor from
  `TooltipDataHandler.lua`) with both banks at slots 1 and 2.

## Defect 2 — quest-log currency hover published nothing (missing lines)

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
- Root cause: the tooltip getter ignored the entry-backed reward
  records that `C_QuestLog.GetQuestRewardCurrencies` and the indexed
  currency reader already publish from (`currency_rewards` and
  `currency_reward_choices` in `QuestLogState`).
- Fix: `find_quest_currency_source` keeps the host map first, then
  falls back to the entry's reward/choice record for the resolved
  quest and selector. Host-map rows keep precedence, so existing
  Retail/PTR/Forever supplied-row contracts are unchanged; amounts
  still pass through the existing `normalize_amount` scaling.
- Consumer proof:
  `tooltip_forever322_consumers::forever_quest_log_currency_hover_reads_entry_rewards`
  opens the original reward button (`SmallQuestRewardItemButtonTemplate`,
  `QuestInfo.lua:1276` mixin) with `QuestInfoFrame.questLog = true` and
  entry-only currency rows, for reward indexes 1-2 and choice index 1.

## Rejected candidate (no defect)

- Party aura-instance hovers (`PartyMemberFrame.lua:202`) were probed
  first: the player-only indexed-aura probe is shadowed by the newer
  aura-instance module, and party buff/debuff instance hovers already
  publish correctly on Forever. No change was made for that path.

## Verification (code head `63f51b7a2d`, slot 3)

- Forever: 145-case tooltip/security batch + stock = 146/146;
  `forever_documented_api_surface_matches_allowlist` passes.
- Retail: 147-case batch + 2 new selectors + stock = 150/150.
- Each run: `1 passed; 0 failed` with `--list` pre-check; stock `[]`;
  zero build warnings on every build.
- Mists and Wrath `cargo check --lib --tests`: success, 0 warnings.
- Clean-room session `623b7b8c-…` was asked non-blocking and had not
  replied at lane end; native pet-bank payload remains UNKNOWN above.
