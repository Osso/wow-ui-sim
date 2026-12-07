# Retained chat lines

VERIFIED: Retail and Forever `ChatInfoDocumentation.lua:421–434` declares an optional numeric line ID and a Boolean validity result. Retail `Blizzard_UnitPopup.toc:9` selects `Mainline/UnitPopupUtils.lua:30–65`, which chooses a line-based player location only for a valid line.

## What it must do

- [ ] INFERRED: When a host observation retains a line ID, the original UnitPopup consumer chooses that line's player location.
- [ ] INFERRED: Removing a line observation makes the original consumer choose its next applicable location, such as the supplied GUID.

- [ ] **INFERRED (Retail):** `A_Admin.SetRetainedChatLineSender` stores line ID, sender GUID and name as one retained observation. `GetChatLineSenderGUID` and `GetChatLineSenderName` read the same stored sender. Both return secret strings during chat messaging lockdown. `ChatInfoDocumentation.lua:146–175` verifies the declared types and secrecy condition. Native missing-row behavior is UNKNOWN; the simulator returns nil if the sender was not supplied.

## Implementation inventory

- `src/c_api/retained_chat_lines.rs`: retained line membership and sender fields.
- `tests/social_restriction_consumers.rs`: original UnitPopup player-location selection proof.
- `tests/api_gaps_76.rs`: original censored-message report route.

## Known gaps

- UNKNOWN: Native history lifetime, automatic eviction, chat-line metadata and argument validation. Host observations do not authorize access to message contents.
