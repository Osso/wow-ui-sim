# Professions

## SetSpellFocusNearby

`A_Admin.SetSpellFocusNearby(name, near)` tells whether the character is near a spell focus such as `"Anvil"`. The default is near.

## OpenTradeSkillFrom

`A_Admin.OpenTradeSkillFrom(skillLineID, source, ownerName)` opens the profession window with the recipes of a source: `"player"`, `"guild"`, `"guildMember"`, `"linked"` or `"runeforging"`. `ownerName` is the owner of a linked profession. It returns whether a window opened.

See [the spec](../specs/recipe-requirements.md).
