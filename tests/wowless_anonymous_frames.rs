#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

const XML: &str = r#"<Ui>
  <Frame name="RowT" virtual="true"><Frames>
    <Frame name="$parentBefore" parentKey="Before"><Anchors><Anchor point="CENTER" relativeTo="$parentTarget"/></Anchors></Frame>
    <Frame name="$parentTarget" parentKey="Target"/>
    <Frame name="$parentAfter" parentKey="After"><Anchors><Anchor point="CENTER" relativeTo="$parentTarget"/></Anchors></Frame>
  </Frames></Frame>
  <Frame name="NamedHost" parent="UIParent">
    <Frames>
      <Frame parentKey="Direct"/>
      <Frame parentKey="Row" inherits="RowT"/>
      <Button parentKey="B"><NormalTexture parentKey="Icon"/></Button>
      <SimpleHTML parentKey="Help"><FontString inherits="GameFontNormal"/><Scripts><OnLoad>self.loaded=true</OnLoad></Scripts></SimpleHTML>
      <Frame parentKey="Scripted"><Scripts><OnLoad>self.loaded = 7</OnLoad></Scripts></Frame>
      <StatusBar parentKey="Status"><BarTexture parentKey="Fill"/></StatusBar>
      <StatusBar parentKey="Progress"><BarTexture name="$parentProgressFill" parentKey="Fill"/></StatusBar>
      <Frame name="__tpl_50123" parentKey="Explicit"/>
    </Frames>
  </Frame>
  <Frame name="AnonymousHost" virtual="true">
    <Layers><Layer level="ARTWORK"><Texture name="$parentMark"/></Layer></Layers>
    <Frames><Frame name="$parentLabel"/></Frames>
  </Frame>
  <Frame name="HostTemplate" virtual="true">
    <Frames><Frame parentKey="TemplateChild"><Frames><Frame name="$parentNested"/></Frames>
      <Scripts><OnLoad>
        local p=CreateFrame('Frame',nil,self)
        CreateFrame('Frame',nil,p):SetParentKey('TemplateChild',true)
      </OnLoad></Scripts>
    </Frame></Frames>
  </Frame>
</Ui>"#;

fn assert_anonymous_substitution(env: &WowLuaEnv) {
    env.exec(
        r#"
        local p = CreateFrame('Frame',nil,NamedHost)
        local child = CreateFrame('Frame',nil,p,'AnonymousHost')
        assert(NamedHostLabel:GetParent() == child, 'NamedHostLabel parent')
        assert(NamedHostMark:GetParent() == child, 'NamedHostMark parent')
        local root = CreateFrame('Frame',nil,nil,'AnonymousHost')
        assert(TopLabel:GetParent() == root, 'TopLabel parent')
        assert(TopMark:GetParent() == root, 'TopMark parent')
        local row = NamedHost.Row
        assert(row.Target, 'Row.Target exists')
        -- Clean-room 176: the target is found once. $parentTarget does not exist yet
        -- when Before is made, so the client drops the anchor for good.
        assert(row.Before:GetNumPoints() == 0, 'Row.Before points: ' .. row.Before:GetNumPoints())
        assert(row.After:GetNumPoints() == 1, 'Row.After points: ' .. row.After:GetNumPoints())
        assert(select(2,row.After:GetPoint()) == row.Target, 'Row.After target')
    "#,
    )
    .unwrap();
}

fn load_anonymous_frames(env: &WowLuaEnv) {
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("AnonymousFrames.toc");
    std::fs::write(&toc, "## Title: AnonymousFrames\nFrames.xml\n").unwrap();
    std::fs::write(dir.path().join("Frames.xml"), XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
}

/// The warning has the attribute as written, not the expanded name (clean-room 176, item 3).
#[test]
fn inherited_child_warns_once_about_a_later_relative_frame() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        C_CVar.SetCVar('enableSourceLocationLookup', '0')
        AnchorWarnings = {}
        local collector = CreateFrame('Frame')
        collector:RegisterEvent('LUA_WARNING')
        collector:SetScript('OnEvent', function(_, _, message)
            if message:find("Couldn't find relative", 1, true) then
                table.insert(AnchorWarnings, message)
            end
        end)
    "#,
    )
    .unwrap();
    load_anonymous_frames(&env);
    env.fire_on_update(0.016).unwrap();
    let warnings: String = env
        .eval("return table.concat(AnchorWarnings, '|')")
        .unwrap();
    assert_eq!(
        warnings,
        "NamedHostBefore: Couldn't find relative frame: $parentTarget"
    );
}

