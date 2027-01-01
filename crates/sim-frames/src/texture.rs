pub use sim_base::texture::TextureManager;
pub mod preload;
pub mod resolve;
#[cfg(test)]
pub use resolve::game_client_found;

const FILE_DATA_ID_PREFIX: &str = "FileDataID\\";

pub fn file_data_id_texture_path(file_data_id: u32) -> Option<String> {
    cfg!(feature = "casc").then(|| format!("{FILE_DATA_ID_PREFIX}{file_data_id}"))
}
pub use sim_texture::normalize_wow_path;

#[cfg(test)]
mod tests;
