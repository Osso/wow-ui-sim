# Wrath Knowledge Base

The Help micro button of Wrath opens the Knowledge Base page of the help window. The articles come from a service of Blizzard, which the simulator does not have.

## What it must do

- [x] The button opens the window without a Lua error.
- [ ] `KBSetup_BeginLoading`, `KBQuery_BeginLoading` and `KBArticle_BeginLoading` end with `KNOWLEDGE_BASE_SETUP_LOAD_FAILURE`, `KNOWLEDGE_BASE_QUERY_LOAD_FAILURE` and `KNOWLEDGE_BASE_ARTICLE_LOAD_FAILURE` after the call. INFERRED: a client without the service gets the failure event; the stock window has the text `KBASE_ERROR_LOAD_FAILURE` for it (VERIFIED, `KnowledgeBaseFrame.lua:80`).
- [ ] `KBSetup_IsLoaded` is nil, each count is 0, each data reader gives nothing, and the message of the day and the server notice are nil.
- [x] `GMReportLag` accepts the kind of a lag report and has no effect; the stock window then shows `LAG_SUCCESS`.

## Known gaps

- `NewGMTicket`, `UpdateGMTicket` and `GMResponseNeedMoreHelp` do not exist. The stock window cannot reach them: `GetGMStatus` reports a closed ticket queue, and `HelpFrame_ShowFrame` then does not open the ticket page.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/wrath_globals/knowledge_base.rs`

## Tests asserting this spec

- `tests/wrath_knowledge_base.rs`
