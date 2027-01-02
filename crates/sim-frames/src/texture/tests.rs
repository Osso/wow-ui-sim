#[cfg(all(feature = "casc", modern_retail_api))]
use self::preload::should_preload_talent_atlas_key;
#[cfg(feature = "casc")]
use super::*;

#[cfg(feature = "casc")]
#[test]
fn test_load_webp_texture() {
    if !game_client_found() {
        return;
    }
    let mut mgr = TextureManager::new();
    let result = mgr.load("Interface/BUTTONS/UI-SortArrow");

    assert!(result.is_some(), "Should load UI-SortArrow texture");
    let data = result.unwrap();
    assert!(data.width > 0, "Texture should have non-zero width");
    assert!(data.height > 0, "Texture should have non-zero height");
    assert!(!data.pixels.is_empty(), "Texture should have pixel data");
    assert_eq!(
        data.pixels.len(),
        (data.width * data.height * 4) as usize,
        "Pixel data should be RGBA"
    );
}

/// The trait talent panel and its `talents-` atlases; the Classic clients have another talent window.
#[cfg(all(feature = "casc", modern_retail_api))]
#[test]
fn test_preloaded_talent_textures_cover_active_class_atlas_entries() {
    if !game_client_found() {
        return;
    }
    let mut mgr = TextureManager::new();

    mgr.preload_talent_textures(2);
    mgr.preload_talent_panel_textures("Paladin");

    // The 70707 Camelot trait catalog supplies no hero subtrees. The shared
    // hero container and its XML decorations still exist, but no hero spec
    // chooses an icon from this sheet.
    let hero_icon_texture = r"Interface\talentframe\talentsheroclassicons";
    let has_hero_specs = !cfg!(feature = "client-wowforever");
    assert_eq!(mgr.is_cached(hero_icon_texture), has_hero_specs);
    if !has_hero_specs {
        assert!(mgr.is_cached(r"Interface\talentframe\talentbackgroundpaladin"));
        assert!(!mgr.is_cached(r"Interface\talentframe\talentbackgroundwarrior"));
    }

    // Shared talent assets and the active class' background atlases should be cached.
    let mut missing = Vec::new();
    for (key, info) in crate::atlas::ATLAS_DB.entries() {
        if !has_hero_specs && info.file == hero_icon_texture {
            continue;
        }
        if should_preload_talent_atlas_key(key, Some("paladin")) && !mgr.is_cached(info.file) {
            missing.push((key.to_string(), info.file.to_string()));
        }
    }
    assert!(
        missing.is_empty(),
        "Active talent atlas entries reference {} uncached base textures:\n{}",
        missing.len(),
        missing
            .iter()
            .map(|(k, f)| format!("  {} -> {}", k, f))
            .collect::<Vec<_>>()
            .join("\n"),
    );

    assert!(
        !mgr.is_cached(r"Interface\talentframe\talentsclassbackgroundwarrior1"),
        "Paladin preload should not eagerly cache Warrior class backgrounds",
    );
}

/// Collect talent icon paths that should be cached but aren't.
#[cfg(feature = "casc")]
fn find_uncached_talent_icons(mgr: &TextureManager, tree_id: u32) -> Vec<String> {
    use crate::traits::{TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB, TRAIT_NODE_DB, TRAIT_TREE_DB};
    let tree = TRAIT_TREE_DB.get(&tree_id).expect("tree exists");
    let mut missing = Vec::new();
    for &node_id in tree.node_ids {
        let Some(node) = TRAIT_NODE_DB.get(&node_id) else {
            continue;
        };
        for &entry_id in node.entry_ids {
            let Some(entry) = TRAIT_ENTRY_DB.get(&entry_id) else {
                continue;
            };
            let Some(def) = TRAIT_DEFINITION_DB.get(&entry.definition_id) else {
                continue;
            };
            let icon_id = if def.override_icon != 0 {
                def.override_icon
            } else {
                let Some(spell) = crate::spells::get_spell(def.spell_id) else {
                    continue;
                };
                spell.icon_file_data_id
            };
            if icon_id == 0 {
                continue;
            }
            check_icon_cached(mgr, &mut missing, node_id, icon_id);
        }
    }
    missing
}

#[cfg(feature = "casc")]
fn check_icon_cached(mgr: &TextureManager, missing: &mut Vec<String>, node_id: u32, icon_id: u32) {
    let Some(path) = crate::manifest_interface_data::get_texture_path(icon_id) else {
        missing.push(format!(
            "  node={node_id} icon={icon_id} -> no manifest path"
        ));
        return;
    };
    let wow_path = format!("Interface\\{}", path.replace('/', "\\"));
    if !mgr.is_cached(&wow_path) {
        missing.push(format!(
            "  node={node_id} icon={icon_id} -> {wow_path} NOT cached"
        ));
    }
}

#[cfg(feature = "casc")]
#[test]
fn test_preloaded_talent_icons_are_cached() {
    if !game_client_found() {
        return;
    }
    let mut mgr = TextureManager::new();
    const PALADIN: i32 = 2;
    const MAGE: i32 = 8;
    let trees = if cfg!(feature = "client-wowforever") {
        [(PALADIN, 1100), (MAGE, 1112)]
    } else {
        [(PALADIN, 790), (MAGE, 658)]
    };
    for (class_index, tree_id) in trees {
        mgr.preload_talent_textures(class_index);
        let missing = find_uncached_talent_icons(&mgr, tree_id);
        assert!(
            missing.is_empty(),
            "Talent icon textures not cached for tree {tree_id}:\n{}",
            missing.join("\n")
        );
    }
}
