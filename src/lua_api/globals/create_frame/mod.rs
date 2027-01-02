//! rilua RustFn equivalents for global functions from create_frame.rs,
//! global_frames.rs, and dropdown_api.rs.
//!
//! Each public function is a `rilua::RustFn` compatible signature:
//!   `fn foo(state: &mut LuaState) -> LuaResult<u32>`
//! Args start at index 1 (no self).
//!
//! `register_all` registers all globals on a rilua Lua state.

use sim_frames::lua_api::globals::create_frame::CreateFrameArgs;
use sim_frames::lua_api::globals::create_frame::InitialFrameFlags;
use sim_frames::lua_api::globals::create_frame::build_runtime_inherits;
pub(crate) use sim_frames::lua_api::globals::create_frame::clear_xml_creation_context;
use sim_frames::lua_api::globals::create_frame::dispatch_runtime_initial_show;
use sim_frames::lua_api::globals::create_frame::ensure_untainted_creation_allowed;
pub use sim_frames::lua_api::globals::create_frame::enumerate_frames;
use sim_frames::lua_api::globals::create_frame::limit_deferral_to_xml_creation;
use sim_frames::lua_api::globals::create_frame::parse_create_frame_args;
use sim_frames::lua_api::globals::create_frame::register_global_frame_queries;
pub use sim_frames::lua_api::globals::create_frame::register_global_frames;
use sim_frames::lua_api::globals::create_frame::register_runtime_frame;
use sim_frames::lua_api::globals::create_frame::resolve_frame_name;
use sim_frames::lua_api::globals::create_frame::resolve_parent_id;
use sim_frames::lua_api::globals::create_frame::restore_xml_creation_deferral;
use sim_frames::lua_api::globals::create_frame::write_frame_id_again;
mod client_types;
mod dropdown_api;
mod dropdown_children;
mod helpers;
pub mod helpers_shared;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod options;
mod simple_window;
mod template_chain;
mod template_scope;
mod template_use;

use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_ref;
pub(crate) use client_types::log_uncreatable_xml_type;
pub(crate) use helpers::append_parent_array_entry;
pub(crate) use helpers::apply_frame_mixins;
pub(crate) use helpers_shared::create_frame_instance;
pub(crate) use helpers_shared::expand_parent_name;
pub(crate) use helpers_shared::replace_parent_prefix;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

// ---------------------------------------------------------------------------
// CreateFrame
// ---------------------------------------------------------------------------

pub fn create_frame(state: &mut LuaState) -> LuaResult<u32> {
    let args = parse_create_frame_args(state, false)?;
    create_frame_from_args(state, args)
}

/// The same function as `CreateFrame` with one flag; its error texts say `CreateFrame` too.
/// VERIFIED (clean-room answer 435). See docs/specs/set-forbidden-restriction.md.
fn create_forbidden_frame(state: &mut LuaState) -> LuaResult<u32> {
    let args = parse_create_frame_args(state, true)?;
    create_frame_from_args(state, args)
}

fn create_frame_from_args(state: &mut LuaState, args: CreateFrameArgs) -> LuaResult<u32> {
    let is_xml_creation = borrow_state(state)?.suppress_runtime_on_load_depth > 0;
    if !is_xml_creation {
        crate::lua_api::warnings::begin_warning_operation_state(state)?;
    }
    let previous_defer = limit_deferral_to_xml_creation(state, is_xml_creation)?;
    let result = create_frame_from_args_inner(state, args);
    let finish_result = if !is_xml_creation {
        crate::lua_api::warnings::finish_warning_operation_state(state)
    } else {
        Ok(())
    };
    let restore_result = restore_xml_creation_deferral(state, previous_defer);
    finish_result?;
    restore_result?;
    result
}

fn create_frame_from_args_inner(state: &mut LuaState, mut args: CreateFrameArgs) -> LuaResult<u32> {
    ensure_untainted_creation_allowed(state, &args.frame_type)?;
    let fire_on_load = borrow_state(state)?.suppress_runtime_on_load_depth == 0;
    let scope = args.template_scope;
    let (parent_id, parent_explicit) = resolve_parent_id(state, args.parent_val)?;
    #[cfg(feature = "forbidden-aspects")]
    let parent_val = args.parent_val;
    let runtime_inherits = build_runtime_inherits(&args.frame_type, args.inherits.as_deref());
    let runtime_inherits =
        template_use::list_without_templates_in_use(state, runtime_inherits.as_deref())?
            .or(runtime_inherits);
    args.name = resolve_frame_name(state, args.name.take(), parent_id, parent_explicit)?;
    let forbidden = args.forbidden || scope.forbidden;
    let create = |state: &mut LuaState| {
        let frame_id = register_runtime_frame(state, &args, parent_id, parent_explicit)?;
        if fire_on_load {
            record_creation_site(state, frame_id)?;
            template_scope::warn_missing_templates(state, args.inherits.as_deref(), None);
        }
        template_scope::apply_full_lockdown(state, frame_id, scope)?;
        let inherits = runtime_inherits.as_deref();
        initialize_runtime_frame(state, frame_id, inherits, fire_on_load, &args)?;
        Ok(frame_id)
    };
    let frame_id = template_scope::with_forbidden_creation(state, forbidden, |state| {
        template_scope::with_name_marks(state, scope, create)
    })?;
    write_frame_id_again(state, frame_id, args.id)?;
    let frame_val = frame_ref(state, frame_id)?;
    #[cfg(feature = "forbidden-aspects")]
    let frame_val = crate::lua_api::script_object_transfer::project_created_frame(
        state, parent_val, frame_val,
    )?;
    state.push(frame_val);
    Ok(1)
}

