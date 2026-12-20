use std::path::{Path, PathBuf};

use wow_ui_sim::lua_api::WowLuaEnv;

pub fn addon_dir(root: &Path, name: &str) -> PathBuf {
    let dir = root.join("Interface/AddOns").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn write_addon_file(root: &Path, addon: &str, relative: &str, contents: &str) {
    let path = addon_dir(root, addon).join(relative);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, contents).unwrap();
}

pub fn write_addon(root: &Path, addon: &str, metadata: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = addon_dir(root, addon);
    let mut toc = format!("## Title: {addon}\n{metadata}");
    for (relative, contents) in files {
        let path = dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, contents).unwrap();
        toc.push_str(relative);
        toc.push('\n');
    }
    let toc_path = dir.join(format!("{addon}.toc"));
    std::fs::write(&toc_path, toc).unwrap();
    toc_path
}

pub fn load_addon(root: &Path, addon: &str) -> WowLuaEnv {
    let toc_path = root
        .join("Interface/AddOns")
        .join(addon)
        .join(format!("{addon}.toc"));
    let env = WowLuaEnv::new().unwrap();
    let result = wow_ui_sim::loader::load_addon(&env.loader_env(), &toc_path)
        .unwrap_or_else(|error| panic!("load {addon}: {error}"));
    assert!(
        result.warnings.is_empty(),
        "{addon} warnings: {:?}",
        result.warnings
    );
    env
}
