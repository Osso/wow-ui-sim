# Forever visible UI audit 19 consumer contracts

## Guild information and custom channel ownership

- VERIFIED: Forever 70707 `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:1098–1100` calls `GuildInfo` and lines 973–991 call `DisplayChannelOwner`. Neither legacy global is declared in the generated API files.
- VERIFIED (Retail 70688, R88h175 §5): the guild report emits the guild name and then the creation date and player/account counts; it emits neither line without a resolved guild.
- INFERRED (Forever): share the Retail report model; when supplied, use the creation date and counts without inventing missing observations. Report the selected custom channel's existing owner with the localized owner notice. Native Forever formatting and delivery are UNKNOWN.

## Session logging commands

- VERIFIED: Forever 70707 `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:845–865` uses `LoggingChat` and `LoggingCombat` to toggle independent states and print the associated localized messages. Neither legacy global is declared in the generated API files.
- INFERRED: reads without arguments return current state; writes return the resulting state. Both toggles start off, and changing one does not change the other. Native filesystem behavior is UNKNOWN; no files are written by this model.
