//! The stock functions that paint the name of a compact unit frame, without the rest of the UI.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;

/// Define `CompactUnitFrame_UpdateName` and the stock functions below it.
pub fn load(env: &WowLuaEnv) {
    run_functions(
        env,
        "Blizzard_UnitFrame/Shared/CompactUnitFrame.lua",
        &[
            "CompactUnitFrame_IsTapDenied",
            "CompactUnitFrame_UpdateName",
        ],
    );
    run_functions(
        env,
        "Blizzard_UnitFrame/Mainline/UnitFrame.lua",
        &["GetUnitName"],
    );
    #[cfg(feature = "client-ptr")]
    env.exec(&stock_source("Blizzard_FrameXMLUtil/NameUtil.lua"))
        .expect("stock name helpers");
    #[cfg(feature = "client-wowforever")]
    env.exec(&stock_source("Blizzard_FrameXMLUtil/Camelot/NameUtil.lua"))
        .expect("stock name helpers");
}

fn run_functions(env: &WowLuaEnv, file: &str, names: &[&str]) {
    let source = stock_source(file);
    for name in names {
        let declaration = format!("function {name}(");
        let start = source.find(&declaration).expect("stock function");
        let tail = &source[start..];
        let end = tail.find("\nend").expect("end of the function") + "\nend".len();
        env.exec(&tail[..end])
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
}

fn stock_source(file: &str) -> String {
    let path = default_blizzard_ui_addons_path()
        .expect("synced stock UI")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
