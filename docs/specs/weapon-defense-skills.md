# Weapon and defense skills

The skill lines of the player and the unit queries that read them.

## Shipped skill list

SIMULATOR SCENARIO DATA. The ranks and the choice of lines are not native claims.

- [ ] A shipped Era or Anniversary session gives the player the header "Weapon Skills" and the lines Defense, Unarmed and the line of each weapon in the main hand, off hand and ranged slots. The default character has Defense, Two-Handed Maces and Unarmed.
- [ ] Each line has the rank and the maximum 5 x level and the modifier 0.
- [ ] The Skills tab shows these lines without a Lua error.
- [ ] The names and descriptions come from `data/db2/era-1.15.9.70003/SkillLine.csv`. VERIFIED: table rows of build 1.15.9.70003, see `skill-line-provenance.json`. Anniversary reads the Era table.

Wrath has its own list in the same session state ([Wrath character pane](wrath-character-stats.md)). Mists has no skill list.

## Known limits

- [ ] The ranks do not follow a later level change, as on Wrath.
- [ ] A later change of equipment adds no line.
- [ ] An environment that does not call `populate_shipped_scenario` has no lines.
- [ ] UNKNOWN: the lines and ranks of a native character. They are server data.

## Tests asserting this spec

- `tests/unit_attack_both_hands.rs`
