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
