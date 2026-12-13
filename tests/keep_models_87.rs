//! keep-models-87: three temporary-workaround replacements with Rust models.
//!
//! 1. `GetWebTicket` — Rust global over supplied ticket-request state.
//!    VERIFIED consumer: `Blizzard_HelpFrame` (TOC `## AllowLoad: Game`,
//!    Retail+Forever) polls it in `HelpOpenWebTicketButton_OnUpdate`
//!    (HelpFrame.lua:177-186), discards every return value, and reacts to
//!    `UPDATE_WEB_TICKET` in `HelpOpenWebTicketButton_OnEvent`. Registration
//!    VERIFIED for Retail (secure-publication CSV 12.1.5.70688 `_G`, Game).
//!    Default (no supplied ticket) publishes nil, preserving the base
//!    `tests/admin_pvp_guild_api.rs::test_get_web_ticket_returns_nil`
//!    contract. Native return shape beyond the consumer's discard is
//!    UNKNOWN; the supplied-state fields mirror the consumer's event
//!    payload names (INFERRED source identity).
//! 2. `RunScript` — Rust global compiling and executing its string argument.
//!    VERIFIED consumer: `/script` slash handler in
//!    `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` (TOC selects
//!    `Shared\SlashCommands.lua` on Retail `AllowLoad: both
//!    [AllowLoadGameType mainline]` and Forever). Declaration:
//!    `FrameScriptDocumentation.lua:364` (Retail+Forever), one cstring, no
//!    declared returns, `AllowedWhenUntainted`. Base Lua semantics
//!    (non-string -> nil, syntax/run error -> error) are preserved as the
//!    INFERRED model; native error publication is UNKNOWN.
//! 3. `strsplittable` — Rust global returning one table of `strsplit`
//!    pieces. Secure-publication CSV row is INFERRED (12.1.5.70688 `_G`);
//!    no declaration in the pinned documentation and no Blizzard-cache
//!    consumer was found, so the consumer is UNKNOWN. Semantics mirror
//!    the base Lua producer exactly (`{ strsplit(...) }`, limit passed
//!    through to the Rust `strsplit`).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn is_rust_produced(env: &WowLuaEnv, name: &str) -> bool {
    env.eval::<bool>(&format!(
        "return debug.getinfo({name}, \"S\").source ~= \"=(string)\""
    ))
    .unwrap()
}

// ── 1. GetWebTicket ─────────────────────────────────────────────────────

/// Default publish is one nil (arity 1), so the base nil contract and the
/// discarding HelpFrame poll both hold; the producer is Rust, not the
/// retired temporary Lua closure.
#[test]
fn get_web_ticket_defaults_to_single_nil() {
    let env = env();
    assert!(
        is_rust_produced(&env, "GetWebTicket"),
        "GetWebTicket must be the Rust producer"
    );
    let (is_nil, arity): (bool, i32) = env
        .eval(
            r#"
            local value = GetWebTicket()
            return value == nil, select('#', GetWebTicket())
            "#,
        )
        .unwrap();
    assert!(is_nil, "unsupplied ticket publishes nil");
    assert_eq!(arity, 1);
}

fn supply_ticket(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetWebTicketState(true, 2, 7, 3, 900, "queued", "MyTitle", "MyDesc")
        "#,
    )
    .unwrap();
}

fn supplied_ticket(env: &WowLuaEnv) -> (bool, i32, i32, i32, i32, String, String, String) {
    env.eval("return GetWebTicket()").unwrap()
}

/// A supplied ticket publishes the consumer's UPDATE_WEB_TICKET payload
/// fields as distinct values, in consumer order (hasTicket, numTickets,
/// ticketStatus, caseIndex, waitTime, waitMsg, title, description —
/// HelpFrame.lua `HelpOpenWebTicketButton_OnEvent`). Distinct inputs
/// reject constant and no-op producers.
#[test]
fn get_web_ticket_publishes_supplied_ticket_fields() {
    let env = env();
    supply_ticket(&env);
    assert_eq!(
        supplied_ticket(&env),
        (
            true,
            2,
            7,
            3,
            900,
            "queued".to_string(),
            "MyTitle".to_string(),
            "MyDesc".to_string()
        )
    );
}

/// Clearing the supplied ticket restores the single-nil publish.
#[test]
fn get_web_ticket_clearing_restores_nil() {
    let env = env();
    supply_ticket(&env);
    assert!(supplied_ticket(&env).0);
    env.exec(
        r#"
        A_Admin.SetWebTicketState(false, 0, 0, 0, 0, "", "", "")
        assert(GetWebTicket() == nil)
        "#,
    )
    .unwrap();
}

// ── 2. RunScript ────────────────────────────────────────────────────────

/// Distinct scripts execute distinctly (rejects constant/no-op
/// producers) and results are discarded: arity 0 for a value-returning
/// chunk, matching the no-Returns declaration and the discarding
/// `/script` consumer. Non-string input publishes nil without executing.
#[test]
fn run_script_executes_distinct_scripts_and_discards_results() {
    let env = env();
    assert!(
        is_rust_produced(&env, "RunScript"),
        "RunScript must be the Rust producer"
    );
    env.exec(
        r#"
        _87_probe = 0
        RunScript("_87_probe = 41 + 1")
        assert(_87_probe == 42)
        RunScript("_87_probe = _87_probe + 8")
        assert(_87_probe == 50)
        assert(select('#', RunScript("return 99")) == 0)
        assert(RunScript(12345) == nil)
        "#,
    )
    .unwrap();
}