#[test]
fn xml_children_keep_parent_identity_without_public_aliases() {
    let env = WowLuaEnv::new().unwrap();
    load_anonymous_frames(&env);
    assert_anonymous_substitution(&env);
    env.exec(
        r#"
        local host = CreateFrame('Frame','RuntimeHost',UIParent,'HostTemplate')
        assert(NamedHost.Explicit == __tpl_50123 and __tpl_50123 ~= nil)
        assert(NamedHost.Direct:GetParent() == NamedHost and NamedHost.Scripted.loaded == 7)
        assert(NamedHost.B.Icon and NamedHost.B.Icon == NamedHost.B:GetNormalTexture())
        assert(NamedHost.Help.loaded)
        assert(host.TemplateChild:GetParent() == host)
        assert(RuntimeHostNested:GetParent() == host.TemplateChild)
        assert(NamedHost.Status.Fill:GetParent() == NamedHost.Status)
        local named = NamedHost.Progress.Fill
        assert(named:GetName() == 'NamedHostProgressFill' and _G[named:GetName()] == named)
        local anonymous = {[NamedHost.Direct]=true,[NamedHost.Scripted]=true,
            [host.TemplateChild]=true,[NamedHost.Status]=true,[NamedHost.Status.Fill]=true}
        for child in pairs(anonymous) do assert(child:GetName() == nil) end
        for name,object in pairs(_G) do assert(not anonymous[object],name) end
    "#,
    )
    .unwrap();
}

const BUILTIN_XML: &str = r#"<Ui>
  <Frame name="UIParent"><Scripts><OnLoad>XmlUIParent = self</OnLoad></Scripts></Frame>
  <Frame name="WorldFrame"><Scripts><OnLoad>XmlWorldFrame = self</OnLoad></Scripts></Frame>
  <GameTooltip name="GameTooltip"><Scripts><OnLoad>XmlGameTooltip = self</OnLoad></Scripts></GameTooltip>
</Ui>"#;

/// XML UIParent and WorldFrame configure the built-in frames; GameTooltip is a placeholder that XML replaces.
#[test]
fn xml_recreation_of_builtin_frames_keeps_globals_and_name_lookup_consistent() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("BuiltinUIParent, BuiltinWorldFrame, BuiltinGameTooltip = UIParent, WorldFrame, GameTooltip")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let toc = dir.path().join("BuiltinFrames.toc");
    std::fs::write(&toc, "## Title: BuiltinFrames\nFrames.xml\n").unwrap();
    std::fs::write(dir.path().join("Frames.xml"), BUILTIN_XML).unwrap();
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(
        r#"
        local function found(name)
            local probe = CreateFrame('Frame')
            probe:SetPoint('CENTER', name)
            return select(2, probe:GetPoint())
        end
        for _, name in ipairs({'UIParent', 'WorldFrame'}) do
            local xml, builtin = _G['Xml' .. name], _G['Builtin' .. name]
            assert(xml == builtin and xml:GetName() == name, name .. ' XML frame')
            assert(_G[name] == builtin, name .. ' global')
            assert(found(name) == builtin, name .. ' lookup')
        end
        assert(XmlGameTooltip ~= BuiltinGameTooltip, 'GameTooltip XML frame')
        assert(GameTooltip == XmlGameTooltip, 'GameTooltip global')
        assert(found('GameTooltip') == XmlGameTooltip, 'GameTooltip lookup')
        "#,
    )
    .unwrap();
}
