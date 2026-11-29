#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;

const CASE: &str = r#"
    local function bar(kind, minimum, title, file, red)
        return string.format([[{"barType":%d,"minPower":%d,"startInset":5,"endInset":7,
            "smooth":true,"hideFromOthers":false,"showOnRaid":true,"opaqueSpark":false,
            "opaqueFlash":false,"anchorTop":false,"forcePercentage":true,"sparkUnderFrame":false,
            "flashAtMinPower":true,"fractionalCounter":false,"animateNumbers":true,"attachTooltipToBar":true,
            "name":"%s","tooltip":"Learn about %s","cost":"%s spent","textures":{"1":{"fileId":%d,"color":[%s,0.5,0.75,1]}}}]],
            kind, minimum, title, title, title, file, red)
    end
    A_Admin.SetUnitPowerBarCatalog(string.format([[{"bars":{"17":%s,"42":%s},
        "units":{"player":17,"target":42},"timerBars":{"player":{"1":42}}}]],
        bar(0, 5, "Energy", 123456, 0.25), bar(2, 12, "Corruption", 654321, 0.8)))
    assert(UnitPowerBarID('player') == 17 and UnitPowerBarID('target') == 42)
    local info = GetUnitPowerBarInfoByID(17)
    assert(info.ID == 17 and info.minPower == 5 and info.barType == 0 and info.showOnRaid)
    info = GetUnitPowerBarInfoByID(42)
    assert(info.ID == 42 and info.minPower == 12 and info.barType == 2 and info.forcePercentage)
    assert(GetUnitPowerBarInfo('target').ID == 42)
    local name, tooltip, cost = GetUnitPowerBarStrings('player')
    assert(name == 'Energy' and tooltip == 'Learn about Energy' and cost == 'Energy spent')
    name, tooltip, cost = GetUnitPowerBarStringsByID(42)
    assert(name == 'Corruption' and tooltip == 'Learn about Corruption' and cost == 'Corruption spent')
    assert(CombatLogUtil.GetPowerTypeString(Enum.PowerType.Alternate, 3, 17) == 'Energy spent')
    assert(CombatLogUtil.GetPowerTypeString(Enum.PowerType.Alternate, 9, 42) == 'Corruption spent')
    local function assertTexture(id, r, g, b, a, expectedID, red)
        assert(id == expectedID and math.abs(r-red)<0.00001 and g==0.5 and b==0.75 and a==1)
    end
    local id,r,g,b,a = GetUnitPowerBarTextureInfo('player', 1)
    assertTexture(id,r,g,b,a,123456,0.25)
    id,r,g,b,a = GetUnitPowerBarTextureInfo('player', 1, 1)
    assertTexture(id,r,g,b,a,654321,0.8)
    id,r,g,b,a = GetUnitPowerBarTextureInfoByID(42,1)
    assertTexture(id,r,g,b,a,654321,0.8)
    id,r,g,b,a = GetUnitPowerBarTextureInfoByID(17,1)
    assertTexture(id,r,g,b,a,123456,0.25)
    A_Admin.SetUnitPowerBarCatalog('{}')
    assert(UnitPowerBarID('player') == 0 and GetUnitPowerBarInfoByID(17) == nil)
    assert(GetUnitPowerBarStrings('target') == nil)
"#;

#[test]
fn catalog_rows_drive_alternate_power_combat_log() {
    with_blizzard_addon_closure(&["Blizzard_CombatLogBase"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_CombatLogBase"));
        env.exec(CASE).unwrap();
    });
}
