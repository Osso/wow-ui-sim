# Forever Skills and Titles host inputs (ui64)

## Goal

Two original Forever panels could not display supplied host data because
the simulator exposed no host setter for the underlying skill-line and
title state:

1. **Skills pane** — `SkillsFrame.lua` (Blizzard_UIPanels_Game/Camelot)
   lists rows from `C_SkillInfo.GetNumSkillLines()` /
   `GetSkillLineInfo(index)` and renders rank/detail from the projected
   `SkillLineAttributes`. The simulator seeded only profession lines, so
   ordinary weapon/armor skill lines (e.g. Swords, Bows) had no way to
   reach the panel.
2. **Titles pane** — `PaperDollFrame.lua` builds the titles list from
   `GetNumTitles()` / `IsTitleKnown(i)` / `GetTitleName(i)` /
   `GetCurrentTitle()` and refreshes on `KNOWN_TITLES_UPDATE` or
   `UNIT_NAME_UPDATE("player")`. The simulator seeded a fixed title list
   with no host setter, so supplied titles could not populate the pane.

## What it must do

- [x] `A_Admin.SetSkillLines(rows)` (PTR and Forever) replaces the supplied
  skill lines in `SkillInfoState.lines`. Each row is a
  `SkillLineAttributes` table (`skillID`, `name`, … per
  SkillInfoDocumentation.lua); `skillID` and `name` are required, other
  numeric/boolean fields default to 0/false, `description` defaults to
  empty, numeric fields must be finite integers in
  [-2147483648, 2147483647], text fields must be valid UTF-8, and invalid
  fields raise `A_Admin.SetSkillLines: invalid <field>`. Supplied rows
  precede seeded profession rows and override a profession with the same
  ID in the `C_SkillInfo` projection only. Fires `SKILL_LINES_CHANGED`.
  A supplied skill override applies only to `C_SkillInfo`;
  `GetProfessionInfo` and the trade-skill catalog
  (`C_TradeSkillUI.GetProfessionInfoBySkillLineID`) keep their seeded
  profession values. An override without `isAbandonable` makes the row
  non-abandonable.
- [x] `A_Admin.SetPlayerTitles(names)` (Forever only) replaces
  `SimState.titles` with the supplied array of strings (1-based index
  `i` is known title `names[i-1]`). Every name must be non-empty valid
  UTF-8; an empty name raises
  `A_Admin.SetPlayerTitles: empty title name`, an invalid-UTF-8 name
  raises `A_Admin.SetPlayerTitles: invalid UTF-8 title name`, and a
  rejected call leaves the previous titles unchanged. Resets
  `current_title` to -1, and fires `KNOWN_TITLES_UPDATE("player")`
  (UnitDocumentation.lua:3642–3649 declares a non-nil `unitTarget`) and
  `UNIT_NAME_UPDATE("player")` so the Titles pane refreshes. Both
  setters are documented in `docs/admin-api/player-identity.md` and
  listed in `docs/admin-api/README.md`.

## Tests asserting this spec

- `tests/forever_ui64.rs` —
  `supplied_swords_skill_shows_rank_and_detail`,
  `supplied_bows_skill_shows_rank_and_detail`,
  `supplied_titles_populate_titles_pane`,
  `supplied_titles_second_set_replaces_first`. RED on clean base
  `8268fa9363`: setters nil (`attempt to call field 'SetSkillLines' (a
  nil value)`, 64 passed / 4 failed). GREEN at `8358363e2a`: all 4 pass,
  Forever API audit passes, stock `[]`; Retail 104/104 and PTR 18/18
  affected selectors pass; Mists and Wrath slot builds succeed.

## Implementation inventory

- `src/c_api/c_skill_info.rs` — `register_admin` / `read_skill_row`
  validating `SkillLineAttributes` rows into `SkillLine`.
- `crates/sim-social/src/lua_api/globals/social_probes.rs` — `register_titles_admin`,
  `set_player_titles`, `read_title_names` (Forever-gated).
- `src/lua_api/globals/admin.rs` — registered in the Forever
  supplied-queries chain.

## Out of scope

- No Retail/PTR behavior change: both setters are Forever-gated.
- Seed defaults are unchanged; no fabricated skill lines or titles are
  added when the host supplies none.
