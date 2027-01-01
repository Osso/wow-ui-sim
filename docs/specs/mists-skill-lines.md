# Skill lines on Mists

Mists has the skill functions of the older clients (`GetNumSkillLines`, `GetSkillLineInfo`, `GetSelectedSkill`; VERIFIED, global list of the client), but no window for them. Their native values are UNKNOWN; the simulator uses the skill list of Wrath and the Vanilla clients.

## What it must do

- [ ] The list has the header "Professions" and the professions of the character. The rank and the maximum are the ones of the profession. INFERRED: no weapon and no defense skills, because Mists removed them.
- [ ] A collapsed header hides its rows; a hidden row is not selected.
- [ ] A bare session has no skill: the count and the selection are 0.

## Implementation inventory

- `src/lua_api/globals/real/legacy_skills.rs`: the list and its functions.
- `crates/sim-base/src/lua_api/state/shipped_scenario/skills.rs`: the rows of the shipped character.

## Tests asserting this spec

- `tests/mists_compat_bootstrap.rs::the_skill_list_has_the_professions_of_the_shipped_character`
- `tests/talent_spec_probes.rs::a_bare_session_has_no_skill_line`
