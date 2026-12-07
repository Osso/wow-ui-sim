# Retained chat line text

VERIFIED: Retail and Forever `Blizzard_APIDocumentationGenerated/ChatInfoDocumentation.lua:178–191` declare `GetChatLineText(chatLine)` returning text. Retail `Blizzard_UIPanels_Game_Mainline.toc:56` selects `Shared/ItemRefHandlersShared.lua:229–250`, which restores text in the whisper editor.

INFERRED: `A_Admin.SetRetainedChatLineText(id, text)` retains an original line by positive ID; the getter returns its supplied text. Removing retention removes text. An absent record returns nil, preserving the prior simulator miss behavior. UNKNOWN: native miss result, retention limits, and censorship lifecycle.

## What it must do

- [ ] INFERRED: A supplied retained line is restored through the original chat rewrite link; evicting it removes its text.

## Implementation inventory

- `src/c_api/retained_chat_lines.rs` — retained-line query and host input.

## Tests asserting this spec

- tests/social_restriction_consumers.rs — `original_chat_rewrite_restores_retained_text`.

## Known gaps

- [ ] UNKNOWN: Native invalid/missing input and censorship lifecycle.

## Original chat-link responses

VERIFIED: Retail and Forever `Blizzard_APIDocumentationGenerated/ChatInfoDocumentation.lua:40–47,554–561,590–597` declare numeric inputs and no return values. Retail `Blizzard_UIPanels_Game_Mainline.toc:5–6,56` and Forever `Blizzard_UIPanels_Game.toc:148` select `Shared/ItemRefHandlersShared.lua`. Its handlers at lines 185–224, 226–249 and 251–276 call the reveal, drop and confirm functions respectively.

- INFERRED: Revealing a supplied censored line clears its censorship flag. The original text, if retained, remains available to the original consumer. Other lines are unchanged.
- INFERRED: A held confirmation ID accepts one local response: drop on rewrite, or confirm on send. Unknown and already-resolved IDs do not change any response. This neither simulates server moderation nor delivers chat.
- `A_Admin.SetCautionaryChatMessagePending(id)` supplies or resets one held confirmation. `A_Admin.GetCautionaryChatMessageResponse(id)` returns `true, nil` while pending, `false, false` after drop, `false, true` after confirm, and `false, nil` for an unknown ID.
- UNKNOWN: Native validation, retention, duplicate confirmation behavior, secret-argument enforcement, and remote result events.

Three exact `social_restriction_consumers::original_chat_*` selectors activate the original link handlers and check that the transition changes only the selected ID, for two distinct IDs per handler.
