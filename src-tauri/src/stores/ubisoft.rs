use super::registry;
use crate::model::{Game, LaunchTarget, Store};
use std::collections::HashMap;

pub fn scan() -> Vec<Game> {
    let installs = registry::machine_subkeys("SOFTWARE\\Ubisoft\\Launcher\\Installs");
    if installs.is_empty() {
        return Vec::new();
    }
    let names: HashMap<String, String> = registry::uninstall_entries()
        .into_iter()
        .filter_map(|(entry, key)| {
            let id = entry.strip_prefix("Uplay Install ")?.to_string();
            Some((id, registry::text(&key, "DisplayName")?))
        })
        .collect();

    installs
        .into_iter()
        .filter(|(id, _)| id.parse::<u32>().is_ok())
        .filter_map(|(id, key)| {
            let install_dir = registry::path(&key, "InstallDir")?;
            let folder = install_dir.file_name()?.to_string_lossy().into_owned();
            let name = names.get(&id).cloned().unwrap_or(folder);
            let uri = LaunchTarget::Uri(format!("uplay://launch/{id}/0"));
            Some(Game::new(Store::Ubisoft, id, name, install_dir, uri))
        })
        .collect()
}