/// A syntax error and a runtime error both surface as Lua errors (base
/// Lua contract preserved; native publication UNKNOWN).
#[test]
fn run_script_propagates_chunk_errors() {
    let env = env();
    let syntax_failed: bool = env
        .eval("return not pcall(RunScript, 'this is not !!! lua')")
        .unwrap();
    assert!(syntax_failed, "syntax error must raise");
    let runtime_failed: bool = env
        .eval("return not pcall(RunScript, 'error(\"boom87\")')")
        .unwrap();
    assert!(runtime_failed, "runtime error must raise");
}

/// Probe text run once before cleanup (`loadstring_untainted` present)
/// and once after (`loadstring_untainted = nil`, as
/// `EnvironmentCleanup.lua:279` does). `phase_ok` records the phase
/// precondition so each case is proved in both phases.
const RUN_SCRIPT_PHASE_PROBE: &str = r#"
    _87_phase_ok = (loadstring_untainted == nil) == PHASE_AFTER
    _87_bom_ran = false
    RunScript("\239\187\191_87_bom_ran = true")
    local diag_ok, diag = pcall(RunScript, "if")
    local expected_diag = select(2, loadstring("if"))
    local tag = { tag = 87 }
    local table_ok, table_err = pcall(RunScript, "error(_87_tag)")
    _87_diag_preserved = (not diag_ok) and diag == expected_diag
    _87_table_preserved = (not table_ok) and table_err == _87_table
    return string.format(
        "phase=%s bom=%s diag_ok=%s diag_eq=%s table_ok=%s table_eq=%s diag=%s expected=%s terr=%s",
        tostring(_87_phase_ok), tostring(_87_bom_ran), tostring(not diag_ok),
        tostring(diag == expected_diag), tostring(not table_ok),
        tostring(table_err == _87_table), tostring(diag),
        tostring(expected_diag), tostring(table_err))
"#;

fn run_script_phase_probe(after_cleanup: bool) -> String {
    let phase = if after_cleanup { "true" } else { "false" };
    RUN_SCRIPT_PHASE_PROBE.replace("PHASE_AFTER", phase)
}

/// The error table must reach the chunk by identity: stash it in a
/// global the executed chunk reads, then compare identity in `pcall`.
fn stash_error_table(env: &WowLuaEnv) {
    env.exec("_87_table = { tag = 87 }; _87_tag = _87_table")
        .unwrap();
}

fn assert_run_script_phase(env: &WowLuaEnv, after_cleanup: bool) {
    stash_error_table(env);
    if after_cleanup {
        env.exec("loadstring_untainted = nil").unwrap();
    }
    let summary: String = env.eval(&run_script_phase_probe(after_cleanup)).unwrap();
    assert!(
        summary.starts_with(
            "phase=true bom=true diag_ok=true diag_eq=true table_ok=true table_eq=true"
        ),
        "phase after_cleanup={after_cleanup} must preserve behavior: {summary}"
    );
}

/// A leading UTF-8 BOM executes (the `loadstring` wrapper strips it),
/// before and after cleanup clears `loadstring_untainted`.
#[test]
fn run_script_bom_executes_before_and_after_cleanup() {
    let env = env();
    assert_run_script_phase(&env, false);
    assert_run_script_phase(&env, true);
}

/// The compiler diagnostic for `"if"` is the error value, identical to
/// `loadstring("if")`'s second return, before and after cleanup.
#[test]
fn run_script_preserves_compile_diagnostic_before_and_after_cleanup() {
    let env = env();
    assert_run_script_phase(&env, false);
    assert_run_script_phase(&env, true);
}

/// `error({tag=87})` propagates the original table by identity,
/// before and after cleanup.
#[test]
fn run_script_preserves_error_table_before_and_after_cleanup() {
    let env = env();
    assert_run_script_phase(&env, false);
    assert_run_script_phase(&env, true);
}

// ── 3. strsplittable ────────────────────────────────────────────────────

type SplitProbe = (String, String, i32, String, String, i32);

fn split_probe(env: &WowLuaEnv) -> SplitProbe {
    env.eval(
        r#"
        local a = strsplittable(",", "a,b")
        local b = strsplittable(",", "x,y,z", 2)
        return type(a), a[1], #a, b[1], b[2], #b
        "#,
    )
    .unwrap()
}

fn single_piece(env: &WowLuaEnv) -> (String, String) {
    env.eval(
        r#"
        local one = strsplittable(";", "only")
        return type(one[1]), one[1]
        "#,
    )
    .unwrap()
}

/// Returns one table of pieces with the base Lua split semantics:
/// Rust `strsplit` treats `limit` as a maximum piece count, so limit 2
/// on "x,y,z" yields {"x", "y,z"} and the last piece keeps the
/// remainder. Distinct inputs reject constant producers, and the
/// producer is Rust, not either retired temporary Lua copy.
#[test]
fn strsplittable_returns_piece_table_with_limit() {
    let env = env();
    assert!(
        is_rust_produced(&env, "strsplittable"),
        "strsplittable must be the Rust producer"
    );
    assert_eq!(
        split_probe(&env),
        (
            "table".to_string(),
            "a".to_string(),
            2,
            "x".to_string(),
            "y,z".to_string(),
            2
        )
    );
    assert_eq!(
        single_piece(&env),
        ("string".to_string(), "only".to_string())
    );
}