/// A frame made by Lua keeps the file and line of its caller (clean-room answer 29).
/// `record_element_line` is the record of XML frames and of template children.
fn record_creation_site(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let location = super::real::source_location::capture_source_location(state, None)?;
    if location.is_some()
        && let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(frame_id)
    {
        frame.source_location = location;
    }
    Ok(())
}

pub(crate) use template_chain::apply_actor_scripts;
pub(crate) use template_chain::apply_runtime_template_chain;
pub(crate) use template_chain::apply_runtime_template_chain_with_frame_overrides;
pub(crate) use template_chain::apply_template_scripts;
pub(crate) use template_chain::declaration_source;
pub(crate) use template_chain::fire_template_on_load;
pub(crate) use template_chain::first_fast_install_miss;
pub(crate) use template_chain::has_named_font_global;
pub(crate) use template_chain::is_actor_script_handler;
pub(crate) use template_chain::resolve_named_handler;
pub(crate) use template_chain::scripts_support_fast_install;
pub(crate) use template_chain::template_source;
pub(crate) use template_chain::validate_optional_child_template;
pub(crate) use template_scope::warn_missing_templates;

fn apply_runtime_frame_templates(
    state: &mut LuaState,
    frame_id: u64,
    runtime_inherits: Option<&str>,
    fire_on_load: bool,
    template_initializer: Val,
    initial_flags: Option<InitialFrameFlags>,
) -> LuaResult<()> {
    template_chain::apply_runtime_template_chain_with_initializer(
        state,
        frame_id,
        runtime_inherits,
        fire_on_load,
        template_initializer,
        initial_flags,
    )
}

fn initialize_runtime_frame(
    state: &mut LuaState,
    frame_id: u64,
    runtime_inherits: Option<&str>,
    fire_on_load: bool,
    args: &CreateFrameArgs,
) -> LuaResult<()> {
    clear_xml_creation_context(state)?;
    apply_runtime_frame_templates(
        state,
        frame_id,
        runtime_inherits,
        fire_on_load,
        args.template_initializer,
        args.initial_flags,
    )?;
    let has_options = args.initial_flags.is_some();
    dispatch_runtime_initial_show(state, frame_id, has_options, fire_on_load)
}

// ---------------------------------------------------------------------------
// register_all
// ---------------------------------------------------------------------------

/// Register all globals from create_frame.rs and dropdown_api.rs
/// onto the rilua Lua state.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::loader_script_bindings::register_all(lua)?;
    register_frame_creation_globals(lua)?;
    register_global_frame_queries(lua)?;
    register_dropdown_globals(lua)
}

fn register_frame_creation_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    // UNKNOWN (R88k.7): retained secure allowlist entry; native flags are not established. Evidence: pr46-49-decomp-answers.md, sections R88k.7.
    super::security::register_unknown_allowlist_function(lua, "CreateFrame", create_frame)?;
    if crate::client_profile::registers_retail_12_1_models() {
        // VERIFIED (R88i.1, R88k.7): Retail native pair-list registration has no per-name flag. Evidence: pr46-49-decomp-answers.md, sections R88i.1, R88k.7.
        super::security::register_pair_list_function(
            lua,
            "GetFrameMetatable",
            super::real::widget_metatables::frame_metatable,
        )?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(
        lua,
        "CreateFrameWithOptions",
        options::create_frame_with_options,
    )?;
    // VERIFIED on Retail, PTR, Forever and Mists (answer 435), in both environments; the stock
    // Blizzard_EnvironmentCleanup removes the public name. ASSUMPTION: Era and Anniversary follow
    // Mists. No stock file of Wrath uses the name.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        super::security::register_native_function_with_flags(
            lua,
            "CreateForbiddenFrame",
            create_forbidden_frame,
            3,
        )?;
    }
    super::real::widget_metatables::register(lua)?;
    LuaApiMut::register_function(lua, "CreateWindow", simple_window::create_window)
}

