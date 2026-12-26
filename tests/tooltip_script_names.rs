//! The `OnTooltip*` script names of each client. Contract:
//! docs/specs/tooltip-script-names.md.

use crate::common::wowless_loader_fixture::write_addon;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const ALL_NAMES: [&str; 10] = [
    "OnTooltipAddMoney",
    "OnTooltipCleared",
    "OnTooltipSetAchievement",
    "OnTooltipSetDefaultAnchor",
    "OnTooltipSetEquipmentSet",
    "OnTooltipSetFramestack",
    "OnTooltipSetItem",
    "OnTooltipSetQuest",
    "OnTooltipSetSpell",
    "OnTooltipSetUnit",
];

fn client_has(name: &str) -> bool {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => matches!(
            name,
            "OnTooltipCleared" | "OnTooltipSetDefaultAnchor" | "OnTooltipSetFramestack"
        ),
        ClientProfile::Wrath => {
            !matches!(name, "OnTooltipSetEquipmentSet" | "OnTooltipSetFramestack")
        }
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => true,
    }
}

/// An unsupported name fails as any other unknown script name does.
const SCRIPT_METHODS: &str = r#"
    local tip = CreateFrame("GameTooltip", "NameTip" .. NAME, UIParent)
    local function handler() end
    assert(tip:HasScript(NAME) == PRESENT, "HasScript")
    local set, setError = pcall(tip.SetScript, tip, NAME, handler)
    assert(set == PRESENT, "SetScript")
    assert(tip:GetScript(NAME) == (PRESENT and handler or nil), "GetScript")
    assert(pcall(tip.HookScript, tip, NAME, handler) == PRESENT, "HookScript")
    if not PRESENT then
        local _, unknown = pcall(tip.SetScript, tip, "OnNoSuchScript", handler)
        assert(setError == (unknown:gsub("OnNoSuchScript", NAME)), setError)
    end
"#;

#[test]
fn script_methods_follow_the_client_table() {
    let env = WowLuaEnv::new().unwrap();
    for name in ALL_NAMES {
        let present = client_has(name);
        env.exec(&format!("NAME, PRESENT = \"{name}\", {present}"))
            .unwrap();
        env.exec(SCRIPT_METHODS)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

/// A top-level frame installs through generated Lua, a parented frame and a
/// `CreateFrame` template through direct installation.
const XML: &str = r#"<Ui>
  <Script>function Named() end</Script>
  <Frame name="PlainTemplate" virtual="true">
    <Scripts>
      <OnTooltipCleared method="Named"/>
      <OnShow function="Named"/>
    </Scripts>
  </Frame>
  <Frame name="PlainTop">
    <Scripts>
      <OnTooltipCleared>return</OnTooltipCleared>
      <OnTooltipSetItem>return</OnTooltipSetItem>
      <OnShow>return</OnShow>
    </Scripts>
  </Frame>
  <Frame name="PlainChild" parent="UIParent" inherits="PlainTemplate"/>
  <GameTooltip name="XmlNameTip">
    <Scripts>
      <OnTooltipSetItem>return</OnTooltipSetItem>
      <OnTooltipCleared>return</OnTooltipCleared>
    </Scripts>
  </GameTooltip>
</Ui>"#;

const XML_INSTALLS: &str = r#"
    assert(rawget(_G, "__wow_uisim_reject_xml_script") == nil, "the loader helper is private")
    CreateFrame("Frame", "PlainFromLua", UIParent, "PlainTemplate")
    for _, frame in ipairs({ PlainTop, PlainChild, PlainFromLua }) do
        assert(frame:GetScript("OnShow"), frame:GetName() .. ": sibling script")
        assert(not frame:GetScript("OnTooltipCleared"), frame:GetName())
    end
    assert(XmlNameTip:GetScript("OnTooltipCleared"), "supported tooltip script")
    assert((XmlNameTip:GetScript("OnTooltipSetItem") ~= nil) == HAS_SET_ITEM)
"#;

const COLLECT_WARNINGS: &str = r#"
    C_CVar.SetCVar("enableSourceLocationLookup", "0")
    ScriptWarnings = {}
    local collector = CreateFrame("Frame")
    collector:RegisterEvent("LUA_WARNING")
    collector:SetScript("OnEvent", function(_, _, message)
        if message:find("Unknown script element", 1, true) then
            table.insert(ScriptWarnings, message)
        end
    end)
"#;

/// Only a name the client has warns; a name it lacks is dropped silently.
fn expected_xml_warnings() -> Vec<String> {
    let prefix = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => "",
        _ => "Frame ",
    };
    let mut expected: Vec<String> = ["PlainTop", "PlainChild", "PlainFromLua"]
        .iter()
        .map(|owner| format!("{prefix}{owner}: Unknown script element OnTooltipCleared"))
        .collect();
    if client_has("OnTooltipSetItem") {
        expected.push(format!(
            "{prefix}PlainTop: Unknown script element OnTooltipSetItem"
        ));
    }
    expected.sort();
    expected
}

#[test]
fn xml_warns_for_a_frame_type_that_lacks_the_script_and_keeps_siblings() {
    let root = tempfile::tempdir().expect("addon root");
    let toc = write_addon(root.path(), "TooltipNames", "", &[("Frames.xml", XML)]);
    let env = WowLuaEnv::new().unwrap();
    env.exec(COLLECT_WARNINGS).expect("warning collector");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("load fixture");
    let has_set_item = client_has("OnTooltipSetItem");
    env.exec(&format!("HAS_SET_ITEM = {has_set_item}")).unwrap();
    env.exec(XML_INSTALLS).expect("installed scripts");
    env.fire_on_update(0.016).expect("drain warnings");
    let joined: String = env
        .eval("table.sort(ScriptWarnings); return table.concat(ScriptWarnings, '\\n')")
        .unwrap();
    assert_eq!(joined, expected_xml_warnings().join("\n"));
}

#[test]
fn cleared_passes_the_tooltip_alone() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local tip = CreateFrame("GameTooltip", "ClearedArgumentTip", UIParent)
        local counts = {}
        tip:SetScript("OnTooltipCleared", function(...)
            counts[#counts + 1] = select("#", ...)
        end)
        tip:AddLine("line")
        tip:ClearLines()
        assert(#counts == 1 and counts[1] == 1, "one call with self only")
        "##,
    )
    .unwrap();
}
