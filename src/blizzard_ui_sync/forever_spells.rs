//! Acquire the pinned Forever spell DB2 inputs.
pub use sim_loading::blizzard_ui_sync::forever_spells::Source;
pub use sim_loading::blizzard_ui_sync::forever_spells::cache_path;
use sim_loading::blizzard_ui_sync::forever_spells::fetch_cdn;
use sim_loading::blizzard_ui_sync::forever_spells::fetch_local;
use sim_loading::blizzard_ui_sync::forever_spells::has_local_product;
use std::collections::BTreeMap;
use std::path::Path;

pub fn populate(source: Source, output: &Path) -> crate::Result<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        return Err(crate::Error::Other(
            "Forever spell generation requires client-wowforever".into(),
        ));
    }
    let use_local = match source {
        Source::Auto => has_local_product()?,
        Source::Local => true,
        Source::Cdn => false,
    };
    let inputs = if use_local {
        fetch_local(output)?
    } else {
        fetch_cdn()?
    };
    let selected = crate::forever_spell_data::selected_ids().map_err(crate::Error::Other)?;
    let tables = inputs
        .into_iter()
        .map(|(name, input)| {
            crate::forever_db2::decode(&name, &input.data, input.zero_filled, &selected)
                .map(|decoded| (name, decoded))
                .map_err(crate::Error::Other)
        })
        .collect::<crate::Result<BTreeMap<_, _>>>()?;
    let bytes =
        crate::forever_spell_data::generate(&selected, tables).map_err(crate::Error::Other)?;
    let parent = output
        .parent()
        .ok_or_else(|| crate::Error::Other("Forever spell output has no parent".into()))?;
    std::fs::create_dir_all(parent)
        .map_err(|e| crate::Error::Other(format!("create {}: {e}", parent.display())))?;
    std::fs::write(output, &bytes)
        .map_err(|e| crate::Error::Other(format!("write {}: {e}", output.display())))?;
    Ok(())
}
