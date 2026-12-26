//! `A_Admin.SetVignettes` records are host data, not references into the Lua environment.

#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const CHECK: &str = r#"
    local info = C_VignetteInfo.GetVignetteInfo('V1')
    assert(info.name == 'Rare Elite' and info.isDead == false and info.vignetteID == 7)
    assert(info.mapPin.underlay == 'Underlay' and type(info.mapPin.button) == 'table')
"#;

#[test]
fn a_vignette_record_survives_collection_and_reload() {
    let mut env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetVignettes({{ vignetteGUID = 'V1', uiMapID = 84, x = .2, y = .3,
            name = 'Rare ' .. 'Elite', isDead = false, vignetteID = 7,
            mapPin = { underlay = 'Under' .. 'lay', button = {} } }})
        collectgarbage('collect')
        "#,
    )
    .unwrap();
    env.exec(CHECK).expect("the record holds its own values");

    env.exec("ReloadUI()").unwrap();
    assert!(env.service_reload(&mut None).unwrap());

    env.exec(CHECK)
        .expect("the new environment reads the same record");
}
