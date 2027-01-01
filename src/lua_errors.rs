use crate::lua_api::WowLuaEnv;
use crate::lua_api::script_helpers::{call_error_handler, collect_lua_error};
use crate::screen::ScreenKind;
use crate::startup::{collect_lua_error_startup, run_lua_error_update_ticks};
use rilua::LuaApi;
use rilua::LuaApiMut;
pub(crate) use sim_base::lua_errors::format_lua_error;
use sim_loading::lua_errors::ERRORS_BY_ADDON_ENV;
use sim_loading::lua_errors::LuaError;
use sim_loading::lua_errors::errors_by_addon_lines;
use sim_loading::lua_errors::final_error_summary_lines;
use sim_loading::lua_errors::format_error_for_display;
pub use sim_loading::lua_errors::grouped_errors_by_addon;
#[cfg(feature = "intern-stats")]
use sim_loading::lua_errors::print_intern_stats;
#[cfg(not(feature = "intern-stats"))]
use sim_loading::lua_errors::print_intern_stats;
#[cfg(feature = "rehash-stats")]
use sim_loading::lua_errors::print_rehash_stats;
#[cfg(not(feature = "rehash-stats"))]
use sim_loading::lua_errors::print_rehash_stats;
pub(crate) use sim_loading::lua_errors::print_suppressed_error_summary;
pub use sim_loading::lua_errors::redirect_stdout_to_stderr;
use sim_loading::lua_errors::restore_stderr;
pub use sim_loading::lua_errors::restore_stdout;
use sim_loading::lua_errors::suppress_stderr;
#[cfg(test)]
pub(crate) use sim_loading::lua_errors::suppressed_error_summary_lines;
use sim_loading::lua_errors::unique_error_messages;
use sim_loading::lua_errors::write_line;

/// Run headless startup, collect Lua errors, and print unique errors as JSON to stdout.
///
/// `saved_stdout` is the original stdout fd (redirected to stderr during loading).
/// We restore it before printing JSON so only JSON goes to stdout.
/// `exec_lua` is optional Lua code to execute after startup events.
pub fn run_lua_errors(
    env: &mut WowLuaEnv,
    saved_vars: &mut Option<crate::saved_variables::SavedVariablesManager>,
    saved_stdout: Option<i32>,
    exec_lua: Option<&str>,
    exec_lua_secure: bool,
) -> bool {
    let asked_screen = env.state().borrow().screen_kind;
    // Suppress stderr during startup events (errors are collected in SimState)
    let saved_stderr = suppress_stderr();

    collect_lua_error_startup(env);

    restore_stderr(saved_stderr);
    env.service_headless_reload(saved_vars)
        .expect("lua-errors startup ReloadUI failed");
    // Before `--exec-lua`, which may leave the screen on purpose.
    if let Some(problem) = unseen_screen_problem(env, asked_screen) {
        collect_lua_error(env.rilua().state(), &problem);
    }

    // Restore stdout BEFORE exec-lua so user `print(...)` lands on the
    // real stdout, not the stderr-redirect that startup logging used.
    // The trailing JSON also writes to real stdout — that's intentional;
    // a post-startup probe (`--exec-lua 'print(state)'`) and the error
    // baseline both go to stdout, with the JSON last.
    restore_stdout(saved_stdout);

    if let Some(code) = exec_lua {
        // Blizzard_PrintHandler.lua has replaced the global `print` with one that
        // writes to the chat frame, so the output of the script would vanish.
        // See PLAN.classic.md Phase 6.5 for the investigation.
        print_to_stdout(env, exec_lua_secure).expect("replace `print` for the lua-errors script");
        if let Err(e) = env.exec_maybe_secure(code, exec_lua_secure) {
            call_error_handler(&mut env.rilua_mut(), &format!("[exec-lua] error: {e}"));
        }
        env.service_headless_reload(saved_vars)
            .expect("lua-errors script ReloadUI failed");
        run_lua_error_update_ticks(env);
        env.service_headless_reload(saved_vars)
            .expect("lua-errors timer ReloadUI failed");
    }

    print_rehash_stats();
    print_intern_stats();
    print_errors_by_addon_if_requested(env);

    let errors = collect_unique_errors(env);
    for line in final_error_summary_lines(&env.state().borrow(), &errors) {
        eprintln!("{line}");
    }
    let json = serde_json::to_string_pretty(&errors).expect("JSON serialization failed");
    println!("{json}");
    errors.is_empty()
}

