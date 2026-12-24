Tooltip lane 320: the Pet Journal unlock hovers and the by-ID
achievement getter on Retail. The locked loadout plates show their
unlock requirement only when the producer state exists: the original
`PetJournal_UpdatePetLoadOut`
(`Blizzard_Collections/Shared/Blizzard_PetCollection.lua:565-573`)
stamps `requirement.achievementID`/`spellID` only when
`GetAchievementLink(id)` / `C_Spell.GetSpellLink(id)` is non-nil, and
`PetJournalRequirement_ShowRequirementToolTip` (`:750-758`) calls
`GameTooltip:SetAchievementByID` / `SetSpellByID`. See
[tooltip-hyperlink.md](tooltip-hyperlink.md) and
[tooltip-spell-mount-identifiers.md](tooltip-spell-mount-identifiers.md)
for the shared payload and strict-identifier contracts.

## What it must do

- [x] Retail `C_PetJournal.GetLoadout` reports slots locked until the
  player knows spell 119467 (slot 1) or has earned achievements 7433
  (slot 2) / 6566 (slot 3); the loadout plate requirement frames are
  shown for locked slots. INFERRED (tooltip-320b):
  `SetPetLoadOutInfo` into a locked slot is rejected, because the
  pinned consumer only shows a plate `setButton` for unlocked slots
  (`Blizzard_PetCollection.lua:1057-1065`) and clears `petID` in the
  locked branch (`:546-577`); assigning anyway would leave the getter
  reporting a pet in a locked slot the plate hides.
- [x] Retail achievements 7433 ("Newbie") and 6566 ("Just a Pup")
  exist in the summary catalog with the pinned DB2 names and
  descriptions, so `GetAchievementLink` returns a link for them.
- [x] Retail spell 119467 ("Battle Pet Training") resolves through
  `C_Spell.GetSpellLink`, so slot 1 stamps its requirement.
- [x] Hovering the Pet2 requirement shows a GameTooltip titled
  "Newbie" containing the description "Raise a pet to level 3.".
- [x] Hovering the Pet1 requirement shows a GameTooltip titled
  "Battle Pet Training".
- [x] INFERRED (native): `C_TooltipInfo.GetAchievementByID(id)`
  publishes the type-12 Achievement payload shared with the
  achievement hyperlink route (title, blank separator, in-progress
  or completion status row, blank separator, description last with
  `wrapText`), with `id` set. An unearned id carries
  `completed=false`, matching the hyperlink payload.
- [x] `GetAchievementByID` accepts only pure ASCII-digit string ids
  on Retail, PTR and Mists (no trim, no sign); padded/signed strings keep
  the strict error (tooltip-320b).
- [x] `GetAchievementByID` for an unknown id returns nil.
- [x] The strict identifier policy is unchanged: unseeded numeric
  strings (e.g. `'458'`) remain misses in the spell/mount getters;
  only the identity alias `"119467" -> 119467` is seeded, on Retail
  only, because the Pet Journal consumer stores the spell id as a
  digit string (`Blizzard_PetCollection.lua:8`).
- [x] The `"119467"` alias seed is Retail-only, and the Pet Journal lock
  producer is Retail-only in `get_loadout`. The by-ID achievement payload
  and its digit-string parse also serve other profiles (tooltip-326.md,
  [classic-tooltip-setters.md](classic-tooltip-setters.md)).

## How it works

- [tooltip-hyperlink.md](tooltip-hyperlink.md) — achievement hyperlink
  payload composition reused by the by-ID getter.
- [tooltip-spell-mount-identifiers.md](tooltip-spell-mount-identifiers.md)
  — strict identifier semantics and the seeded-alias exception.

## Implementation inventory

- `src/c_api/c_pet_journal/mutations.rs` — loadout lock producer
  (slot 1: spell 119467 known; slots 2/3: achievements 7433/6566 earned)
  and the locked-slot assignment rejection in `set_loadout`.
- `src/c_api/c_tooltip_info_hyperlink/catalog.rs` —
  `tooltip_for_achievement_id` / `local_player_achievement_link` build
  the by-ID achievement payload from the local player's earned state.
- `src/lua_api/globals/missing_surface/tooltip_info/probes.rs` —
  `c_tooltip_get_achievement_by_id` (type-12 payload or nil;
  digit-string ids parsed on Retail, PTR and Mists).
- `src/lua_api/state.rs` — Retail-only `"119467"` spell-id identity
  alias seeded in `seed_default_game_state`.
- `src/spell_lookup.rs` — Retail supplemental row for spell 119467.
- `tools/gen_achievement_summary.py` +
  `crates/sim-data-profile/data/achievement_summary_retail.rs` —
  achievements 6566/7433 added from pinned DB2
  `retail-12.1.5.70688/Achievement.csv`.

## Tests asserting this spec

- `tests/tooltip_320_pet_journal.rs` — the three lane tests above
  (Retail-only; drive the pinned Collections panel opener and the
  requirement `OnEnter`).
- `tests/c_collection_api.rs::test_pet_journal_empty_loadout_slot_has_nil_pet_id`
  — updated expectation: a fresh environment has not learned spell
  119467, so the empty loadout slot reports locked.
- Related suites: `tooltip_hyperlink_r82::*`,
  `tooltip_spell_mount_identifiers::*`, `secret_spell_link::*`,
  `secret_spell_tooltip::*`, `achievements_api::*`, `pdeid_specialbar::*`,
  `aura_spell_identifier::*`, `mount_spell_identifier::*`.

## Known gaps (current cycle)

- [ ] Native digit-string acceptance for `GetAchievementByID` is
  UNKNOWN; the clean-room session had not replied when this lane
  closed. Retail acceptance is gated to pure ASCII-digit strings
  only (no trim, no sign); every other string keeps the strict error.
- [ ] Native `GetAchievementByID` line shape is INFERRED from the
  hyperlink route (VERIFIED in-simulator); no native capture exists.

## Out of scope

- Parked candidate, not pursued in this lane:
  `C_TooltipInfo.GetSpellBookItem` ignores the spell bank
  (`c_tooltip_get_spell_book_item` in `probes.rs`; consumer
  `Blizzard_PlayerSpells/SpellBook/Blizzard_SpellBookItem.lua:507`
  passes `self.spellBank`). INFERRED/unfixed to stay within 2–3 defects.
- Mount Journal drag-button hovers were probed at base and already
  render correctly for all seeded mounts; no change.
- PTR/Forever/Mists/Wrath achievement/spell behavior is unchanged by
  design (Retail gates above); only compile/behavior-preservation
  checks cover those profiles.
