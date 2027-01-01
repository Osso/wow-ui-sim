# Spell book verbs of Mists, Era and Anniversary

A drag or a shift-click in the original spell book of these clients acts on the spell of the button.

## What it must do

- **VERIFIED (vendor UI):** `Classic/SpellBookFrame.lua` calls `PickupSpellBookItem(slot, bookType)` on drag, and `GetSpellTradeSkillLink(slot, bookType)` then `GetSpellLink(slot, bookType)` on a chat-link click. The slot is a slot of the legacy book or of the pet book.
- **VERIFIED (wowless `apis.yaml`):** `wow_classic`, `wow_classic_era` and `wow_anniversary` publish the three globals.
- `GetSpellLink(spellID)` still returns the link of the spell.
- **VERIFIED (clean-room 670, Mists 5.5.4.70631):** `GetCurrentLevelFeatures(level)` returns the spell IDs of the General tab that the player learns at exactly this level, `GetCurrentLevelSpells(level)` those of the other tabs: separate numbers in book order, no value without a match. A wrong argument of either gives `Usage: GetCurrentLevelSpells(level)`. INFERRED for Era and Anniversary. The banner of a new level (`Blizzard_LevelUpDisplay`, Mists) lists both. No simulator action fires `PLAYER_LEVEL_UP`; `A_Admin.FireEvent` does.
- **INFERRED (simulator):** `GetSpellTradeSkillLink` returns a supplied link and the spell ID, else two nils. A pet spell is held on the cursor as a spell. A pet command slot holds no spell.

## Implementation inventory

- `crates/sim-combat/src/lua_api/globals/real/legacy_spell_book_verbs.rs` — the globals.
- `src/c_api/c_spell_book.rs` — `place_spell_on_cursor`.

## Tests asserting this spec

- `tests/legacy_spell_book_verbs.rs` — drag and chat-link click in the original frame.
- `tests/classic_pet_spell_book.rs` — drag of a pet spell.
- `tests/mists_windows.rs` — the banner of a new level.

## Out of scope

- **UNKNOWN:** the cursor type that the client reports for a pet spell, and native trade skill link data.
- `GetSpellLink` by spell name. Wrath has its own globals.
