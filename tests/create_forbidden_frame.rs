//! `CreateForbiddenFrame` on the clients that have it.
//! See `docs/specs/set-forbidden-restriction.md`.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_tainted_caller_gets_a_forbidden_frame_without_a_report() {
    let env = WowLuaEnv::new().unwrap();
    let (created, kept, reports): (bool, bool, String) = env
        .eval(
            r#"
            local reports = {}
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("ADDON_ACTION_FORBIDDEN")
            listener:RegisterEvent("ADDON_ACTION_BLOCKED")
            listener:SetScript("OnEvent", function(_, event, addon, name)
                table.insert(reports, event .. "|" .. addon .. "|" .. name)
            end)

            local frame
            local function create() frame = CreateForbiddenFrame("Frame", "TaintedForbiddenProbe", UIParent) end
            debug.setobjecttaint(create, "ForbiddenFixture")
            create()
            local created = frame:IsForbidden() and #reports == 0

            local function clear() frame:SetForbidden(false) end
            debug.setobjecttaint(clear, "ForbiddenFixture")
            clear()
            return created, frame:IsForbidden(), table.concat(reports, ";")
            "#,
        )
        .unwrap();

    assert!(created, "forbidden on return, and creation reports nothing");
    assert!(kept, "the addon cannot clear the state");
    assert_eq!(
        reports,
        "ADDON_ACTION_BLOCKED|ForbiddenFixture|SetForbidden()"
    );
}

#[test]
fn the_arguments_are_those_of_create_frame() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local parent = CreateFrame("Frame", "ForbiddenParentProbe", UIParent)
        local frame = CreateForbiddenFrame("Button", "$parentButton", parent, nil, 7)
        assert(frame:GetObjectType() == "Button")
        assert(frame:GetName() == "ForbiddenParentProbeButton")
        assert(frame:GetParent() == parent and frame:GetID() == 7)
        assert(frame:IsShown() and not parent:IsForbidden())
        "#,
    )
    .unwrap();
}