fn register_dropdown_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    dropdown_api::register_dropdown_constants(lua)?;
    dropdown_api::register_dropdown_mutators(lua)?;
    dropdown_api::register_dropdown_selections(lua)?;
    dropdown_api::register_dropdown_queries(lua)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn create_frame_registers_named_global_and_parent() {
        let env = WowLuaEnv::new().expect("env");

        env.exec(
            r#"
            local child = CreateFrame("Frame", "RiluaCreateFrameChild", UIParent)
            assert(child ~= nil, "CreateFrame should return a frame")
            assert(type(child) == "table", "CreateFrame should expose frames as tables")
            assert(RiluaCreateFrameChild == child, "named frame should be global")
            assert(child:GetParent() == UIParent, "parent should be assigned")
        "#,
        )
        .expect("CreateFrame should create a named child frame");

        let parent_name: Option<String> = env
            .eval("local p = RiluaCreateFrameChild:GetParent(); return p and p:GetName()")
            .expect("eval parent name");
        assert_eq!(parent_name.as_deref(), Some("UIParent"));
    }

    #[test]
    fn create_frame_accepts_intrinsic_widget_aliases() {
        let env = WowLuaEnv::new().expect("env");

        let result: String = env
            .eval(
                r#"
                local dropdown = CreateFrame("DropDownToggleButton", "RuntimeDropDownToggle", UIParent)
                local eventButton = CreateFrame("EventButton", "RuntimeEventButton", UIParent)
                return table.concat({
                    dropdown:GetObjectType(),
                    tostring(dropdown:IsObjectType("Button")),
                    eventButton:GetObjectType(),
                    tostring(eventButton:IsObjectType("Button")),
                }, "|")
            "#,
            )
            .expect("CreateFrame should accept intrinsic aliases");

        assert_eq!(result, "Button|true|Button|true");
    }

    #[test]
    fn create_frame_named_ui_parent_preserves_existing_global() {
        let env = WowLuaEnv::new().expect("env");

        let result: String = env
            .eval(
                r#"
                local original = UIParent
                local replacement = CreateFrame("Frame", "UIParent")

                if UIParent ~= original then
                    return "global_replaced"
                end
                if replacement == original then
                    return "returned_original"
                end

                local ok, err = pcall(function()
                    replacement:SetAllPoints(UIParent)
                end)
                if not ok then
                    return "set_all_points_failed:" .. tostring(err)
                end

                return "ok"
            "#,
            )
            .expect("duplicate UIParent CreateFrame probe");

        assert_eq!(
            result, "ok",
            "CreateFrame(\"Frame\", \"UIParent\") must not clobber the existing global UIParent: {result}"
        );
    }

    #[test]
    fn create_frame_omitted_parent_is_nil() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            assert(CreateFrame("Frame"):GetParent() == nil)
            assert(CreateFrame("Frame", nil):GetParent() == nil)
            assert(CreateFrame("Frame", "OmittedParentProbe"):GetParent() == nil)
            local usage = 'Usage: CreateFrame("frameType" [, "name"] [, parent] [, "template"] [, id])'
            for _, parent in ipairs({ "UIParent", 5 }) do
                local ok, message = pcall(CreateFrame, "Frame", nil, parent)
                assert(not ok and message:sub(-#usage) == usage, tostring(message))
            end
            "#,
        )
        .expect("a missing parent stays missing and a wrong one is refused");
    }

    #[test]
    fn enumerate_frames_walks_created_frames() {
        let env = WowLuaEnv::new().expect("env");

        let result: String = env
            .eval(
                r#"
                local first = EnumerateFrames()
                if first == nil then
                    return "missing_first"
                end

                local second = EnumerateFrames(first)
                if second == nil or second == first then
                    return "missing_second"
                end

                local target = CreateFrame("Frame", "EnumerateFramesTarget", UIParent)
                local object = EnumerateFrames()
                while object do
                    if object == target then
                        return "ok"
                    end
                    object = EnumerateFrames(object)
                end
                return "target_not_found"
            "#,
            )
            .expect("EnumerateFrames should be callable");

        assert_eq!(result, "ok");
    }

    #[test]
    fn enumerate_frames_skips_forbidden_frames() {
        let env = WowLuaEnv::new().expect("env");

        let result: (bool, bool, bool) = env
            .eval(
                r#"
                local forbidden = CreateFrame("Frame", "EnumerateForbiddenProbe", UIParent)
                forbidden:SetForbidden(true)
                local visible = CreateFrame("Frame", "EnumerateVisibleProbe", UIParent)

                local sawForbidden = false
                local sawVisible = false
                local object = EnumerateFrames()
                while object do
                    if object == forbidden then
                        sawForbidden = true
                    end
                    if object == visible then
                        sawVisible = true
                    end
                    object = EnumerateFrames(object)
                end

                return sawForbidden, sawVisible, forbidden:IsForbidden()
            "#,
            )
            .expect(
                "EnumerateFrames should skip forbidden frames without invalidating direct handles",
            );

        assert_eq!(
            result,
            (false, true, true),
            "forbidden frames should remain directly usable but hidden from EnumerateFrames"
        );
    }
}
