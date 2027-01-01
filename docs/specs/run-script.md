# RunScript

Status: implemented simulator model (Rust compile+execute global).
Authority: pinned declaration (`FrameScriptDocumentation.lua:364`,
Retail+Forever: one non-nilable cstring, no declared returns,
`SecretArguments = "AllowedWhenUntainted"`) plus the runtime-selected
`/script` consumer. Secure-publication CSV `_G.RunScript` is VERIFIED
for Retail. No decomp answer covers error publication.

## What it must do

- [x] `RunScript(text)` compiles `text` and executes it in the global
      environment, discarding every result (arity 0).
- [x] Non-string input publishes one nil and executes nothing.
- [x] Syntax errors raise with the compiler diagnostic as the error
      value; runtime errors propagate the original error value
      unchanged (tables included). No `xpcall`/traceback wrapping.
      (INFERRED: base Lua producer contract preserved; native
      publication UNKNOWN.)
- [x] Publication is every profile: the Rust global registers from
      `crates/sim-system/src/lua_api/globals/real/debug_environment.rs`
      (`register_run_script`) in `register_runtime_game_services`. It
      replaces the temporary Lua block in `debug_environment_defaults.rs`,
      which is deleted. Compilation always uses the global `loadstring`
      wrapper (leading-BOM strip and taint stamping, same as
      `loadstring`), in every startup phase — including after
      `EnvironmentCleanup.lua` clears `loadstring_untainted`.

## Consumer evidence

- VERIFIED (runtime-selected, Retail+Forever):
  `Blizzard_ChatFrameBase.toc` selects `Shared\SlashCommands.lua`
  (Retail `## AllowLoad: both [AllowLoadGameType mainline]`; Forever
  same dep block). Its `/script` handler calls `RunScript(msg)` and
  discards results, gated by `C_AddOns.GetScriptsDisallowedForBeta()`,
  `C_GameRules.IsGameRuleActive(UserScriptsDisabled)`, and
  `AreDangerousScriptsAllowed()` — all Rust-modeled already.

## Evidence labels

- Declaration shape: VERIFIED from pinned docs (Retail+Forever).
- Nil-on-non-string and raise-on-error: INFERRED (base Lua semantics).
- VERIFIED (WM47, Retail): the native `RunScript` gives the chunk its own source. INFERRED on the other
  clients. The chunk of a secure caller has the source of a macro, the empty text.
- INFERRED: the source of the chunk does not stay with the caller of `RunScript`.

## Tests asserting this spec

`tests/keep_models_87.rs`: `run_script_executes_distinct_scripts_and_discards_results`,
`run_script_propagates_chunk_errors`,
`run_script_bom_executes_before_and_after_cleanup`,
`run_script_preserves_compile_diagnostic_before_and_after_cleanup`,
`run_script_preserves_error_table_before_and_after_cleanup`.
