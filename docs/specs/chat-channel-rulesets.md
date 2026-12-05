# Chat channel rulesets

VERIFIED: Retail and Forever `ChatInfoDocumentation.lua:86–114` declare separate local-index and server-ID getters; `ChatConstantsDocumentation.lua:21–36` defines their enum. Retail `Blizzard_ChatFrameBase.toc:33` selects `Mainline/ChatFrameUtilOverrides.lua:140–160`.

## What it must do

- [ ] INFERRED: A supplied channel ruleset is visible through the original newcomer-channel detection and joined-channel search. A missing observation returns `Enum.ChatChannelRuleset.None`.
- [ ] INFERRED: Local channel positions can change independently of server IDs; local lookup follows the joined channel name.

## Implementation inventory

- `src/c_api/c_chat_info/channel_observations.rs`: simulator-owned channel metadata.
- `tests/social_restriction_consumers.rs`: original consumer proof.

## Known gaps

- UNKNOWN: native discovery, ruleset changes, and invalid-selector behavior.