/// Give the environment of the script a `print` that writes to the standard output.
fn print_to_stdout(env: &WowLuaEnv, secure: bool) -> crate::Result<()> {
    LuaApiMut::register_function(&mut *env.rilua_mut(), "print", write_line)?;
    if secure {
        env.exec_rilua_secure("print = GetGlobalEnvironment().print")?;
    }
    Ok(())
}

/// Why this run did not test the asked glue screen. `None` when the frame of the screen is visible.
///
/// A hidden screen runs no `OnShow`, so an empty error list would prove nothing.
fn unseen_screen_problem(env: &WowLuaEnv, asked: ScreenKind) -> Option<String> {
    let screen = asked.glue_screen_name()?;
    let frame = asked.glue_frame_expression()?;
    let visible: Option<bool> = env
        .eval(&format!(
            "local frame = {frame} if frame then return frame:IsVisible() end return nil"
        ))
        .expect("read the visibility of the asked glue screen");
    match visible {
        Some(true) => None,
        Some(false) => Some(format!(
            "lua-errors: the asked screen '{screen}' is not visible after startup, so its OnShow code was not tested"
        )),
        None => Some(format!(
            "lua-errors: the {} client has no '{screen}' screen in its loaded UI",
            crate::client_profile::ACTIVE.subdir()
        )),
    }
}

fn print_errors_by_addon_if_requested(env: &WowLuaEnv) {
    if std::env::var_os(ERRORS_BY_ADDON_ENV).is_none() {
        return;
    }

    let state = env.state().borrow();
    for line in errors_by_addon_lines(&state) {
        eprintln!("{line}");
    }
}

/// Deduplicate collected Lua errors by their first line. Preserves first-seen order.
fn collect_unique_errors(env: &WowLuaEnv) -> Vec<LuaError> {
    let state = env.state().borrow();
    let errors = unique_error_messages(&state)
        .into_iter()
        .map(|error| LuaError {
            count: state.lua_error_counts.get(&error.key).copied().unwrap_or(0),
            message: error.message,
            warning: false,
        });
    let warnings = state.lua_warnings.iter().map(|(message, count)| LuaError {
        count: *count,
        message: format_error_for_display(message),
        warning: true,
    });
    errors.chain(warnings).collect()
}

#[cfg(test)]
mod tests {
    use super::{
        collect_unique_errors, errors_by_addon_lines, grouped_errors_by_addon,
        unseen_screen_problem,
    };
    use crate::lua_api::AddonInfo;
    use crate::lua_api::WowLuaEnv;
    use crate::screen::ScreenKind;
    use crate::startup::collect_lua_error_startup;
    use rilua::LuaApi;

