# Spell school names

## What it must do

- [ ] `C_Spell.GetSchoolString(schoolMask)` gives the global string of the school or of the combination of schools, for example Frostfire for fire and frost. VERIFIED: the masks and names are the table of the stock Wrath combat log. INFERRED: `STRING_SCHOOL_COSMIC` for mask 106, and `STRING_SCHOOL_UNKNOWN` for a combination without a name.

## Implementation inventory

- `src/c_api/c_spell.rs`: `school_string_name`

## Tests asserting this spec

- `tests/spell_api.rs`: `test_spell_get_school_string`