    #[test]
    fn collect_unique_errors_preserves_traceback_in_output_message() {
        let env = WowLuaEnv::new().expect("lua env");
        crate::lua_api::script_helpers::collect_lua_error(
            env.rilua().state(),
            "runtime error: repeated boom\nstack traceback:\n\t[C]: in function 'error'",
        );

        let errors = collect_unique_errors(&env);
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].count, 1);
        assert_eq!(
            errors[0].message,
            "repeated boom\nstack traceback:\n\t[C]: in function 'error'"
        );
    }

    #[test]
    fn collect_lua_error_startup_captures_deferred_on_update_errors() {
        let env = WowLuaEnv::new().expect("lua env");
        env.exec(
            r#"
            local frame = CreateFrame("Frame", "LuaErrorsDeferredOnUpdateProbe", UIParent)
            frame:SetScript("OnUpdate", function(self)
                self:SetScript("OnUpdate", function()
                    error("deferred onupdate boom")
                end)
            end)
            "#,
        )
        .expect("install deferred OnUpdate probe");

        collect_lua_error_startup(&env);

        let errors = env.state().borrow().lua_errors.clone();
        assert!(
            errors
                .iter()
                .any(|error| error.contains("deferred onupdate boom")),
            "lua-errors startup collection should run enough OnUpdate ticks to catch deferred handler errors: {errors:?}"
        );
    }

    #[test]
    fn collect_lua_error_startup_shows_the_screen_behind_the_warning() {
        let env = WowLuaEnv::new().expect("lua env");
        env.set_screen_mode(ScreenKind::CharacterCreate);
        env.exec(
            r#"
            CreateFrame("Frame", "CharacterCreateFrame"):Hide()
            CharacterCreateFrame:SetScript("OnShow", function() error("create onshow boom") end)
            CreateFrame("Frame", "PhotosensitivityWarningFrame")
            function PhotosensitivityWarningFrame:GetLockedByOtherWarning() return false end
            function PhotosensitivityWarningFrame:ShowNextFrame()
                self:Hide()
                CharacterCreateFrame:Show()
            end
            "#,
        )
        .expect("install the warning and the screen");
        let problem = unseen_screen_problem(&env, ScreenKind::CharacterCreate).unwrap();
        assert!(problem.contains("'charcreate' is not visible"), "{problem}");

        collect_lua_error_startup(&env);

        assert_eq!(
            unseen_screen_problem(&env, ScreenKind::CharacterCreate),
            None
        );
        let errors = env.state().borrow().lua_errors.clone();
        assert!(
            errors
                .iter()
                .any(|error| error.contains("create onshow boom")),
            "{errors:?}"
        );
    }

    #[test]
    fn a_client_without_the_asked_screen_is_named_plainly() {
        let env = WowLuaEnv::new().expect("lua env");
        env.set_screen_mode(ScreenKind::Login);
        env.exec("AccountLogin = nil").unwrap();
        let problem = unseen_screen_problem(&env, ScreenKind::Login).unwrap();
        assert!(
            problem.contains("client has no 'login' screen"),
            "{problem}"
        );
        assert_eq!(unseen_screen_problem(&env, ScreenKind::Game), None);
    }

    #[test]
    fn grouped_errors_by_addon_preserves_traceback_lines() {
        let env = WowLuaEnv::new().expect("lua env");
        env.register_addon(AddonInfo {
            folder_name: "TestAddon".to_string(),
            title: "TestAddon".to_string(),
            enabled: true,
            loaded: true,
            ..Default::default()
        });
        let loading_index = {
            let state = env.state().borrow();
            state
                .addons
                .iter()
                .position(|addon| addon.folder_name == "TestAddon")
                .expect("TestAddon should be registered") as u16
        };
        env.state().borrow_mut().loading_addon_index = Some(loading_index);

        crate::lua_api::script_helpers::collect_lua_error(
            env.rilua().state(),
            "runtime error: [OnLoad] SomeFrame: Interface/AddOns/TestAddon/Main.lua:9: boom\nstack traceback:\n\t[C]: in function 'error'",
        );

        let state = env.state().borrow();
        let grouped = grouped_errors_by_addon(&state);
        // Preserves the source:line prefix so the reader can find the call site —
        // see Phase 6.2 of PLAN.classic.md for the rationale.
        assert_eq!(
            grouped.get("TestAddon"),
            Some(&vec![String::from(
                "[OnLoad] SomeFrame: Interface/AddOns/TestAddon/Main.lua:9: boom\nstack traceback:\n\t[C]: in function 'error'"
            )])
        );
    }

    #[test]
    fn errors_by_addon_lines_include_counts_and_indented_tracebacks() {
        let env = WowLuaEnv::new().expect("lua env");
        env.register_addon(AddonInfo {
            folder_name: "TraceAddon".to_string(),
            title: "TraceAddon".to_string(),
            enabled: true,
            loaded: true,
            ..Default::default()
        });
        let loading_index = {
            let state = env.state().borrow();
            state
                .addons
                .iter()
                .position(|addon| addon.folder_name == "TraceAddon")
                .expect("TraceAddon should be registered") as u16
        };
        env.state().borrow_mut().loading_addon_index = Some(loading_index);

        crate::lua_api::script_helpers::collect_lua_error(
            env.rilua().state(),
            "runtime error: Interface/AddOns/TraceAddon/Main.lua:4: boom\nstack traceback:\n\t[C]: in function 'error'",
        );

        let state = env.state().borrow();
        let lines = errors_by_addon_lines(&state);
        assert_eq!(lines[0], "[lua-errors] errors by addon:");
        assert_eq!(lines[1], "  TraceAddon: 1 error(s)");
        assert_eq!(
            lines[2],
            "    Interface/AddOns/TraceAddon/Main.lua:4: boom\n    stack traceback:\n    \t[C]: in function 'error'"
        );
    }
}
